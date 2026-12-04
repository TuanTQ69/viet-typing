#!/bin/bash
# Đóng gói dist/Viet Typing.app (và dist/Viet Typing.zip).
#
#   scripts/bundle.sh               build cho chip của máy này
#   scripts/bundle.sh --universal   build chung cho Apple Silicon + Intel
#
# Biến môi trường:
#   SIGN_IDENTITY  chứng chỉ ký (mặc định "-" = ký ad-hoc, chỉ chạy trên máy tự build)
#   BUNDLE_ID      mặc định dev.viettyping.VietTyping
set -euo pipefail
cd "$(dirname "$0")/.."

# rustup của Homebrew không tự vào PATH
command -v cargo >/dev/null || export PATH="/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin:$PATH"

universal=0
for arg in "$@"; do
    case "$arg" in
        --universal) universal=1 ;;
        *) echo "Tham số không hợp lệ: $arg" >&2; exit 2 ;;
    esac
done

version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
bundle_id=${BUNDLE_ID:-dev.viettyping.VietTyping}
sign_identity=${SIGN_IDENTITY:--}
app="dist/Viet Typing.app"

if [ "$universal" = 1 ]; then
    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    cargo build --release --target aarch64-apple-darwin --target x86_64-apple-darwin
    mkdir -p target/universal
    bin=target/universal/viet-typing
    lipo -create -output "$bin" \
        target/aarch64-apple-darwin/release/viet-typing target/x86_64-apple-darwin/release/viet-typing
else
    cargo build --release
    bin=target/release/viet-typing
fi

[ -f assets/AppIcon.icns ] || scripts/make-icon.sh

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/viet-typing"
cp assets/AppIcon.icns "$app/Contents/Resources/AppIcon.icns"
sed -e "s/__VERSION__/$version/g" -e "s/__BUNDLE_ID__/$bundle_id/g" \
    assets/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" >/dev/null

codesign --force --options runtime --sign "$sign_identity" "$app"
codesign --verify --strict "$app"

rm -f "dist/Viet Typing.zip"
ditto -c -k --keepParent "$app" "dist/Viet Typing.zip"

echo "✅ $app  (v$version, $(lipo -archs "$app/Contents/MacOS/viet-typing"), ký: $sign_identity)"
echo "   Cài: kéo Viet Typing.app vào thư mục Applications, rồi mở."
