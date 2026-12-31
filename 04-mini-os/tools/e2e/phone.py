"""Kendali HP lewat USB debug bridge: run(), push(), shot()."""
import functools, socket, struct, sys, threading, time, zlib
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer

PHONE, HOST = ("172.16.42.1", 2323), "172.16.42.2"

def run(cmd, timeout=60):
    s = socket.create_connection(PHONE, timeout=5); s.settimeout(1)
    def rd(limit):
        out, end = b"", time.time() + limit
        while time.time() < end:
            try:
                d = s.recv(65536)
                if not d: break
                out += d
                if out.rstrip().endswith(b"dbg>"): break
            except socket.timeout: pass
        return out.decode(errors="replace")
    rd(3); s.sendall(("sh " + cmd + "\n").encode())
    r = rd(timeout); s.close()
    return r.replace("dbg>", "").strip()

def push(local_dir, name, dest):
    class H(SimpleHTTPRequestHandler):
        def log_message(self, *a): pass
    h = ThreadingHTTPServer((HOST, 18081), functools.partial(H, directory=local_dir))
    threading.Thread(target=h.serve_forever, daemon=True).start()
    try: return run(f"wget -q -O {dest} http://{HOST}:18081/{name} && chmod 755 {dest} && echo ok")
    finally: h.shutdown(); h.server_close()

def shot(path):
    """Halaman framebuffer yang sedang tampil, disimpan sebagai PNG setengah ukuran."""
    y = int(run("cat /sys/class/graphics/fb0/pan").split("\n")[0].split(",")[1])
    l = socket.socket(); l.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    l.bind((HOST, 18082)); l.listen(1); l.settimeout(20)
    t = threading.Thread(target=run, args=(f"dd if=/dev/fb0 bs=2944 skip={y} count=1280 2>/dev/null | nc {HOST} 18082",))
    t.start(); c, _ = l.accept(); c.settimeout(10); buf = bytearray()
    while len(buf) < 2944 * 1280:
        d = c.recv(1 << 20)
        if not d: break
        buf += d
    c.close(); l.close(); t.join()
    rows = bytearray()
    for r in range(0, 1280, 2):
        line = buf[r * 2944: r * 2944 + 2880]
        rows.append(0)
        for x in range(0, 2880, 8):
            rows += bytes((line[x + 2], line[x + 1], line[x]))
    def chunk(k, d): return struct.pack(">I", len(d)) + k + d + struct.pack(">I", zlib.crc32(k + d))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", 360, 640, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(bytes(rows))) + chunk(b"IEND", b""))

if __name__ == "__main__":
    for a in sys.argv[1:]:
        print(run(a))
