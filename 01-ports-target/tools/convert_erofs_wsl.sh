#!/usr/bin/env bash
# Konversi image Android ext4 (read-only) ke EROFS + LZ4HC yang kompatibel dengan kernel 4.19 Mi8937.
# Kernel 4.19 hanya mendukung INCOMPAT: LZ4_0PADDING (0x1), COMPR_CFGS/BIG_PCLUSTER (0x2).
# Hindari fitur baru (ztailpacking, fragments, dedupe, deflate, zstd).
#
# Pemakaian: ./convert_erofs_wsl.sh <input_ext4.img> <output_erofs.img>
set -euo pipefail

SRC_IMG="${1:?input ext4 img diperlukan}"
DST_IMG="${2:?output erofs img diperlukan}"
MNT="/tmp/erofs_src_mnt"

if ! command -v mkfs.erofs >/dev/null 2>&1; then
    echo "[ERR] mkfs.erofs tidak ditemukan. Pasang dengan: apk add erofs-utils" >&2
    exit 1
fi
if [ ! -f "$SRC_IMG" ]; then
    echo "[ERR] File sumber tidak ditemukan: $SRC_IMG" >&2
    exit 1
fi

BEFORE_MB=$(du -m "$SRC_IMG" | cut -f1)
echo "[*] Source ext4: ${BEFORE_MB} MB ($SRC_IMG)"

rm -rf "$MNT"
mkdir -p "$MNT"
mount -o loop,ro "$SRC_IMG" "$MNT"
trap 'umount "$MNT" 2>/dev/null || true; rmdir "$MNT" 2>/dev/null || true' EXIT

rm -f "$DST_IMG"
echo "[*] Building EROFS+LZ4HC (kompatibel kernel 4.19, tanpa ztailpacking/fragments/dedupe)..."
mkfs.erofs -zlz4hc,9 -C 4096 -E legacy-compress --preserve-mtime "$DST_IMG" "$MNT"

AFTER_MB=$(du -m "$DST_IMG" | cut -f1)
echo "[OK] EROFS siap: ${BEFORE_MB} MB -> ${AFTER_MB} MB (hemat $((BEFORE_MB - AFTER_MB)) MB)"

echo "=== Feature bits (wajib incompat <= 0x3 untuk kernel 4.19) ==="
dump.erofs "$DST_IMG" | grep -E "Filesystem|feature|compat|incompat|UUID|Block size|Blocks" || true
