#!/usr/bin/env python3
"""Pack direktori staging menjadi initramfs (newc cpio + gzip). Semua file di-set executable (0755)."""
import gzip, os, stat, sys
from pathlib import Path


def pad4(n): return (4 - (n % 4)) % 4


def entry(ino, mode, name, data=b"", rmaj=0, rmin=0):
    nb = name.encode() + b"\0"
    h = ("070701" + f"{ino:08x}{mode:08x}{0:08x}{0:08x}{1:08x}{0:08x}{len(data):08x}"
         f"{0:08x}{0:08x}{rmaj:08x}{rmin:08x}{len(nb):08x}{0:08x}").encode()
    out = bytearray(h + nb)
    out += b"\0" * pad4(len(out))
    if data:
        out += data + b"\0" * pad4(len(data))
    return bytes(out)


def main():
    if len(sys.argv) != 3:
        print("usage: pack-initramfs.py <staging> <out.cpio.gz>"); return 1
    src, dst = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    dst.parent.mkdir(parents=True, exist_ok=True)
    buf, ino = bytearray(), 1
    for name, mode, a, b in [("dev", stat.S_IFDIR | 0o755, 0, 0),
                             ("dev/console", stat.S_IFCHR | 0o600, 5, 1),
                             ("dev/null", stat.S_IFCHR | 0o666, 1, 3)]:
        buf += entry(ino, mode, name, rmaj=a, rmin=b); ino += 1
    for root, dirs, files in os.walk(src):
        dirs.sort(); files.sort()
        rel = Path(root).relative_to(src)
        for d in dirs:
            buf += entry(ino, stat.S_IFDIR | 0o755, (rel / d).as_posix()); ino += 1
        for f in files:
            data = (Path(root) / f).read_bytes()
            buf += entry(ino, stat.S_IFREG | 0o755, (rel / f).as_posix(), data); ino += 1
    buf += entry(0, 0, "TRAILER!!!")
    with gzip.open(dst, "wb", compresslevel=9) as gz:
        gz.write(buf)
    print(f"Packed {ino - 1} entries -> {dst} ({dst.stat().st_size} bytes)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
