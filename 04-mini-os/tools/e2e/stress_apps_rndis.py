#!/usr/bin/env python3
"""Sequential live UI stress test for Mi8937 Rust OS over USB RNDIS (172.16.42.1:2323).

Writes raw Linux 64-bit `struct input_event` packets directly to /dev/input/event5
(fts_ts-mi8937, 720x1280) via `base64 -d` so zero Python is needed on the phone and
every tap, swipe, scroll, and turnstile animation runs visibly on the physical screen.
"""

from __future__ import annotations

import base64
import re
import socket
import struct
import sys
import time

HOST = "172.16.42.1"
PORT = 2323

EV_SYN, EV_KEY, EV_ABS = 0x00, 0x01, 0x03
SYN_REPORT = 0
BTN_TOUCH = 0x14A
ABS_X, ABS_Y = 0x00, 0x01
ABS_MT_SLOT = 0x2F
ABS_MT_POSITION_X = 0x35
ABS_MT_POSITION_Y = 0x36
ABS_MT_TRACKING_ID = 0x39


def _ev(t: int, c: int, v: int) -> bytes:
    return struct.pack("qqHHi", 0, 0, t, c, v)


def _pack(events: list[tuple[int, int, int]]) -> str:
    return base64.b64encode(b"".join(_ev(t, c, v) for t, c, v in events)).decode()


class RndisShell:
    def __init__(self, host: str = HOST, port: int = PORT, timeout: float = 5.0):
        self.sock = socket.create_connection((host, port), timeout)
        self.sock.settimeout(3.0)
        self._read_until_prompt()

    def close(self) -> None:
        try:
            self.sock.close()
        except OSError:
            pass

    def ask(self, cmd: str, read_timeout: float = 3.0) -> str:
        self.sock.settimeout(read_timeout)
        self.sock.sendall((cmd + "\n").encode())
        return self._read_until_prompt()

    def _read_until_prompt(self) -> str:
        buf = b""
        while True:
            try:
                chunk = self.sock.recv(4096)
                if not chunk:
                    break
                buf += chunk
                if b"dbg>" in buf:
                    break
            except socket.timeout:
                break
        text = buf.decode(errors="replace").replace("\r\n", "\n")
        lines = [ln for ln in text.splitlines() if ln.strip() != "dbg>" and not ln.startswith("[exit=")]
        return "\n".join(lines).strip()

    def emit(self, events: list[tuple[int, int, int]]) -> None:
        b64 = _pack(events)
        self.ask(f"sh echo {b64} | base64 -d > /dev/input/event5", read_timeout=2.0)

    def tap(self, x: int, y: int, hold: float = 0.05) -> None:
        self.emit([
            (EV_ABS, ABS_MT_SLOT, 0),
            (EV_ABS, ABS_MT_TRACKING_ID, 42),
            (EV_ABS, ABS_MT_POSITION_X, x),
            (EV_ABS, ABS_MT_POSITION_Y, y),
            (EV_ABS, ABS_X, x),
            (EV_ABS, ABS_Y, y),
            (EV_KEY, BTN_TOUCH, 1),
            (EV_SYN, SYN_REPORT, 0),
        ])
        time.sleep(hold)
        self.emit([
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_KEY, BTN_TOUCH, 0),
            (EV_SYN, SYN_REPORT, 0),
        ])

    def swipe(self, x0: int, y0: int, x1: int, y1: int, steps: int = 8, step_delay: float = 0.015) -> None:
        self.emit([
            (EV_ABS, ABS_MT_SLOT, 0),
            (EV_ABS, ABS_MT_TRACKING_ID, 43),
            (EV_ABS, ABS_MT_POSITION_X, x0),
            (EV_ABS, ABS_MT_POSITION_Y, y0),
            (EV_ABS, ABS_X, x0),
            (EV_ABS, ABS_Y, y0),
            (EV_KEY, BTN_TOUCH, 1),
            (EV_SYN, SYN_REPORT, 0),
        ])
        for i in range(1, steps + 1):
            time.sleep(step_delay)
            x = int(x0 + (x1 - x0) * i / steps)
            y = int(y0 + (y1 - y0) * i / steps)
            self.emit([
                (EV_ABS, ABS_MT_POSITION_X, x),
                (EV_ABS, ABS_MT_POSITION_Y, y),
                (EV_ABS, ABS_X, x),
                (EV_ABS, ABS_Y, y),
                (EV_SYN, SYN_REPORT, 0),
            ])
        self.emit([
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_KEY, BTN_TOUCH, 0),
            (EV_SYN, SYN_REPORT, 0),
        ])


def read_log_lines(sh: RndisShell) -> list[str]:
    txt = sh.ask("cat /run/os-renderer.log", read_timeout=3.0)
    return [ln.strip() for ln in txt.splitlines() if ln.strip()]


