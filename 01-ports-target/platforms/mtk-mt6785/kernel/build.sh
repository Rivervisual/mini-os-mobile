#!/usr/bin/env bash
set -euo pipefail

# Build kernel Linux 4.14.x untuk Xiaomi Redmi Note 8 Pro (begonia / MediaTek MT6785)
# Jalankan di WSL2 (os-project) atau Linux ARM64 cross-compile environment.
#
# Prasyarat:
#   - Repo kernel: https://github.com/xiaomi-begonia-dev/android_kernel_xiaomi_mt6785
#   - Toolchain: clang/lld + aarch64-linux-gnu- (atau gcc-aarch64-linux-gnu)
#   - Variabel opsional:
#       KERNEL_SRC=/path/to/android_kernel_xiaomi_mt6785
#       DEFCONFIG=begonia_user_defconfig
#       OUT_DIR=/path/to/out

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
FRAGMENT="${SCRIPT_DIR}/minios.fragment"
KERNEL_SRC="${KERNEL_SRC:-${SCRIPT_DIR}/src}"
DEFCONFIG="${DEFCONFIG:-begonia_user_defconfig}"
OUT_DIR="${OUT_DIR:-${SCRIPT_DIR}/out}"

if [ ! -d "${KERNEL_SRC}" ]; then
  echo "Clone kernel terlebih dahulu:"
  echo "  git clone --depth=1 https://github.com/xiaomi-begonia-dev/android_kernel_xiaomi_mt6785.git \"${KERNEL_SRC}\""
  exit 1
fi

mkdir -p "${OUT_DIR}"

make -C "${KERNEL_SRC}" O="${OUT_DIR}" ARCH=arm64 "${DEFCONFIG}"

# Gabungkan fragment config Mini OS + DockDroid
if [ -x "${KERNEL_SRC}/scripts/kconfig/merge_config.sh" ]; then
  "${KERNEL_SRC}/scripts/kconfig/merge_config.sh" -m -O "${OUT_DIR}" "${OUT_DIR}/.config" "${FRAGMENT}"
  make -C "${KERNEL_SRC}" O="${OUT_DIR}" ARCH=arm64 olddefconfig
else
  cat "${FRAGMENT}" >> "${OUT_DIR}/.config"
  make -C "${KERNEL_SRC}" O="${OUT_DIR}" ARCH=arm64 olddefconfig
fi

make -C "${KERNEL_SRC}" O="${OUT_DIR}" ARCH=arm64 \
  CROSS_COMPILE="${CROSS_COMPILE:-aarch64-linux-gnu-}" \
  -j"$(nproc)" Image.gz-dtb

echo "Selesai: ${OUT_DIR}/arch/arm64/boot/Image.gz-dtb"
