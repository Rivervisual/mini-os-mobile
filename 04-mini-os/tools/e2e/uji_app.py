#!/usr/bin/env python3
"""Uji buka-tutup app di layar HP lewat bridge USB, lalu cetak ringkasannya saja.

App dibuka dengan sentuhan buatan dari All apps, jadi semuanya terlihat di layar.
Layar harus tidak terkunci dan tidak disentuh selama uji (sekitar 4 menit).

    python uji_app.py                     # semua tahap
    python uji_app.py --log hasil.txt     # simpan catatan mentah
"""
import argparse
import re
import socket
import struct
import time

HOST = ("172.16.42.1", 2323)
TOUCH = "/dev/input/event5"
# Posisi baris All apps (y) pada layar 720x1280, per posisi gulir: atas, tengah, bawah.
ANDROID = {
    "ABenchMark": "com.antutu.ABenchMark",
    "Aurora": "com.aurora.store",
    "Brave": "com.brave.browser",
    "Geekbench": "com.primatelabs.geekbench",
    "GpuStress": "com.android.gpu_emulation_stress_test",
}
PAGES = [
    ("atas", 240, ["ABenchMark", "AndroidApps", "Aurora", "Brave", "Browser", "Calculator", "Calendar", "Camera", "Clock"]),
    ("tengah", 436, ["Contacts", "Files", "Geekbench", "GpuStress", "Memory"]),
    ("bawah", 215, ["Music", "Notes", "Phone", "Photos", "Settings", "Tasks", "Terminal", "Water", "Weather"]),
]
ROW_H = 104


def run(cmd, timeout=25):
    s = socket.create_connection(HOST, timeout=5)
    s.settimeout(timeout)
    buf = b""
    while b"dbg> " not in buf:
        buf += s.recv(4096)
    s.sendall(("sh " + cmd + "\n").encode())
    buf = b""
    while b"dbg> " not in buf:
        part = s.recv(65536)
        if not part:
            break
        buf += part
    s.close()
    return buf.decode("utf-8", "replace").replace("dbg> ", "").strip()


def event(kind, code, value):
    return "".join("\\%03o" % b for b in struct.pack("<qqHHi", 0, 0, kind, code, value))


def gesture(name, x0, y0, x1, y1, n):
    lines = [name + "(){"]
    for i in range(n):
        x, y = x0 + (x1 - x0) * i // max(1, n - 1), y0 + (y1 - y0) * i // max(1, n - 1)
        first = event(3, 47, 0) + event(3, 57, 99) + event(1, 330, 1) if i == 0 else ""
        lines.append("printf '%s' >&3; usleep 11000" % (first + event(3, 53, x) + event(3, 54, y) + event(0, 0, 0)))
    lines.append("printf '%s' >&3; }" % (event(3, 57, -1) + event(1, 330, 0) + event(0, 0, 0)))
    return lines


def script():
    out = ["exec 3>" + TOUCH]
    for _, y0, names in PAGES:
        for i, name in enumerate(names):
            y = y0 + ROW_H * i - (7 if y0 == 215 and i else 0)
            out += gesture("buka_" + name, 300, y, 300, y, 3)
    out += gesture("rumah", 360, 1255, 360, 1255, 3)
    out += gesture("daftar", 620, 700, 120, 700, 9)
    out += gesture("naik", 360, 300, 360, 1050, 8)
    out += gesture("kecil", 700, 700, 700, 712, 4)
    # Ditahan sebentar sebelum dilepas supaya daftar tidak terlempar.
    drag = gesture("seret", 360, 900, 360, 380, 14)
    hold = "".join([event(3, 53, 360), event(3, 54, 381), event(0, 0, 0)])
    drag[-1] = "sleep 0.25; printf '%s' >&3; usleep 30000; " % hold + drag[-1]
    out += drag
    pids = "; ".join('p=$(pidof %s); echo -n " %s=${p%%%% *}"' % (pkg, n) for n, pkg in ANDROID.items())
    out.append("""
M=/run/gpuroot/mnt
catat(){ echo -n "CATAT $1 $(awk '/MemAvail/{a=$2}/SwapTotal/{t=$2}/SwapFree/{s=$2}END{printf "%%d %%d",a/1024,(t-s)/1024}' /proc/meminfo)"; %s; echo; }
frame(){ tail -n +$((G+1)) /run/os-gpu.log | grep LAMBAT | sed "s/^/$1 /"; G=$(wc -l < /run/os-gpu.log); }
ke_daftar(){ rumah; sleep 0.7; daftar; sleep 0.7; }
coba(){ G=$(wc -l < /run/os-gpu.log); [ $1 = normal ] && ( sleep 0.25; touch $M/shot ) & buka_$2; sleep $3
 [ -s $M/screen.raw ] && gzip -1 -c $M/screen.raw > /run/uji_foto/$2.gz; rm -f $M/screen.raw $M/shot
 catat $1:$2; ke_daftar; frame "F $1:$2"; }
P=$(cat /run/dockdroid/guest.pid); A="/root/dockdroid exec $P"
mkdir -p /run/uji_foto; $A /system/bin/logcat -b events -c; D0=$(wc -l < /run/os-diag.log)
ke_daftar; catat awal""" % pids)
    for turn in ("normal", "cepat"):
        for page, _, names in PAGES:
            if page == "atas":
                out.append("seret; sleep 0.8; seret; sleep 0.8; seret; sleep 0.8; naik; sleep 1.5")
            elif page == "tengah":
                out.append("seret; sleep 0.8; kecil; sleep 0.8")
            else:
                out.append("seret; sleep 0.8; seret; sleep 0.8; seret; sleep 0.8")
            for name in names:
                wait = (5 if name in ANDROID else 1.5) if turn == "normal" else 1
                out.append("coba %s %s %s" % (turn, name, wait))
    out.append("""sleep 5; catat akhir
echo "TETAP os-init=$(awk '/VmRSS/{print int($2/1024)}' /proc/1/status) compositor=$(awk '/VmRSS/{print int($2/1024)}' /proc/$(pidof compositor)/status)"
$A /system/bin/logcat -d -b events | grep -E 'activity_launch_time|am_kill|killinfo|am_proc_died|am_low_memory|am_anr|am_crash'
tail -n +$((D0+1)) /run/os-diag.log | sed 's/^/DIAG /' | cut -c1-120
echo SELESAI""")
    return "\n".join(out) + "\n"


