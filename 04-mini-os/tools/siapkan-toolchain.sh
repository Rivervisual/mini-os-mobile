#!/bin/sh
# Sekali per PC (Windows, Git Bash). dlltool bawaan Rust butuh as.exe yang tidak ikut
# dikirim; llvm-ar dari komponen resmi llvm-tools bertindak sebagai dlltool bila
# dinamai dlltool.exe. Ditaruh di ~/.cargo/bin yang sudah ada di PATH.
set -eu
tc=stable-x86_64-pc-windows-gnu
rustup component add llvm-tools --toolchain "$tc"
root=$(cygpath -u "$(rustc +"$tc" --print sysroot)")
bin="$root/lib/rustlib/x86_64-pc-windows-gnu/bin"
cp "$bin/llvm-ar.exe" "$HOME/.cargo/bin/dlltool.exe"
echo "siap: $HOME/.cargo/bin/dlltool.exe"
