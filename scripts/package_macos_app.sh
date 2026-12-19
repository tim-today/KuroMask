#!/usr/bin/env bash
set -euo pipefail

# Build a native macOS KuroMask.app bundle (and optional .dmg) from a compiled binary.
# Usage:
#   ./scripts/package_macos_app.sh <binary_path> <version> <output_dir> [create_dmg=1]

BIN_PATH="${1:-target/release/kuromask}"
VERSION="${2:-1.0.0}"
OUT_DIR="${3:-dist}"
CREATE_DMG="${4:-1}"

if [[ ! -f "$BIN_PATH" ]]; then
  echo "Binary not found: $BIN_PATH" >&2
  exit 1
fi

APP_DIR="${OUT_DIR}/KuroMask.app"
rm -rf "$APP_DIR"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

# Copy executable
cp "$BIN_PATH" "${APP_DIR}/Contents/MacOS/kuromask"
chmod +x "${APP_DIR}/Contents/MacOS/kuromask"

# Render Info.plist with version
sed "s/__VERSION__/${VERSION#v}/g" packaging/macos/Info.plist > "${APP_DIR}/Contents/Info.plist"

# Build AppIcon.icns from assets/icons/app_icon.png on macOS
ICONSET_DIR="$(mktemp -d)/AppIcon.iconset"
mkdir -p "$ICONSET_DIR"
SRC_PNG="assets/icons/app_icon.png"
sips -z 16 16     "$SRC_PNG" --out "${ICONSET_DIR}/icon_16x16.png" >/dev/null
sips -z 32 32     "$SRC_PNG" --out "${ICONSET_DIR}/icon_16x16@2x.png" >/dev/null
sips -z 32 32     "$SRC_PNG" --out "${ICONSET_DIR}/icon_32x32.png" >/dev/null
sips -z 64 64     "$SRC_PNG" --out "${ICONSET_DIR}/icon_32x32@2x.png" >/dev/null
sips -z 128 128   "$SRC_PNG" --out "${ICONSET_DIR}/icon_128x128.png" >/dev/null
sips -z 256 256   "$SRC_PNG" --out "${ICONSET_DIR}/icon_128x128@2x.png" >/dev/null
sips -z 256 256   "$SRC_PNG" --out "${ICONSET_DIR}/icon_256x256.png" >/dev/null
sips -z 512 512   "$SRC_PNG" --out "${ICONSET_DIR}/icon_256x256@2x.png" >/dev/null
sips -z 512 512   "$SRC_PNG" --out "${ICONSET_DIR}/icon_512x512.png" >/dev/null
cp "$SRC_PNG"     "${ICONSET_DIR}/icon_512x512@2x.png"
iconutil -c icns "$ICONSET_DIR" -o "${APP_DIR}/Contents/Resources/AppIcon.icns"
rm -rf "$(dirname "$ICONSET_DIR")"

# Bundle optional Python providers & schemas inside Resources
cp -R providers "${APP_DIR}/Contents/Resources/providers"
cp -R schemas "${APP_DIR}/Contents/Resources/schemas"

echo "Packaged macOS app bundle: ${APP_DIR}"

if [[ "$CREATE_DMG" == "1" ]] && command -v hdiutil >/dev/null 2>&1; then
  DMG_STAGE="$(mktemp -d)"
  cp -R "$APP_DIR" "${DMG_STAGE}/KuroMask.app"
  ln -s /Applications "${DMG_STAGE}/Applications"
  DMG_OUT="${OUT_DIR}/KuroMask-${VERSION}-macos.dmg"
  rm -f "$DMG_OUT"
  hdiutil create -volname "KuroMask" -srcfolder "$DMG_STAGE" -ov -format UDZO "$DMG_OUT" >/dev/null
  rm -rf "$DMG_STAGE"
  echo "Packaged macOS DMG: ${DMG_OUT}"
fi
