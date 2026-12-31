#!/usr/bin/env python3
"""Unpack Android boot.img (v0/v1/v2) dan repack image Rust OS untuk Mi8937."""

import hashlib
import json
import os
import struct
import sys
import zipfile
from pathlib import Path


def align(n: int, page_size: int) -> int:
    return ((n + page_size - 1) // page_size) * page_size


def unpack_from_zip(zip_path: Path, out_dir: Path) -> None:
    out_dir.mkdir(parents=True, exist_ok=True)
    boot_path = out_dir / "stock-boot.img"
    with zipfile.ZipFile(zip_path) as zf:
        boot_path.write_bytes(zf.read("boot.img"))

    data = boot_path.read_bytes()
    magic = data[:8]
    if magic != b"ANDROID!":
        raise RuntimeError(f"Magic tidak valid: {magic!r}")

    (
        k_size,
        k_addr,
        r_size,
        r_addr,
        s_size,
        s_addr,
        tags_addr,
        page_size,
        hdr_ver,
        os_ver,
    ) = struct.unpack("<10I", data[8:48])

    name = data[48:64].split(b"\x00", 1)[0].decode("utf-8", errors="replace")
    cmdline = data[64:576].split(b"\x00", 1)[0].decode("utf-8", errors="replace")
    extra_cmd = data[608:1632].split(b"\x00", 1)[0].decode("utf-8", errors="replace")

    k_off = page_size
    r_off = k_off + align(k_size, page_size)

    (out_dir / "kernel-Image.gz-dtb").write_bytes(data[k_off : k_off + k_size])
    (out_dir / "stock-ramdisk.cpio.gz").write_bytes(data[r_off : r_off + r_size])

    meta = {
        "header_version": hdr_ver,
        "os_version": os_ver,
        "page_size": page_size,
        "kernel_size": k_size,
        "kernel_addr": hex(k_addr),
        "ramdisk_size": r_size,
        "ramdisk_addr": hex(r_addr),
        "second_size": s_size,
        "second_addr": hex(s_addr),
        "tags_addr": hex(tags_addr),
        "name": name,
        "cmdline": cmdline,
        "extra_cmdline": extra_cmd,
    }
    (out_dir / "boot-meta.json").write_text(json.dumps(meta, indent=2), encoding="utf-8")
    print(json.dumps(meta, indent=2))


def pack_boot_img(meta_path: Path, kernel_path: Path, ramdisk_path: Path, out_img: Path, cmdline_override: str | None = None) -> None:
    meta = json.loads(meta_path.read_text(encoding="utf-8"))
    page_size = int(meta["page_size"])
    k_addr = int(meta["kernel_addr"], 16)
    r_addr = int(meta["ramdisk_addr"], 16)
    s_addr = int(meta["second_addr"], 16)
    tags_addr = int(meta["tags_addr"], 16)
    os_ver = int(meta["os_version"])

    kernel = kernel_path.read_bytes()
    ramdisk = ramdisk_path.read_bytes()

    cmdline = (cmdline_override if cmdline_override is not None else meta["cmdline"]).encode("utf-8")[:511]
    extra_cmd = meta["extra_cmdline"].encode("utf-8")[:1023]
    name = meta["name"].encode("utf-8")[:15]

    sha = hashlib.sha1()
    sha.update(kernel)
    sha.update(struct.pack("<I", len(kernel)))
    sha.update(ramdisk)
    sha.update(struct.pack("<I", len(ramdisk)))
    sha.update(b"")
    sha.update(struct.pack("<I", 0))
    digest = sha.digest().ljust(32, b"\x00")

    hdr = bytearray(page_size)
    hdr[0:8] = b"ANDROID!"
    struct.pack_into(
        "<10I",
        hdr,
        8,
        len(kernel),
        k_addr,
        len(ramdisk),
        r_addr,
        0,
        s_addr,
        tags_addr,
        page_size,
        0,  # v0 header (kompatibel penuh dengan aboot & fastboot boot)
        os_ver,
    )
    hdr[48 : 48 + len(name)] = name
    hdr[64 : 64 + len(cmdline)] = cmdline
    hdr[576:608] = digest
    hdr[608 : 608 + len(extra_cmd)] = extra_cmd

    def pad_page(b: bytes) -> bytes:
        rem = len(b) % page_size
        return b if rem == 0 else b + b"\x00" * (page_size - rem)

    out_img.write_bytes(bytes(hdr) + pad_page(kernel) + pad_page(ramdisk))
    print(f"Packed {out_img} ({out_img.stat().st_size} bytes)")


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "unpack":
        unpack_from_zip(Path(sys.argv[2]), Path(sys.argv[3]))
    elif cmd == "pack":
        pack_boot_img(
            Path(sys.argv[2]),
            Path(sys.argv[3]),
            Path(sys.argv[4]),
            Path(sys.argv[5]),
            sys.argv[6] if len(sys.argv) > 6 else None,
        )
