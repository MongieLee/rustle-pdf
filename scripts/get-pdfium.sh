#!/usr/bin/env bash
# 下载 macOS 版 pdfium 动态库到项目根目录的 lib/ 下
set -euo pipefail

cd "$(dirname "$0")/.."

case "$(uname -m)" in
  arm64)  PKG=pdfium-mac-arm64 ;;
  x86_64) PKG=pdfium-mac-x64 ;;
  *) echo "不支持的架构: $(uname -m)" >&2; exit 1 ;;
esac

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "下载 $PKG ..."
curl -fL "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/$PKG.tgz" -o "$TMP/pdfium.tgz"
tar -xzf "$TMP/pdfium.tgz" -C "$TMP"

mkdir -p lib
cp "$TMP/lib/libpdfium.dylib" lib/libpdfium.dylib
echo "已安装: lib/libpdfium.dylib"