def push(text, dst):
    run(": > " + dst)
    # Satu baris perintah server terbatas, jadi kirim bertahap.
    import base64
    import gzip

    data = base64.b64encode(gzip.compress(text.encode())).decode()
    for i in range(0, len(data), 1500):
        run("echo -n '%s' >> %s.b64" % (data[i : i + 1500], dst))
    run("base64 -d %s.b64 | gzip -d > %s; rm -f %s.b64" % (dst, dst, dst))


def report(log):
    slow = {}
    for key, us in re.findall(r"^F (\S+) LAMBAT.*?total (\d+) us", log, re.M):
        slow.setdefault(key, []).append(int(us) / 1000)
    rows = re.findall(r"^CATAT (\S+) (\d+) (\d+)(.*)$", log, re.M)
    print("%-20s %6s %5s %14s  %s" % ("app", "RAM", "swap", "frame lambat", "app Android hidup"))
    seen, restarts = {}, []
    for stage, avail, swap, rest in rows:
        alive = {n: p for n, p in re.findall(r"(\w+)=(\d*)", rest) if p}
        restarts += [stage + "/" + n for n, p in alive.items() if seen.get(n, p) != p]
        seen.update(alive)
        late = slow.get(stage, [])
        note = "%d (%.0f ms)" % (len(late), max(late)) if late else "0"
        print("%-20s %6s %5s %14s  %d" % (stage, avail, swap, note, len(alive)))
    total = [v for vs in slow.values() for v in vs]
    print("\nframe lambat: %d, terburuk %.0f ms" % (len(total), max(total, default=0)))
    print("proses app dimulai ulang:", restarts or 0)
    for app, pkg in ANDROID.items():
        print("waktu buka %-11s %s ms" % (app, re.findall(r"activity_launch_time.*?%s/[^,]*,(\d+)" % re.escape(pkg), log)))
    for key in ("killinfo", "am_kill", "am_proc_died", "am_low_memory", "am_anr", "am_crash"):
        print("%-13s %d" % (key, len(re.findall(key + r"\b", log))))
    stuck = [int(v) for v in re.findall(r"DIAG .*LAMBAT.*total=(\d+)", log)]
    lag = [float(v) for v in re.findall(r"telat_max=([\d.]+)", log)]
    print("loop layar tertahan: %d kali, terlama %d ms" % (len(stuck), max(stuck, default=0)))
    print("sentuhan telat terburuk: %.1f ms" % max(lag, default=0))
    print("".join(re.findall(r"TETAP.*", log)), "MB")


def photos(path):
    import base64
    import gzip

    from PIL import Image, ImageDraw

    names = [n for _, _, ns in PAGES for n in ns]
    sheet = Image.new("RGB", (12 * 120, 2 * 228), "black")
    for i, n in enumerate(names):
        m = re.search(r"DATA:(.*?):END", run("echo DATA:$(base64 /run/uji_foto/%s.gz | tr -d '\\n'):END" % n), re.S)
        x, y = i % 12 * 120, i // 12 * 228
        ImageDraw.Draw(sheet).text((x + 4, y), n, "white")
        try:
            raw = gzip.decompress(base64.b64decode(re.sub(r"\s", "", m[1])))
            sheet.paste(Image.frombytes("RGBA", (720, 1280), raw).convert("RGB").resize((118, 210)), (x, y + 14))
        except Exception:
            pass
    sheet.save(path)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--log")
    p.add_argument("--foto", help="simpan lembar foto semua app (butuh Pillow)")
    p.add_argument("--baca", help="cetak ringkasan dari catatan lama, tanpa HP")
    a = p.parse_args()
    if a.baca:
        return report(open(a.baca, encoding="utf-8").read())
    push(script(), "/run/uji_app.sh")
    run("(setsid sh -c \". /run/uji_app.sh\" > /run/uji_app.txt 2>&1 </dev/null &)")
    for _ in range(100):
        time.sleep(3)
        if "SELESAI" in run("tail -n 1 /run/uji_app.txt"):
            break
    log = run("cat /run/uji_app.txt")
    if a.foto:
        photos(a.foto)
    run("rm -rf /run/uji_app.sh /run/uji_app.txt /run/uji_foto")
    if a.log:
        open(a.log, "w", encoding="utf-8").write(log)
    report(log)


main()
