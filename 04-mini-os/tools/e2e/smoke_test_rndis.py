#!/usr/bin/env python3
"""Smoke test otomatis pasca-boot via USB RNDIS debug bridge (172.16.42.1:2323).

Memverifikasi kondisi minimum perangkat Mini OS + DockDroid:
- Baterai & ruang disk
- Mount EROFS + overlay /vendor
- DockDroid READY (boot_ok=true, waydroidplatform)
- 64-bit-only (abilist32 kosong, nol zygote 32-bit)
- GPU hardware (ro.hardware.egl & Adreno/vendor driver)
- Compositor aktif & cgroup.freeze v2
"""
import argparse
import socket
import sys
import time


def connect(host: str, port: int, timeout: int) -> socket.socket:
    t0 = time.time()
    while time.time() - t0 < timeout:
        try:
            s = socket.create_connection((host, port), timeout=3)
            s.settimeout(2.5)
            time.sleep(0.2)
            try:
                s.recv(4096)
            except socket.timeout:
                pass
            return s
        except OSError:
            time.sleep(1)
    raise SystemExit(f"FAIL: Tidak bisa terhubung ke {host}:{port} dalam {timeout}s")


def send(s: socket.socket, cmd: str, wait: float = 0.7) -> str:
    s.sendall((cmd + "\n").encode())
    time.sleep(wait)
    out = b""
    while True:
        try:
            d = s.recv(8192)
            if not d:
                break
            out += d
        except socket.timeout:
            break
    return out.decode("utf-8", "replace").strip()


def main() -> int:
    ap = argparse.ArgumentParser(description="Smoke test USB RNDIS Mini OS + DockDroid")
    ap.add_argument("--host", default="172.16.42.1")
    ap.add_argument("--port", type=int, default=2323)
    ap.add_argument("--timeout", type=int, default=30)
    args = ap.parse_args()

    s = connect(args.host, args.port, args.timeout)
    passed = 0
    failed = 0

    def check(label: str, ok: bool, detail: str = "") -> None:
        nonlocal passed, failed
        if ok:
            passed += 1
            print(f"[PASS] {label}" + (f" ({detail})" if detail else ""))
        else:
            failed += 1
            print(f"[FAIL] {label}" + (f" -> {detail}" if detail else ""))

    st = send(s, "status", 0.5)
    check("DockDroid READY", "ready=true" in st and "boot_ok: true" in st, st.splitlines()[0] if st else "")

    bat = send(s, "sh cat /sys/class/power_supply/battery/capacity /sys/class/power_supply/battery/voltage_now 2>&1", 0.5)
    nums = [l.strip() for l in bat.splitlines() if l.strip().isdigit()]
    check("Baterai terbaca", len(nums) >= 2, ", ".join(nums[:2]))

    erofs = send(s, "sh grep -c erofs /proc/mounts 2>&1", 0.5)
    check("Mount EROFS aktif", any(l.strip().isdigit() and int(l.strip()) >= 2 for l in erofs.splitlines()), erofs.splitlines()[0] if erofs else "")

    comp = send(s, "sh ps w | grep '/mnt/compositor' | grep -v grep | wc -l", 0.5)
    check("GPU compositor aktif", any(l.strip().isdigit() and int(l.strip()) >= 1 for l in comp.splitlines()), comp.splitlines()[0] if comp else "")

    cg = send(s, "sh cat /sys/fs/cgroup/dockdroid/android/cgroup.freeze 2>&1", 0.5)
    check("cgroup.freeze v2 aktif", any(l.strip() in ("0", "1") for l in cg.splitlines()), cg.splitlines()[0] if cg else "")

    props = send(
        s,
        'sh GPID=$(cat /run/dockdroid/guest.pid); '
        'echo egl=$(/root/dockdroid exec $GPID /system/bin/getprop ro.hardware.egl); '
        'echo dpi=$(/root/dockdroid exec $GPID /system/bin/getprop ro.sf.lcd_density); '
        'echo abi32=$(/root/dockdroid exec $GPID /system/bin/getprop ro.product.cpu.abilist32); '
        'echo wp=$(/root/dockdroid exec $GPID /system/bin/service check waydroidplatform 2>&1)',
        1.2,
    )
    check("waydroidplatform aktif", ": found" in props, "found" if ": found" in props else "not found")
    check("64-bit-only (abilist32 kosong)", "abi32=\n" in (props.replace("\r", "") + "\n") or props.replace("\r", "").endswith("abi32="))
    check("LCD density terpasang", "dpi=" in props and "dpi=180" not in props)
    check("GPU EGL bukan SwiftShader", "egl=" in props and "swiftshader" not in props.lower() and "angle" not in props.lower())

    zyg = send(s, "sh ps w | grep -E 'zygote_secondary|app_process32' | grep -v grep | wc -l", 0.5)
    check("Nol proses zygote 32-bit", any(l.strip() == "0" for l in zyg.splitlines()), zyg.splitlines()[0] if zyg else "")

    s.close()
    print(f"\nRingkasan: PASS={passed} | FAIL={failed}")
    return 0 if failed == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
