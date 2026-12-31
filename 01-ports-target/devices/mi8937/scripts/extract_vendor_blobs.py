#!/usr/bin/env python3
"""Ekstrak wlan.ko, konfigurasi audio (mixer_paths), Wi-Fi, dan kamera dari vendor.new.dat.br."""

import shutil
import subprocess
import zipfile
from pathlib import Path

ZIP_PATH = Path("/mnt/e/1. Project/031 Xiaomi 3S/lineage-18.1-20261205-UNOFFICIAL-Mi8937_4_19.zip")
OUT_DIR = Path("/mnt/e/1. Project/031 Xiaomi 3S/01-ports-target/devices/mi8937/vendor-blobs")
WORK = Path("/tmp/vendor_work")


def sdat2img(transfer_list: Path, new_dat: Path, out_img: Path) -> None:
    lines = transfer_list.read_text().splitlines()
    blk = 4096
    max_blk = 0
    commands = []
    for line in lines[4:]:
        parts = line.split(" ", 1)
        if parts[0] in ("new", "zero", "erase") and len(parts) == 2:
            nums = [int(x) for x in parts[1].split(",")]
            ranges = [(nums[i], nums[i + 1]) for i in range(1, len(nums), 2)]
            for _, end in ranges:
                max_blk = max(max_blk, end)
            if parts[0] == "new":
                commands.append(ranges)

    with open(new_dat, "rb") as dat, open(out_img, "wb") as img:
        img.truncate(max_blk * blk)
        for ranges in commands:
            for s, e in ranges:
                img.seek(s * blk)
                img.write(dat.read((e - s) * blk))


def main() -> None:
    if WORK.exists():
        shutil.rmtree(WORK)
    WORK.mkdir(parents=True)

    with zipfile.ZipFile(ZIP_PATH) as zf:
        (WORK / "vendor.transfer.list").write_bytes(zf.read("vendor.transfer.list"))
        (WORK / "vendor.new.dat.br").write_bytes(zf.read("vendor.new.dat.br"))

    subprocess.run(["brotli", "-d", str(WORK / "vendor.new.dat.br"), "-o", str(WORK / "vendor.new.dat")], check=True)
    sdat2img(WORK / "vendor.transfer.list", WORK / "vendor.new.dat", WORK / "vendor.img")

    mnt = WORK / "mnt"
    mnt.mkdir()
    subprocess.run(["mount", "-o", "ro,loop", str(WORK / "vendor.img"), str(mnt)], check=True)

    try:
        OUT_DIR.mkdir(parents=True, exist_ok=True)
        # 1. Kernel modules (*.ko, terutama wlan.ko)
        mod_out = OUT_DIR / "modules"
        mod_out.mkdir(exist_ok=True)
        for ko in mnt.rglob("*.ko"):
            shutil.copy2(ko, mod_out / ko.name)
            print(f"[module] {ko.relative_to(mnt)} ({ko.stat().st_size} bytes)")

        # 2. Audio mixer & platform info (Speaker / Mic / Earpiece)
        aud_out = OUT_DIR / "audio"
        aud_out.mkdir(exist_ok=True)
        for pat in ["mixer_paths*.xml", "audio_platform_info*.xml", "audio_policy_configuration.xml"]:
            for f in (mnt / "etc").rglob(pat):
                shutil.copy2(f, aud_out / f.name)
                print(f"[audio]  {f.relative_to(mnt)}")

        # 3. Wi-Fi / WCNSS configs
        wifi_out = OUT_DIR / "wifi"
        wifi_out.mkdir(exist_ok=True)
        for pat in ["WCNSS*", "*wlan*"]:
            for f in (mnt / "etc").rglob(pat):
                if f.is_file():
                    shutil.copy2(f, wifi_out / f.name)
                    print(f"[wifi]   {f.relative_to(mnt)}")

        # 4. Firmware files inside vendor/firmware (jika ada)
        fw_src = mnt / "firmware"
        if fw_src.exists():
            fw_out = OUT_DIR / "firmware"
            fw_out.mkdir(exist_ok=True)
            for f in fw_src.rglob("*"):
                if f.is_file():
                    rel = f.relative_to(fw_src)
                    dest = fw_out / rel
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy2(f, dest)
                    print(f"[fw]     firmware/{rel}")
    finally:
        subprocess.run(["umount", str(mnt)], check=False)
        shutil.rmtree(WORK, ignore_errors=True)


if __name__ == "__main__":
    main()
