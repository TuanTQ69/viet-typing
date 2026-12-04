#!/bin/bash
# Tạo assets/AppIcon.icns từ scripts/make-icon.swift (cần Xcode Command Line Tools).
set -euo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

swift scripts/make-icon.swift "$tmp/icon.png"
iconset="$tmp/AppIcon.iconset"
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
    sips -z $size $size "$tmp/icon.png" --out "$iconset/icon_${size}x${size}.png" >/dev/null
    double=$((size * 2))
    sips -z $double $double "$tmp/icon.png" --out "$iconset/icon_${size}x${size}@2x.png" >/dev/null
done
mkdir -p assets
iconutil -c icns "$iconset" -o assets/AppIcon.icns
cp "$tmp/icon.png" assets/AppIcon.png
echo "Đã tạo assets/AppIcon.icns"
