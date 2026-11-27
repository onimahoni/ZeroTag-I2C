#!/bin/sh
# SPDX-License-Identifier: MIT
# Needs an AArch64 Rust target/linker and dpkg-deb; existing binary: --skip-build.
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
SKIP_BUILD=0
STAGE_ONLY=0
for option in "$@"; do
    case "$option" in
        --skip-build) SKIP_BUILD=1 ;;
        --stage-only) STAGE_ONLY=1 ;;
        *) echo "Unknown option: $option" >&2; exit 2 ;;
    esac
done
if [ "$SKIP_BUILD" = 0 ]; then
    (cd "$ROOT/rust" && cargo build --release --target aarch64-unknown-linux-gnu -p zerotag-app)
fi
BIN="$ROOT/rust/target/aarch64-unknown-linux-gnu/release/zerotag"
VERSION=1.0.0-0i2c1
STAGE="$ROOT/dist/i2c-deb/zerotag-i2c_${VERSION}_arm64"
OUT="$ROOT/dist/zerotag-i2c_${VERSION}_arm64.deb"
# Stage only the application and its public assets; never user keys/backups.
mkdir -p "$STAGE/DEBIAN" "$STAGE/usr/lib/zerotag-i2c" "$STAGE/usr/share/zerotag-i2c/amiibo" \
    "$STAGE/usr/share/APPLaunch/applications" "$STAGE/usr/share/APPLaunch/bin" \
    "$STAGE/usr/share/APPLaunch/share/images" "$STAGE/etc" "$STAGE/usr/share/doc/zerotag-i2c"
install -m 755 "$BIN" "$STAGE/usr/lib/zerotag-i2c/zerotag"
install -m 755 "$ROOT/packaging/run-zerotag-i2c" "$STAGE/usr/share/APPLaunch/bin/run-zerotag-i2c"
install -m 644 "$ROOT/assets/images/zerotag.png" "$STAGE/usr/share/APPLaunch/share/images/zerotag-i2c.png"
install -m 644 "$ROOT/assets/amiibo/amiibo_db.json" "$STAGE/usr/share/zerotag-i2c/amiibo/amiibo_db.json"
cat > "$STAGE/etc/zerotag-i2c.conf" <<'CONFIG'
[application]
dark_mode=yes
language=en
online=no
CONFIG
cat > "$STAGE/usr/share/APPLaunch/applications/zerotag-i2c.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=ZeroTag I2C
Exec=bin/run-zerotag-i2c
Icon=share/images/zerotag-i2c.png
Terminal=false
DESKTOP
printf '/etc/zerotag-i2c.conf\n' > "$STAGE/DEBIAN/conffiles"
install -m 644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/zerotag-i2c/copyright"
install -m 644 "$ROOT/README.md" "$STAGE/usr/share/doc/zerotag-i2c/README.md"
cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: zerotag-i2c
Version: $VERSION
Architecture: arm64
Maintainer: onimahoni <onimahoni@users.noreply.github.com>
Section: utils
Priority: optional
Depends: fonts-noto-cjk
Recommends: curl, alsa-utils
Homepage: https://github.com/onimahoni/ZeroTag-I2C
Description: ZeroTag for the CardputerZero ST25R3916 Grove I2C module
 Development port of ZeroTag's Rust amiibo library and NTAG215 emulator.
 Uses I2C1 at address 0x50, no NFC Cap or SPI overlay required.
 Console compatibility over I2C requires hardware validation.
CONTROL
if [ "$STAGE_ONLY" = 1 ]; then
    printf '%s\n' "$STAGE"
    exit 0
fi
dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
printf '%s\n' "$OUT"
