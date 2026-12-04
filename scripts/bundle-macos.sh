#!/usr/bin/env bash
# 打包 macOS 应用：生成 dist/Rustle.app（可选 --dmg 同时生成安装镜像）
#
# 用法：
#   ./scripts/bundle-macos.sh          # 只生成 .app
#   ./scripts/bundle-macos.sh --dmg    # 同时生成 .dmg
set -euo pipefail

cd "$(dirname "$0")/.."

APP_NAME="Rustle"
BIN_NAME="rustle-pdf"
BUNDLE_ID="com.mongielee.rustle"
VERSION="$(grep -m1 '^version' Cargo.toml | sed -E 's/.*"(.*)".*/\1/')"
OUT="dist"
APP="$OUT/$APP_NAME.app"
MAKE_DMG=0
[ "${1:-}" = "--dmg" ] && MAKE_DMG=1

[ "$(uname -s)" = "Darwin" ] || { echo "此脚本只能在 macOS 上运行" >&2; exit 1; }

# 1. pdfium 动态库
if [ ! -f lib/libpdfium.dylib ]; then
  echo "==> 未找到 lib/libpdfium.dylib，先下载"
  ./scripts/get-pdfium.sh
fi

# 2. 编译
echo "==> cargo build --release"
cargo build --release

# 3. 组装 .app
echo "==> 组装 $APP"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Frameworks" "$APP/Contents/Resources"
cp "target/release/$BIN_NAME" "$APP/Contents/MacOS/$BIN_NAME"
cp lib/libpdfium.dylib "$APP/Contents/Frameworks/libpdfium.dylib"

# 4. 图标：assets/icon.png (1024x1024) -> AppIcon.icns
HAS_ICON=0
if [ -f assets/icon.png ]; then
  ICONSET="$(mktemp -d)/AppIcon.iconset"
  mkdir -p "$ICONSET"
  for s in 16 32 128 256 512; do
    sips -z "$s" "$s" assets/icon.png --out "$ICONSET/icon_${s}x${s}.png" >/dev/null
    sips -z "$((s * 2))" "$((s * 2))" assets/icon.png --out "$ICONSET/icon_${s}x${s}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"
  HAS_ICON=1
fi

# 5. Info.plist（声明为 PDF 查看器，这样右键“打开方式”里能选到）
cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$APP_NAME</string>
  <key>CFBundleDisplayName</key><string>$APP_NAME</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleExecutable</key><string>$BIN_NAME</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundleIconFile</key><string>$([ "$HAS_ICON" = 1 ] && echo AppIcon || echo "")</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key><string>PDF Document</string>
      <key>CFBundleTypeRole</key><string>Viewer</string>
      <key>LSHandlerRank</key><string>Alternate</string>
      <key>LSItemContentTypes</key>
      <array><string>com.adobe.pdf</string></array>
    </dict>
  </array>
</dict>
</plist>
EOF

# 6. 签名（ad-hoc）。Apple Silicon 上未签名的可执行文件和动态库无法运行。
echo "==> ad-hoc 签名"
codesign --force --sign - "$APP/Contents/Frameworks/libpdfium.dylib"
codesign --force --sign - "$APP"

echo "==> 完成: $APP"

# 7. 可选：dmg
if [ "$MAKE_DMG" = 1 ]; then
  DMG="$OUT/$APP_NAME-$VERSION.dmg"
  echo "==> 生成 $DMG"
  rm -f "$DMG"
  STAGE="$(mktemp -d)"
  cp -R "$APP" "$STAGE/"
  ln -s /Applications "$STAGE/Applications"
  hdiutil create -volname "$APP_NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
  echo "==> 完成: $DMG"
fi
