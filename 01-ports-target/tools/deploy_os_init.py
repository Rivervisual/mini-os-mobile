#!/usr/bin/env python3
"""Deploy atomik binary os-init ke HP lewat BusyBox nc + verifikasi SHA1 + reboot opsional."""

import argparse
import hashlib
import socket
import sys
import time
from pathlib import Path


def sh(host: str, port: int, cmd: str, timeout: int = 15) -> str:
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
    ap = argparse.ArgumentParser(description="Deploy atomik os-init via USB RNDIS nc shell")
    ap.add_argument("--host", default="192.168.7.2", help="IP target HP (default: 192.168.7.2)")
    ap.add_argument("--port", type=int, default=23, help="Port nc root shell (default: 23)")
    ap.add_argument("--xfer-port", type=int, default=4444, help="Port transfer TCP sementara (default: 4444)")
    ap.add_argument("--bin", required=True, help="Path file binary lokal (mis. target/.../ukur/os-init)")
    ap.add_argument("--dest", default="/mnt/cache/minios/os-init", help="Path tujuan di HP")
    ap.add_argument("--no-reboot", action="store_true", help="Jangan reboot setelah swap")
    ap.add_argument("--wait-timeout", type=int, default=90, help="Batas waktu tunggu boot ulang (detik)")
    args = ap.parse_args()

    bin_path = Path(args.bin)
    if not bin_path.is_file():
        print(f"ERROR: file tidak ditemukan: {bin_path}", file=sys.stderr)
        return 1

    data = bin_path.read_bytes()
    local_size = len(data)
    local_sha1 = hashlib.sha1(data).hexdigest()
    tmp_dest = f"{args.dest}.new"
    print(f"[deploy] LOCAL  size={local_size} sha1={local_sha1}")

    s_ctrl = socket.create_connection((args.host, args.port), timeout=15)
    s_ctrl.sendall(f"/bin/busybox nc -l -p {args.xfer_port} > {tmp_dest}\nexit\n".encode())
    s_ctrl.shutdown(socket.SHUT_WR)
    time.sleep(0.8)

    s_data = socket.create_connection((args.host, args.xfer_port), timeout=60)
    s_data.settimeout(60)
    s_data.sendall(data)
    s_data.shutdown(socket.SHUT_WR)
    while True:
        try:
            if not s_data.recv(1024):
                break
        except socket.timeout:
            break
    s_data.close()

    s_ctrl.settimeout(30)
    while True:
        try:
            if not s_ctrl.recv(4096):
                break
        except socket.timeout:
            break
    s_ctrl.close()

    verify = sh(args.host, args.port, f"ls -la {tmp_dest}; sha1sum {tmp_dest}")
    print("[deploy] REMOTE", verify.strip())
    if local_sha1 not in verify:
        print("[deploy] ERROR: SHA1 tidak cocok! Swap dibatalkan.", file=sys.stderr)
        return 1

    if args.no_reboot:
        out = sh(args.host, args.port, f"chmod 755 {tmp_dest}; mv -f {tmp_dest} {args.dest}; sync; sha1sum {args.dest}")
        print("[deploy] SWAP OK (tanpa reboot):", out.strip())
        return 0

    print("[deploy] SHA1 cocok! Swap atomik + reboot -f...")
    sh(args.host, args.port, f"chmod 755 {tmp_dest}; mv -f {tmp_dest} {args.dest}; sync; /bin/busybox reboot -f", timeout=10)

    deadline = time.time() + args.wait_timeout
    time.sleep(8)
    while time.time() < deadline:
        try:
            out = sh(
                args.host,
                args.port,
                f"uptime; ps | grep -E 'os-init|dockdroid' | grep -v grep; sha1sum {args.dest}",
                timeout=5,
            )
            if "os-init" in out and local_sha1 in out:
                print("[deploy] BACK ONLINE:")
                print(out.strip())
                return 0
        except Exception:
            pass
        time.sleep(2)

    print("[deploy] ERROR: HP tidak kembali online dalam batas waktu.", file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main())
