#!/bin/sh
# Build Barstat.app (menu-bar only, ad-hoc signed).
set -e
cargo build --release
APP=target/Barstat.app
rm -rf "$APP" && mkdir -p "$APP/Contents/MacOS"
cp target/release/barstat "$APP/Contents/MacOS/"
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>barstat</string>
  <key>CFBundleIdentifier</key><string>dev.local.barstat</string>
  <key>CFBundleName</key><string>Barstat</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>LSUIElement</key><true/>
</dict></plist>
PLIST
codesign -s - --force "$APP"
echo "$APP"
