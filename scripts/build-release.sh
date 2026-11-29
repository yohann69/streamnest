#!/usr/bin/env bash
# Builds StreamNest locally: universal macOS .app + .dmg, and a Windows .exe (cross-compiled with MinGW).
# Requirements (macOS): rustup targets aarch64-apple-darwin x86_64-apple-darwin x86_64-pc-windows-gnu, `brew install mingw-w64`.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
OUT=dist
rm -rf "$OUT" && mkdir -p "$OUT"

echo "› macOS (Apple Silicon + Intel)"
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
APP="$OUT/StreamNest.app"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create target/aarch64-apple-darwin/release/streamnest target/x86_64-apple-darwin/release/streamnest -output "$APP/Contents/MacOS/StreamNest"

ICONSET="$OUT/AppIcon.iconset"; mkdir -p "$ICONSET"
"$APP/Contents/MacOS/StreamNest" --export-icon "$OUT/icon-1024.png" 1024
for s in 16 32 128 256 512; do
  sips -z $s $s "$OUT/icon-1024.png" --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
  d=$((s*2)); sips -z $d $d "$OUT/icon-1024.png" --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
rm -rf "$ICONSET"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>StreamNest</string>
  <key>CFBundleDisplayName</key><string>StreamNest</string>
  <key>CFBundleIdentifier</key><string>app.streamnest.StreamNest</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleExecutable</key><string>StreamNest</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --deep --sign - "$APP"

STAGE="$OUT/dmg"; mkdir -p "$STAGE"; cp -R "$APP" "$STAGE/"; ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "StreamNest" -srcfolder "$STAGE" -ov -format UDZO "$OUT/StreamNest-$VERSION-macOS.dmg" >/dev/null
rm -rf "$STAGE"

echo "› Windows (x64)"
cargo build --release --target x86_64-pc-windows-gnu
cp target/x86_64-pc-windows-gnu/release/streamnest.exe "$OUT/StreamNest-$VERSION-Windows-x64.exe"

rm -f "$OUT/icon-1024.png"
(cd "$OUT" && shasum -a 256 *.dmg *.exe > SHA256SUMS.txt)
ls -lh "$OUT"
