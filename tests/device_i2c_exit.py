#!/usr/bin/env python3
"""Run with APPLaunch stopped. Tests full emulation lifecycle using synthetic data."""
from pathlib import Path
import os, signal, subprocess, tempfile, time
from smbus2 import SMBus, i2c_msg

ROOT = Path('/home/onimahoni/ZeroTag-I2C')
BINARY = ROOT / 'package/usr/lib/zerotag-i2c/zerotag'
MUX = Path('/sys/class/leds/grove_fun/brightness')
POWER = Path('/sys/class/leds/grove_5v_out/brightness')

def keyboard():
    with SMBus(1) as bus:
        write, read = i2c_msg.write(0x34, [2]), i2c_msg.read(0x34, 1)
        bus.i2c_rdwr(write, read)
        return list(read)[0]

with tempfile.TemporaryDirectory(prefix='zerotag-i2c-test-') as work:
    work = Path(work)
    image = bytearray(540)
    uid = bytes([4, 1, 2, 3, 4, 5, 6])
    image[0:3] = uid[:3]
    image[3] = 0x88 ^ uid[0] ^ uid[1] ^ uid[2]
    image[4:8] = uid[3:]
    image[8] = uid[3] ^ uid[4] ^ uid[5] ^ uid[6]
    image[9] = 0x48
    image[12:16] = bytes([0xe1, 0x10, 0x3e, 0])
    image[16:20] = bytes([3, 0, 0xfe, 0])
    image[536:538] = bytes([0x80, 0x80])
    fixture = work / 'blank.bin'
    fixture.write_bytes(image)
    env = dict(os.environ, HOME=str(work), ZEROTAG_TRANSPORT='i2c',
               ZEROTAG_ASSETS=str(ROOT / 'assets'), ZEROTAG_CONFIG=str(ROOT / 'package/etc/zerotag-i2c.conf'), ZEROTAG_DEBUG='1')
    try:
        for attempt, sig in enumerate([signal.SIGTERM, signal.SIGINT, None], 1):
            log = ROOT / 'tests' / f'gui-exit-{attempt}.log'
            with log.open('w') as stream:
                args = [str(BINARY), '--emulate', str(fixture), '--seconds', '2' if sig is None else '20']
                app = subprocess.Popen(args, env=env, stdout=stream, stderr=stream)
                try:
                    time.sleep(1)
                    assert app.poll() is None, log.read_text()
                    assert MUX.read_text().strip() == '255', 'emulation did not connect Grove'
                    assert POWER.read_text().strip() == '255', 'emulation did not enable supply'
                    if sig:
                        app.send_signal(sig)
                    code = app.wait(timeout=10)
                except BaseException:
                    app.kill(); app.wait(); raise
            text = log.read_text()
            assert code == 0, text
            assert 'emulation failed' not in text, text
            assert MUX.read_text().strip() == '0', 'mux left connected on exit'
            assert POWER.read_text().strip() == '0', 'power left on after exit'
            print(f'GUI emulation exit {attempt}: code=0, mux=0, power=0, keyboard={keyboard()}', flush=True)
    finally:
        MUX.write_text('0')
        POWER.write_text('0')
