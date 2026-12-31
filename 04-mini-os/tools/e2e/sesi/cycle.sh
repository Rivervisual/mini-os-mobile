# Bangun image, boot dari RAM, unggah alat uji, jalankan stress test.
set -e
P="/e/1. Project/031 Xiaomi 3S/04-mini-os"; D="/e/1. Project/031 Xiaomi 3S/01-ports-target/devices/mi8937"; T="/e/1. Project/031 Xiaomi 3S/01-ports-target/tools"; S=/c/Users/farra/AppData/Local/Temp/claude/s/546806217626/scratchpad
cd "$D/images"
cp "$P/target/aarch64-unknown-linux-musl/release/os-init" rootfs-staging/init
cp "$P/compositor/out/compositor" rootfs-staging/root/gpu/; cp "$D/device.toml" rootfs-staging/etc/
python "$P/tools/pack-initramfs.py" rootfs-staging mi8937-initramfs.cpio.gz >/dev/null
python "$T/bootimg_tool.py" pack "$D/boot-meta.json" kernel-Image.gz-dtb mi8937-initramfs.cpio.gz rust-os-mi8937.img >/dev/null
cd $S
timeout 20 python -c "
import socket,time
s=socket.create_connection(('172.16.42.1',2323),timeout=8); time.sleep(0.5); s.sendall(b'reboot-bootloader\n'); time.sleep(3)
"
F="$P/tools/platform-tools/fastboot.exe"
for i in $(seq 1 20); do sleep 3; [ -n "$("$F" devices)" ] && break; done
timeout 60 "$F" boot "e:/1. Project/031 Xiaomi 3S/01-ports-target/devices/mi8937/images/rust-os-mi8937.img" 2>&1 | tail -1
export MSYS_NO_PATHCONV=1
sleep 70
timeout 90 python put.py touch.bin /tmp/touch.bin >/dev/null
timeout 60 python put.py stress.sh /tmp/stress.sh >/dev/null
timeout 60 python put.py go.sh /tmp/go.sh >/dev/null
timeout 60 python put.py shot.sh /tmp/shot.sh >/dev/null
timeout 130 python -c "
from phone import run
o=run('sh /tmp/go.sh',110)
print('\n'.join(l for l in o.splitlines() if 'linker' not in l)[-1300:])"