def parse_metrics(lines: list[str]) -> dict:
    waktu = []
    anim = []
    for ln in lines:
        m = re.match(r"WAKTU cpu: susun (\d+) us, terburuk (\d+) us, (\d+) KB/frame", ln)
        if m:
            waktu.append((int(m.group(1)), int(m.group(2)), int(m.group(3))))
            continue
        m = re.match(r"ANIMASI cpu: susun (\d+) ms, (\d+) KB", ln)
        if m:
            anim.append((int(m.group(1)), int(m.group(2))))
    return {"waktu": waktu, "anim": anim}


def run_stress(pages: int = 3, rows_per_page: int = 6) -> int:
    sh = RndisShell()
    try:
        print("[1/5] Checking connection & battery...", flush=True)
        print("  " + sh.ask("status").replace("\n", " | "), flush=True)
        cap = sh.ask("sh cat /sys/class/power_supply/battery/capacity")
        print(f"  battery={cap}%", flush=True)

        before_lines = read_log_lines(sh)
        start_idx = len(before_lines)
        print(f"  baseline log lines={start_idx}", flush=True)

        print("[2/5] Waking & unlocking screen (double-tap + swipe up)...", flush=True)
        sh.tap(360, 640, hold=0.04)
        time.sleep(0.10)
        sh.tap(360, 640, hold=0.04)
        time.sleep(0.35)
        sh.swipe(360, 1020, 360, 320, steps=8, step_delay=0.012)
        time.sleep(0.65)
        sh.tap(360, 1245)
        time.sleep(0.45)

        print("[3/5] Running live Home <-> All Apps swipe stress (5x)...", flush=True)
        for i in range(5):
            sh.swipe(640, 700, 80, 700, steps=8, step_delay=0.012)
            time.sleep(0.55)
            sh.swipe(80, 700, 640, 700, steps=8, step_delay=0.012)
            time.sleep(0.55)
            print(f"  pager cycle {i + 1}/5 done", flush=True)

        print(f"[4/5] Sequentially opening apps across {pages} All Apps pages...", flush=True)
        opened = 0
        for page in range(pages):
            for row in range(rows_per_page):
                # Go to All Apps.
                sh.swipe(640, 700, 80, 700, steps=7, step_delay=0.012)
                time.sleep(0.50)

                # Scroll to target page if needed.
                for _ in range(page):
                    sh.swipe(360, 900, 360, 300, steps=9, step_delay=0.012)
                    time.sleep(0.45)

                y = 192 + row * 104 + 48
                if y > 1060:
                    break
                opened += 1
                print(f"  [{opened}] page={page} row={row} tap=(360,{y}) -> open & watch turnstile", flush=True)
                sh.tap(360, y)
                time.sleep(1.10)

                # Close back to Home via bottom pill tap (triggers TurnKind::Close).
                sh.tap(360, 1245)
                time.sleep(0.85)

        print("[5/5] Collecting /run/os-renderer.log telemetry...", flush=True)
        after_lines = read_log_lines(sh)
        new_lines = after_lines[start_idx:]
        m = parse_metrics(new_lines)

        print("\n=== RAW NEW LOG LINES ===")
        for ln in new_lines:
            print("  " + ln)

        print("\n=== SUMMARY ===")
        print(f"Apps opened sequentially: {opened}")
        if m["waktu"]:
            avg_us = sum(x[0] for x in m["waktu"]) / len(m["waktu"])
            worst_us = max(x[1] for x in m["waktu"])
            avg_kb = sum(x[2] for x in m["waktu"]) / len(m["waktu"])
            drops = sum(1 for x in m["waktu"] if x[1] > 16_600)
            print(f"CPU build batches: {len(m['waktu'])}")
            print(f"  Avg susun    : {avg_us / 1000:.2f} ms")
            print(f"  Worst spike  : {worst_us / 1000:.2f} ms (60fps budget = 16.67 ms)")
            print(f"  Batches >16ms: {drops}/{len(m['waktu'])}")
            print(f"  Avg payload  : {avg_kb:.1f} KB/frame")
        else:
            print("CPU build batches: 0 (did not cross a 120-frame boundary)")

        if m["anim"]:
            anim_ms = [x[0] for x in m["anim"]]
            anim_kb = [x[1] for x in m["anim"]]
            over_6 = sum(1 for x in anim_ms if x >= 6)
            print(f"ANIMASI batches: {len(m['anim'])}")
            print(f"  Avg build : {sum(anim_ms) / len(anim_ms):.2f} ms (min={min(anim_ms)} ms, max={max(anim_ms)} ms)")
            print(f"  >= 6 ms   : {over_6}/{len(m['anim'])}")
            print(f"  Avg size  : {sum(anim_kb) / len(anim_kb):.1f} KB")
        else:
            print("ANIMASI batches: 0")
        return 0
    finally:
        sh.close()


if __name__ == "__main__":
    p = int(sys.argv[1]) if len(sys.argv) > 1 else 3
    r = int(sys.argv[2]) if len(sys.argv) > 2 else 6
    raise SystemExit(run_stress(p, r))
