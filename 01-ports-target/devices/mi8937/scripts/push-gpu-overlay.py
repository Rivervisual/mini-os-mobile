#!/usr/bin/env python3
"""
Push 42-file Adreno 505 GPU overlay (64-bit & 32-bit) langsung ke
/var/lib/dockdroid/overlays/gpu-overlay/ di Redmi 3S lewat USB RNDIS (172.16.42.1:2323).
"""
import io
import os
import socket
import tarfile
import threading
import time
from http.server import BaseHTTPRequestHandler, HTTPServer

PHONE_IP = "172.16.42.1"
PHONE_PORT = 2323
HOST_IP = "172.16.42.2"
HTTP_PORT = 18080
SRC_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "vendor-blobs", "gpu-full")


def build_tar_bytes() -> tuple[bytes, int]:
    buf = io.BytesIO()
    count = 0
    with tarfile.open(fileobj=buf, mode="w") as tf:
        for root, _, files in os.walk(SRC_DIR):
            for name in sorted(files):
                full = os.path.join(root, name)
                rel = os.path.relpath(full, SRC_DIR).replace("\\", "/")
                tf.add(full, arcname=rel)
                count += 1
    return buf.getvalue(), count


def cmd_exec(sock: socket.socket, cmd: str, wait: float = 0.6) -> str:
    sock.sendall((cmd + "\n").encode())
    time.sleep(wait)
    out = b""
    try:
        while True:
            d = sock.recv(8192)
            if not d:
                break
            out += d
    except socket.timeout:
        pass
    return out.decode(errors="replace")


def main():
    if not os.path.isdir(SRC_DIR):
        raise SystemExit(f"Folder tidak ditemukan: {SRC_DIR}")
    tar_data, file_count = build_tar_bytes()
    print(f"[1/4] Tar in-memory siap: {file_count} file ({len(tar_data) / (1024 * 1024):.1f} MB)")

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            self.send_response(200)
            self.send_header("Content-Length", str(len(tar_data)))
            self.send_header("Content-Type", "application/x-tar")
            self.end_headers()
            self.wfile.write(tar_data)

        def log_message(self, *args):
            pass

    httpd = HTTPServer(("0.0.0.0", HTTP_PORT), Handler)
    t = threading.Thread(target=httpd.serve_forever, daemon=True)
    t.start()

    print(f"[2/4] Menghubungkan ke Redmi 3S ({PHONE_IP}:{PHONE_PORT})...")
    s = socket.create_connection((PHONE_IP, PHONE_PORT), timeout=5)
    s.settimeout(2.0)
    try:
        _ = s.recv(4096)
    except socket.timeout:
        pass

    cap = cmd_exec(s, "cat /sys/class/power_supply/battery/capacity", 0.3)
    print(f"      Baterai HP: {cap.strip().splitlines()[0] if cap.strip() else '?'}%")

    print(f"[3/4] Transfer & ekstrak overlay ke /var/lib/dockdroid/overlays/gpu-overlay/...")
    dl_cmd = (
        f"sh rm -rf /var/lib/dockdroid/overlays/gpu-overlay && "
        f"mkdir -p /var/lib/dockdroid/overlays/gpu-overlay && "
        f"wget -q -O - http://{HOST_IP}:{HTTP_PORT}/gpu.tar | tar -xf - -C /var/lib/dockdroid/overlays/gpu-overlay && "
        f"find /var/lib/dockdroid/overlays/gpu-overlay -type f | wc -l"
    )
    res = cmd_exec(s, dl_cmd, 4.0)
    print("      Hasil:", res.strip())

    print("[4/4] Selesai! Menutup server HTTP.")
    s.sendall(b"exit\n")
    s.close()
    httpd.shutdown()


if __name__ == "__main__":
    main()
