#!/usr/bin/env python3
"""Health-check 1 perintah (read-only) untuk perangkat Mini OS + DockDroid."""

import argparse
import re
import socket
import sys


def sh(host: str, port: int, cmd: str, timeout: int = 12) -> str:
    s = socket.create_connection((host, port), timeout=timeout)
    s.settimeout(timeout)
    s.sendall((cmd.rstrip("\n") + "\nexit\n").encode())
    s.shutdown(socket.SHUT_WR)
    chunks = []
    while True:
        try:
            d = s.recv(65536)
            if not d:
                break
            chunks.append(d)
        except (socket.timeout, ConnectionResetError):
            break
    s.close()
    return b"".join(chunks).decode("utf-8", errors="replace")


def main() -> int:
    ap = argparse.ArgumentParser(description="Health-check Mini OS + DockDroid via USB RNDIS shell")
    ap.add_argument("--host", default="192.168.7.2", help="IP target HP (default: 192.168.7.2)")
    ap.add_argument("--port", type=int, default=23, help="Port nc root shell (default: 23)")
    args = ap.parse_args()

    probe = """
echo '@@UPTIME@@'; uptime
echo '@@OSINIT@@'; ps | grep '/os-init' | grep -v grep | head -n 1
echo '@@DOCKDROID@@'; /var/lib/dockdroid/dockdroid status 2>&1 || true
echo '@@MEM@@'; grep -E '^(MemTotal|MemAvailable):' /proc/meminfo
echo '@@GPULAMBAT@@'; grep -c 'LAMBAT' /run/os-gpu.log 2>/dev/null || echo '0'
echo '@@SENSERR@@'; dmesg | grep -Ec 'store_batch param error|input buffull|dropped currWp' || echo '0'
echo '@@NET@@'; ip -4 addr show wlan0 2>/dev/null | grep inet | head -n 1 || echo 'down'
"""
    raw = sh(args.host, args.port, probe)

    sections = {}
    cur = None
    for line in raw.splitlines():
        m = re.match(r"^@@([A-Z]+)@@$", line.strip())
        if m:
            cur = m.group(1)
            sections[cur] = []
        elif cur:
            sections[cur].append(line.strip())

    def get(key: str) -> str:
        return " ".join(x for x in sections.get(key, []) if x)

    failed = False
    print(f"=== Mini OS Health Check ({args.host}:{args.port}) ===")
    print(f"  Uptime      : {get('UPTIME') or 'n/a'}")

    os_init_ok = bool(get("OSINIT"))
    print(f"  os-init     : {'PASS' if os_init_ok else 'FAIL'} ({get('OSINIT') or 'not running'})")
    failed |= not os_init_ok

    dd = get("DOCKDROID")
    dd_ok = "ready=true" in dd
    print(f"  DockDroid   : {'PASS' if dd_ok else 'WARN'} ({dd or 'n/a'})")

    print(f"  Memory      : {get('MEM') or 'n/a'}")

    gpu_vals = [int(x) for x in sections.get("GPULAMBAT", []) if x.isdigit()]
    gpu_lambat = gpu_vals[0] if gpu_vals else 0
    print(f"  GPU LAMBAT  : {'PASS' if gpu_lambat == 0 else 'FAIL'} ({gpu_lambat} baris)")
    failed |= gpu_lambat > 0

    sens_vals = [int(x) for x in sections.get("SENSERR", []) if x.isdigit()]
    sens_err = sens_vals[0] if sens_vals else 0
    print(f"  Sensor Errs : {'PASS' if sens_err == 0 else 'FAIL'} ({sens_err} baris di dmesg)")
    failed |= sens_err > 0

    print(f"  Wi-Fi wlan0 : {get('NET') or 'down'}")
    print(f"=== Result: {'FAIL' if failed else 'PASS'} ===")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
