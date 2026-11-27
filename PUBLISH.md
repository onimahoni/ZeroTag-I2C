# Application Store Publish Record

Portal: <https://dev.cardputer.cc/#/upload>

## Package

- Debian package path: `dist/zerotag-i2c_1.0.0-0i2c1_arm64.deb`
- Package: `zerotag-i2c`
- Version: `1.0.0-0i2c1`
- Architecture: `arm64`
- Maintainer: `onimahoni <onimahoni@users.noreply.github.com>`
- APPLaunch desktop path: `/usr/share/APPLaunch/applications/zerotag-i2c.desktop`
- Executable path: `/usr/lib/zerotag-i2c/zerotag`
- Launcher wrapper: `/usr/share/APPLaunch/bin/run-zerotag-i2c`

## Source and Ownership

- Public source repository: <https://github.com/onimahoni/ZeroTag-I2C>
- Expected GitHub uploader/owner: `onimahoni`
- Hide uploader email: `true`

## Listing

- Application name: ZeroTag I2C
- One-line summary: Amiibo library and NTAG215 emulator for the ST25R3916 Grove NFC module
- Description: Development port of ZeroTag to CardputerZero Grove I2C1 at address 0x50. Real tag reading and safe power cleanup are validated; console emulation compatibility remains unverified.
- Categories: Emulators, Hardware & IoT

## Assets

- Source icon: `assets/images/zerotag.png`
- Icon packaged in `.deb`: `/usr/share/APPLaunch/share/images/zerotag-i2c.png`
- Screenshot 1 (320 x 170): TODO: clean library view without private tag data
- Screenshot 2 (320 x 170): TODO: catalogue
- Screenshot 3 (320 x 170): TODO: emulation
- Screenshot 4 (320 x 170): TODO: Grove status

## Validation

- 108 tests passed on CPZ v5; one existing ignored test.
- Real NTAG215 identified and 540 bytes read/saved by the full GUI scan.
- Three GUI emulation start/exit tests passed (SIGTERM, SIGINT, timed normal exit).
- Every exit left Grove isolated and off; internal keyboard responded.
- Package installed successfully; APPLaunch restarted; rendered UI checked.
- Actual console reads/writes over I2C: TODO, requires user hardware test.
- No user keys or backups are included.

## Preflight

- [x] `.deb` exists and can be parsed.
- [x] Control fields contain Package, Version, Architecture, Maintainer.
- [x] Architecture is `arm64`; executable is static PIE.
- [x] `.desktop`, executable, wrapper and PNG icon are packaged.
- [ ] Store ownership and listing reviewed.
- [ ] Four clean public 320 x 170 screenshots exist.
- [x] No credentials or user backups embedded.
- [ ] User explicitly approved Store submission.

## Submission Result

- Status: `not submitted`
- Installed on the user's CPZ: 2026-11-27
- GitHub fork publication is separate from Store submission.
