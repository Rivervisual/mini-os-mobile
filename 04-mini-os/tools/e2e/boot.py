"""Boot image dari RAM (tanpa flash), tunggu bridge, pasang alat sentuh."""
import os, subprocess, sys, time, phone

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
FASTBOOT = os.path.join(ROOT, "platform-tools", "fastboot.exe")

def boot(img, touch_dir):
    phone.run("sync; reboot-bootloader" if False else "sync")
    import socket
    s = socket.create_connection(phone.PHONE, timeout=5); time.sleep(1); s.sendall(b"reboot-bootloader\n"); time.sleep(2); s.close()
    subprocess.run([FASTBOOT, "boot", img], check=True, timeout=180)
    start = time.time()
    while True:
        try:
            if "ok" in phone.run("echo ok", 5): break
        except OSError: pass
        if time.time() - start > 180: raise SystemExit("bridge tidak muncul")
        time.sleep(3)
    print(f"bridge naik {time.time()-start:.0f}s", phone.push(touch_dir, "touch", "/tmp/touch"))

if __name__ == "__main__":
    boot(sys.argv[1], sys.argv[2])
