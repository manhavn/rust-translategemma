#!/bin/bash
echo 'cd '"$(dirname "$0")"
cd "$(dirname "$0")"

# Thoát nếu có lỗi
set -e

echo "--------------------------------------------------"
echo "Bắt đầu quy trình build bản portable cho Linux AMD64..."
echo "--------------------------------------------------"

# 1. Kiểm tra musl-gcc
if ! command -v musl-gcc &> /dev/null; then
    if command -v apt-get &> /dev/null; then
        echo "Đang cập nhật package list và cài đặt musl-tools..."
        sudo apt update
        sudo apt install musl-tools musl-dev -y
    else
        echo "Lỗi: Không tìm thấy 'musl-gcc'. Vui lòng cài đặt musl-tools trên hệ thống của bạn."
        exit 1
    fi
else
    echo "Phát hiện 'musl-gcc' đã được cài đặt."
fi

# 2. Xác định target musl (để chạy được trên cả Alpine, Ubuntu, Fedora...)
TARGET="x86_64-unknown-linux-musl"

# 3. Kiểm tra và cài đặt target nếu chưa có
if ! rustup target list --installed | grep -q "$TARGET"; then
    echo "Đang cài đặt rustup target: $TARGET..."
    rustup target add "$TARGET"
fi

# 4. Thực hiện build release
echo "Đang build bản release với target $TARGET..."
cargo build --release --target "$TARGET"

# 5. Thông báo kết quả
BINARY_PATH="target/$TARGET/release/translategemma"
if [ -f "$BINARY_PATH" ]; then
    echo ""
    echo "=================================================="
    echo "BUILD THÀNH CÔNG!"
    echo "File thực thi: $BINARY_PATH"
    echo ""
    echo "Giải thích: Đây là bản build tĩnh (statically linked)."
    echo "- Chạy tốt trên Alpine Linux (thường dùng cho Docker nhẹ)."
    echo "- Chạy tốt trên Ubuntu, Debian, Fedora, CentOS, v.v."
    echo "=================================================="
    cp "$BINARY_PATH" ./
else
    echo "Lỗi: Không tìm thấy file binary sau khi build."
    exit 1
fi

# Dùng \cp để không báo alias hỏi đè
\cp -f target/x86_64-unknown-linux-musl/release/translategemma translategemma
./translategemma --version
