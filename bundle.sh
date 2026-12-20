#!/bin/sh
# Build Barstat.app (menu-bar only, ad-hoc signed).
set -e
# pkgid: .../barstat#0.1.0, or .../<dir>#barstat@0.1.0
PKG=$(cargo pkgid) && PKG=${PKG##*/}
VERSION=${PKG##*[#@]}
BIN=${PKG%[#@]*} && BIN=${BIN##*#}
NAME=$(echo "$BIN" | awk '{print toupper(substr($0,1,1)) substr($0,2)}')
ID=dev.francomarino.$BIN
APP="target/$NAME.app"

cargo build --release

rm -rf "$APP" && mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "target/release/$BIN" "$APP/Contents/MacOS/"
cp LICENSE-MIT LICENSE-APACHE THIRD_PARTY_LICENSES "$APP/Contents/Resources/"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>$BIN</string>
  <key>CFBundleIdentifier</key><string>$ID</string>
  <key>CFBundleName</key><string>$NAME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSUIElement</key><true/>
  <key>LSMinimumSystemVersion</key><string>14.0</string>
</dict></plist>
PLIST

codesign -s - --force "$APP"
echo "$APP"
