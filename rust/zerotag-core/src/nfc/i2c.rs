// SPDX-License-Identifier: MIT
//! ST25R3916 Grove transport. Reads use I2C_RDWR repeated START without clocking
//! the SPI dummy bytes into the chip. Grove shares I2C1 with the CPZ keyboard.

use super::chip::Bus;
use super::regs::{IO_DRV_LVL, SUP_3V};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

const ADDRESS: u16 = 0x50;
const I2C_RDWR: libc::c_ulong = 0x0707;
const I2C_M_RD: u16 = 1;

#[repr(C)]
struct Message {
    address: u16,
    flags: u16,
    len: u16,
    buffer: *mut u8,
}

#[repr(C)]
struct Transaction {
    messages: *mut Message,
    count: u32,
}

/// Length of the command prefix for reads; writes have no dummy bytes.
fn read_header(tx: &[u8]) -> io::Result<Option<usize>> {
    let Some(&command) = tx.first() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "empty NFC command"));
    };
    let header = match command {
        0x40..=0x7f | 0x9f | 0xbf => Some(1),
        0xfb if tx.get(1).is_some_and(|v| v & 0xc0 == 0x40) => Some(2),
        _ => None,
    };
    if header.is_some_and(|n| tx.len() <= n) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "NFC read has no data buffer"));
    }
    Ok(header)
}

pub struct I2cBus {
    device: File,
}

impl I2cBus {
    pub fn open(path: &str) -> io::Result<Self> {
        let device = OpenOptions::new().read(true).write(true).open(path)?;
        // Prevent two cooperating ZeroTag processes from toggling Grove power.
        // This is advisory: close RFID/other hardware apps before starting ZeroTag.
        if unsafe { libc::flock(device.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } < 0 {
            return Err(io::Error::last_os_error());
        }
        // Plain writes need a selected address; I2C_RDWR carries it per message.
        if unsafe { libc::ioctl(device.as_raw_fd(), 0x0703 as libc::c_ulong, ADDRESS as libc::c_ulong) } < 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { device })
    }
}

impl Bus for I2cBus {
    fn transfer(&mut self, tx: &[u8], rx: &mut [u8]) -> io::Result<()> {
        if tx.len() != rx.len() || tx.len() > u16::MAX as usize {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid NFC transfer length"));
        }
        let header = read_header(tx)?;
        rx.fill(0);
        if let Some(header) = header {
            let mut messages = [
                Message { address: ADDRESS, flags: 0, len: header as u16, buffer: tx.as_ptr() as *mut u8 },
                Message { address: ADDRESS, flags: I2C_M_RD, len: (rx.len() - header) as u16, buffer: rx[header..].as_mut_ptr() },
            ];
            let mut transaction = Transaction { messages: messages.as_mut_ptr(), count: 2 };
            let completed = unsafe { libc::ioctl(self.device.as_raw_fd(), I2C_RDWR, &mut transaction) };
            if completed < 0 {
                return Err(io::Error::last_os_error());
            }
            if completed != 2 {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "incomplete NFC I2C read"));
            }
        } else if self.device.write(tx)? != tx.len() {
            return Err(io::Error::new(io::ErrorKind::WriteZero, "incomplete NFC I2C write"));
        }
        Ok(())
    }

    fn io_configuration2(&self) -> u8 {
        // Unit NFC regulates the Grove 5V supply to 3.3V for the chip.
        // SPI MISO pull-down bits double as I2C timing bits: keep defaults at 100kHz.
        IO_DRV_LVL | SUP_3V
    }
}

pub struct GrovePower {
    mux: PathBuf,
    power: PathBuf,
}

impl GrovePower {
    pub fn on() -> io::Result<Self> {
        Self::on_at(Path::new("/sys/class/leds/grove_fun/brightness"),
                    Path::new("/sys/class/leds/grove_5v_out/brightness"))
    }

    fn on_at(mux: &Path, power: &Path) -> io::Result<Self> {
        let guard = Self { mux: mux.into(), power: power.into() };
        std::fs::write(&guard.mux, "0")?;
        std::fs::write(&guard.power, "255")?;
        sleep(Duration::from_millis(100));
        std::fs::write(&guard.mux, "255")?;
        sleep(Duration::from_millis(20));
        Ok(guard)
    }
}

impl Drop for GrovePower {
    fn drop(&mut self) {
        // Never remove supply while the module can clamp the internal bus.
        if std::fs::write(&self.mux, "0").is_ok() {
            let _ = std::fs::write(&self.power, "0");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_strip_only_the_command_prefix_not_fifo_or_payload_bytes() {
        assert_eq!(read_header(&[0x7f, 0]).unwrap(), Some(1));
        assert_eq!(read_header(&[0x9f, 0, 0]).unwrap(), Some(1));
        assert_eq!(read_header(&[0xbf; 16]).unwrap(), Some(1));
        assert_eq!(read_header(&[0xfb, 0x6c, 0]).unwrap(), Some(2));
        for frame in [&[0x00, 0x07][..], &[0xfb, 0x05, 0x40], &[0xfc, 4, 16], &[0x80, 0x7f], &[0xa0, 0x40], &[0xc2]] {
            assert_eq!(read_header(frame).unwrap(), None, "{frame:02x?}");
        }
        assert!(read_header(&[]).is_err());
        assert!(read_header(&[0x7f]).is_err());
        assert!(read_header(&[0xfb, 0x6c]).is_err());
    }

    #[test]
    fn grove_power_is_released_and_failed_setup_does_not_leave_the_mux_connected() {
        let dir = tempfile::tempdir().unwrap();
        let mux = dir.path().join("mux");
        let power = dir.path().join("power");
        std::fs::write(&mux, "0").unwrap();
        std::fs::write(&power, "0").unwrap();
        let guard = GrovePower::on_at(&mux, &power).unwrap();
        assert_eq!(std::fs::read_to_string(&mux).unwrap(), "255");
        assert_eq!(std::fs::read_to_string(&power).unwrap(), "255");
        drop(guard);
        assert_eq!(std::fs::read_to_string(&mux).unwrap(), "0");
        assert_eq!(std::fs::read_to_string(&power).unwrap(), "0");
        assert!(GrovePower::on_at(&mux, &dir.path().join("missing/power")).is_err());
        assert_eq!(std::fs::read_to_string(&mux).unwrap(), "0");
    }
}
