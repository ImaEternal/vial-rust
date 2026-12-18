#!/bin/sh
set -e
APP="target/release/Vial.app"
ICONSET="target/release/Vial.iconset"
rm -rf "$APP" "$ICONSET" target/release/Vial-macOS.dmg
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"
cp target/release/vial-app "$APP/Contents/MacOS/vial-app"
chmod +x "$APP/Contents/MacOS/vial-app"
cp packaging/macos/Info.plist "$APP/Contents/Info.plist"
for sz in 16 32 128 256 512; do
  sips -z "$sz" "$sz" assets/icon.png --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
  sz2=$((sz * 2))
  sips -z "$sz2" "$sz2" assets/icon.png --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/Vial.icns"
rm -rf "$ICONSET"
codesign --force --deep --sign - "$APP"
hdiutil create -volname "Vial" -srcfolder "$APP" -ov -format UDZO target/release/Vial-macOS.dmg
