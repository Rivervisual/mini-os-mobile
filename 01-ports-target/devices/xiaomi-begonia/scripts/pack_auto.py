import hashlib, os, shutil, struct, subprocess
from pathlib import Path

src_img = Path('/mnt/e/backups/begonia/boot-test-stockkernel.img').read_bytes()
assert src_img[:8] == b'ANDROID!'
k_sz, k_addr, r_sz, r_addr, s_sz, s_addr, tags_addr, page_sz, hdr_ver, os_ver = struct.unpack_from('<10I', src_img, 8)
rec_sz = struct.unpack_from('<I', src_img, 1632)[0]
dtb_sz, dtb_addr = struct.unpack_from('<IQ', src_img, 1648)
def align(n): return ((n + page_sz - 1) // page_sz) * page_sz

k_off = page_sz
r_off = k_off + align(k_sz)
dtb_off = r_off + align(r_sz) + align(s_sz) + align(rec_sz)
kernel = src_img[k_off:k_off+k_sz]
dtb = src_img[dtb_off:dtb_off+dtb_sz]

rd_dir = Path('/tmp/rd_auto')
shutil.rmtree(rd_dir, ignore_errors=True)
rd_dir.mkdir(parents=True)
Path('/tmp/rd_auto_in.cpio.gz').write_bytes(src_img[r_off:r_off+r_sz])
subprocess.run('gzip -dc /tmp/rd_auto_in.cpio.gz | cpio -idmu 2>/dev/null', shell=True, cwd=rd_dir, check=True)

init_sh = r"""#!/bin/sh
/bin/busybox --install -s /bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev 2>/dev/null || mount -t tmpfs tmpfs /dev
mkdir -p /dev/pts /config /run /mnt/cache
mount -t devpts devpts /dev/pts 2>/dev/null || true
mount -t configfs configfs /config 2>/dev/null || true
/bin/busybox mdev -s 2>/dev/null || true

# Enable USB RNDIS gadget (192.168.7.2)
if [ -d /config/usb_gadget ]; then
  G=/config/usb_gadget/g1
  mkdir -p "$G/strings/0x409" "$G/configs/c.1/strings/0x409" "$G/functions/rndis.usb0" 2>/dev/null || true
  echo 0x18d1 > "$G/idVendor" 2>/dev/null || true
  echo 0x4ee7 > "$G/idProduct" 2>/dev/null || true
  echo "RUSTOS-BEGONIA" > "$G/strings/0x409/serialnumber" 2>/dev/null || true
  echo "MiniOS" > "$G/strings/0x409/manufacturer" 2>/dev/null || true
  echo "Begonia-MiniOS" > "$G/strings/0x409/product" 2>/dev/null || true
  ln -sf "$G/functions/rndis.usb0" "$G/configs/c.1/" 2>/dev/null || true
  UDC="$(ls /sys/class/udc 2>/dev/null | head -n1)"
  [ -n "$UDC" ] && echo "$UDC" > "$G/UDC" 2>/dev/null || true
  sleep 1
  for IF in rndis0 usb0; do
    if [ -d "/sys/class/net/$IF" ]; then
      ifconfig "$IF" 192.168.7.2 netmask 255.255.255.0 up 2>/dev/null || true
    fi
  done
fi

# Start persistent root shell on TCP 23
(
  while true; do
    /bin/busybox nc -lk -p 23 -e /bin/sh 2>/dev/null || \
    /bin/busybox nc -l -p 23 -e /bin/sh 2>/dev/null || \
    /bin/busybox tcpsvd -vE 0.0.0.0 23 /bin/sh 2>/dev/null || \
    /bin/busybox telnetd -F -l /bin/sh -p 23 -b 0.0.0.0 2>/dev/null || \
    sleep 2
  done
) &

# Auto-start Mini OS + GPU Mali-G76 from /cache (/dev/sdc41)
(
  for i in 1 2 3 4 5 6 7 8 9 10; do
    [ -b /dev/sdc41 ] && break
    /bin/busybox mdev -s 2>/dev/null || true
    sleep 0.5
  done
  if mount -t ext4 -o rw,noatime /dev/sdc41 /mnt/cache 2>/dev/null; then
    if [ -x /mnt/cache/minios/start-minios.sh ]; then
      /bin/sh /mnt/cache/minios/start-minios.sh >> /tmp/autostart.log 2>&1
    fi
  fi
) &

while true; do
  sleep 60
done
"""

(rd_dir / 'init').write_bytes(init_sh.replace('\r\n', '\n').encode('utf-8'))
os.chmod(rd_dir / 'init', 0o755)
subprocess.run('sh -n init', shell=True, cwd=rd_dir, check=True)
print('sh -n init: OK')

subprocess.run('find . | cpio -H newc -o 2>/dev/null | gzip -9 > /tmp/rd_auto_out.cpio.gz', shell=True, cwd=rd_dir, check=True)
ramdisk = Path('/tmp/rd_auto_out.cpio.gz').read_bytes()

hdr = bytearray(src_img[:page_sz])
struct.pack_into('<I', hdr, 8, len(kernel))
struct.pack_into('<I', hdr, 16, len(ramdisk))
struct.pack_into('<I', hdr, 24, 0)
struct.pack_into('<I', hdr, 1632, 0)
struct.pack_into('<I', hdr, 1648, len(dtb))

sha = hashlib.sha1()
for b in [kernel, ramdisk, b'', b'', dtb]:
    sha.update(b)
    sha.update(struct.pack('<I', len(b)))
hdr[576:608] = sha.digest().ljust(32, b'\x00')

def pad(b):
    r = len(b) % page_sz
    return b if r == 0 else b + b'\x00' * (page_sz - r)

out = pad(bytes(hdr)) + pad(kernel) + pad(ramdisk) + pad(dtb)
out_path = Path('/mnt/e/backups/begonia/boot-minios-begonia-auto.img')
out_path.write_bytes(out)

# Re-verify written file
check = out_path.read_bytes()
assert check[:8] == b'ANDROID!'
sha2 = hashlib.sha1()
for b in [check[k_off:k_off+len(kernel)], check[r_off:r_off+len(ramdisk)], b'', b'', check[r_off+align(len(ramdisk)):r_off+align(len(ramdisk))+len(dtb)]]:
    sha2.update(b)
    sha2.update(struct.pack('<I', len(b)))
assert check[576:596] == sha2.digest()
print(f'VERIFIED {out_path} size={len(out)} k={len(kernel)} r={len(ramdisk)} dtb={len(dtb)} sha1={sha2.hexdigest()}')
