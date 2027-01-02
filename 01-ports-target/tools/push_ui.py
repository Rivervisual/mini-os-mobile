#!/usr/bin/env python3
"""Hot-push 1 file ui/*.html atau ui/token.css ke HP (/mnt/cache/minios/ui/) tanpa rebuild/reboot."""

import argparse
import socket
import sys
import time
from pathlib import Path

REMOTE_DIR = "/mnt/cache/minios/ui"


def sh(host: str, port: int, cmd: str, timeout: int = 10) -> str:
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
    ap = argparse.ArgumentParser(description="Push HTML/CSS hot-reload override ke HP (<1 detik)")
    ap.add_argument("file", nargs="?", help="Path file lokal (mis. 04-mini-os/crates/os-ui/ui/settings.html)")
    ap.add_argument("--host", default="192.168.7.2")
    ap.add_argument("--port", type=int, default=23)
    ap.add_argument("--xfer-port", type=int, default=4445)
    ap.add_argument("--clear", action="store_true", help="Hapus semua override hot-reload di HP")
    args = ap.parse_args()

    if args.clear:
        sh(args.host, args.port, f"rm -rf {REMOTE_DIR} && mkdir -p {REMOTE_DIR}")
        print(f"[push-ui] Cleared {REMOTE_DIR}")
        return 0

    if not args.file:
        ap.error("berikan path file atau --clear")

    p = Path(args.file)
    if not p.is_file():
        print(f"ERROR: file tidak ditemukan: {p}", file=sys.stderr)
        return 1

    data = p.read_bytes()
    remote = f"{REMOTE_DIR}/{p.name}"
    tmp = f"{remote}.new"
    sh(args.host, args.port, f"mkdir -p {REMOTE_DIR}")

    s_ctrl = socket.create_connection((args.host, args.port), timeout=10)
    s_ctrl.sendall(f"/bin/busybox nc -l -p {args.xfer_port} > {tmp}\nexit\n".encode())
    s_ctrl.shutdown(socket.SHUT_WR)
    time.sleep(0.15)

    s_data = socket.create_connection((args.host, args.xfer_port), timeout=10)
    s_data.sendall(data)
    s_data.shutdown(socket.SHUT_WR)
    s_data.close()
    s_ctrl.close()
    time.sleep(0.1)

    sh(args.host, args.port, f"mv -f {tmp} {remote}")
    print(f"[push-ui] Pushed {p.name} ({len(data)} bytes) -> {remote} (auto-reload <1s)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
