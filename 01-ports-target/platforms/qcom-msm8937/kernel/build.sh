#!/bin/sh
# Bangun kernel dari nol. Jalankan di Linux (WSL "os-project"):
#   sh build.sh [folder-kerja]
# Hasil: <folder-kerja>/kernel-Image.gz-dtb
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
WORK=${1:-/root/kernel-ulang}
SRC=$WORK/src
# REPO_LOKAL=<source kernel yang sudah ada> mengambil dari disk, tanpa internet.

grep -v '^#' "$HERE/SUMBER.txt" | while read -r dir repo commit patch; do
    dst=$SRC; [ "$dir" = . ] || dst=$SRC/$dir
    [ -d "$dst/.git" ] && continue
    [ -n "${REPO_LOKAL:-}" ] && repo=file://$REPO_LOKAL/$dir
    git init -q "$dst"
    git -C "$dst" fetch -q --depth 1 "$repo" "$commit"
    git -C "$dst" checkout -q FETCH_HEAD
    [ "$patch" = - ] || for p in "$HERE/patches/$patch"/*.patch; do git -C "$dst" apply "$p"; done
done

mkdir -p "$SRC/out"
cp "$HERE/config" "$SRC/out/.config"
m() { make -C "$SRC" O=out ARCH=arm64 CC=clang LD=ld.lld AR=llvm-ar NM=llvm-nm \
    OBJCOPY=llvm-objcopy OBJDUMP=llvm-objdump STRIP=llvm-strip \
    CLANG_TRIPLE=aarch64-linux-gnu- CROSS_COMPILE=aarch64-linux-gnu- "$@"; }
m olddefconfig
m -j"$(nproc)" Image.gz

python3 "$HERE/ubah-dtb.py" "$HERE/dtb.bin" "$WORK/dtb.bin"
cat "$SRC/out/arch/arm64/boot/Image.gz" "$WORK/dtb.bin" > "$WORK/kernel-Image.gz-dtb"
echo "Selesai: $WORK/kernel-Image.gz-dtb"
