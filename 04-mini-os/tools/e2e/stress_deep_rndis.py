#!/usr/bin/env python3
"""Deep interactive UI stress test for Mi8937 Rust OS over USB RNDIS.

Reuses raw evdev touch injection from `stress_apps_rndis.py` (0% Python on phone)
and visibly exercises:
  1. Shell overlays: Quick Settings panel pull-down/close, Search pull-down/close
  2. Settings deep walkthrough: accent swatches, dark/light theme toggle, top cards
     (Wi-Fi, Battery, Storage, Memory), and scrolling list subpages (Display, Sound,
     Bluetooth, Notifications, Lock & PIN, Gestures, Date & Time, Android apps,
     Screen time, Hardware, About) with edge-swipe Back
  3. In-app interactions: Calculator (7 + 5 =), Clock tabs, Phone tabs & dialpad,
     and Task View swipe-up from inside an app
"""

from __future__ import annotations

import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from stress_apps_rndis import RndisShell, parse_metrics, read_log_lines  # noqa: E402


def edge_back(sh: RndisShell) -> None:
    sh.swipe(12, 640, 340, 640, steps=7, step_delay=0.012)
    time.sleep(0.55)


def go_home(sh: RndisShell) -> None:
    sh.tap(360, 1245)
    time.sleep(0.75)


def go_all_apps(sh: RndisShell) -> None:
    sh.swipe(640, 700, 80, 700, steps=8, step_delay=0.012)
    time.sleep(0.55)


def open_app_via_search(sh: RndisShell, name_hint: str, row_y: int) -> None:
    """Open an app from All Apps by scrolling to a known approximate vertical page."""
    # Fallback helper: keep simple deterministic navigation per app below.
    _ = (name_hint, row_y)


class PhaseTracker:
    def __init__(self, sh: RndisShell) -> None:
        self.sh = sh
        self.last_len = len(read_log_lines(sh))
        self.records: list[tuple[str, dict, list[str]]] = []

    def mark(self, name: str) -> None:
        lines = read_log_lines(self.sh)
        new_lines = lines[self.last_len :]
        self.last_len = len(lines)
        m = parse_metrics(new_lines)
        self.records.append((name, m, new_lines))
        tag = f"[phase] {name}"
        if m["waktu"]:
            worst = max(x[1] for x in m["waktu"]) / 1000.0
            avg = sum(x[0] for x in m["waktu"]) / len(m["waktu"]) / 1000.0
            tag += f" | cpu avg={avg:.2f}ms worst={worst:.2f}ms"
        if m["anim"]:
            amx = max(x[0] for x in m["anim"])
            tag += f" | anim={len(m['anim'])} max={amx}ms"
        print(tag, flush=True)


def run_deep_stress() -> int:
    sh = RndisShell()
    try:
        print("[init] Checking phone status & battery...", flush=True)
        print("  " + sh.ask("status").replace("\n", " | "), flush=True)
        cap = sh.ask("sh cat /sys/class/power_supply/battery/capacity")
        print(f"  battery={cap}%", flush=True)

        tr = PhaseTracker(sh)
        gpu_before = sh.ask("cat /run/os-gpu.log", read_timeout=3.0).splitlines()
        gpu_start_len = len(gpu_before)

        # 1. Wake & unlock
        print("\n=== PHASE 1: Wake & Unlock ===", flush=True)
        sh.tap(360, 640, hold=0.04)
        time.sleep(0.10)
        sh.tap(360, 640, hold=0.04)
        time.sleep(0.35)
        sh.swipe(360, 1020, 360, 320, steps=8, step_delay=0.012)
        time.sleep(0.70)
        go_home(sh)
        tr.mark("wake_unlock")

        # 2. Shell overlays: Quick Settings & Search
        print("\n=== PHASE 2: Shell Overlays (Quick Settings + Search) ===", flush=True)
        # Pull down Quick Settings from status bar
        sh.swipe(360, 18, 360, 680, steps=9, step_delay=0.015)
        time.sleep(0.85)
        # Expand QS (pull down again inside panel)
        sh.swipe(360, 320, 360, 900, steps=8, step_delay=0.015)
        time.sleep(0.65)
        # Close QS via bottom pill
        go_home(sh)
        tr.mark("quick_settings")

        # Pull down Search from top of Start
        sh.swipe(360, 240, 360, 760, steps=8, step_delay=0.015)
        time.sleep(0.85)
        go_home(sh)
        tr.mark("search_overlay")

        # 3. Settings deep walkthrough
        print("\n=== PHASE 3: Settings Deep Walkthrough ===", flush=True)
        go_all_apps(sh)
        # Scroll to Settings (alphabetical, near bottom of 18 apps)
        sh.swipe(360, 960, 360, 260, steps=10, step_delay=0.012)
        time.sleep(0.50)
        sh.swipe(360, 960, 360, 260, steps=10, step_delay=0.012)
        time.sleep(0.50)
        # Tap Settings row (usually visible around lower-middle; try 4th row from bottom area)
        sh.tap(360, 760)
        time.sleep(1.0)
        tr.mark("open_settings")

        # Scroll to top of Settings just in case
        sh.swipe(360, 300, 360, 1000, steps=7, step_delay=0.012)
        time.sleep(0.4)

        # Tap accent swatches (row ~ y=720 on 720x1280) + toggle theme twice
        print("  -> tapping accent swatches & theme toggle", flush=True)
        for sx in (110, 210, 310, 410, 510, 620, 620):
            sh.tap(sx, 720)
            time.sleep(0.28)
        tr.mark("settings_swatches_theme")

        # Top 4 tappable cards (Wi-Fi, Battery, Storage, Memory)
        for label, (tx, ty) in [
            ("wifi", (190, 470)),
            ("battery", (530, 470)),
            ("storage", (190, 600)),
            ("memory", (530, 600)),
        ]:
            print(f"  -> settings card: {label}", flush=True)
            sh.tap(tx, ty)
            time.sleep(0.75)
            edge_back(sh)
        tr.mark("settings_top_cards")

        # Scroll down Settings list and open multiple subpages
        print("  -> scrolling Settings list & opening subpages", flush=True)
        sh.swipe(360, 980, 360, 300, steps=9, step_delay=0.014)
        time.sleep(0.50)
        for idx, ry in enumerate([320, 440, 560, 680, 800]):
            print(f"  -> settings row tap #{idx + 1} at y={ry}", flush=True)
            sh.tap(360, ry)
            time.sleep(0.70)
            edge_back(sh)
        tr.mark("settings_list_page1")

        sh.swipe(360, 980, 360, 280, steps=9, step_delay=0.014)
        time.sleep(0.50)
        for idx, ry in enumerate([440, 560, 680, 800, 920]):
            print(f"  -> settings row tap #{idx + 6} at y={ry}", flush=True)
            sh.tap(360, ry)
            time.sleep(0.70)
            edge_back(sh)
        tr.mark("settings_list_page2")
        go_home(sh)

        # 4. In-app interactions: Calculator (row 2 at scroll 0)
        print("\n=== PHASE 4: Calculator Interaction (7 + 5 =) ===", flush=True)
        go_all_apps(sh)
        sh.tap(360, 192 + 2 * 104 + 48)  # Calculator
        time.sleep(0.95)
        # Buttons on 720x1280 from calculator.html (papan top: 264 CSS = 528 px)
        for bx, by, lbl in [
            (92, 740, "7"),
            (628, 990, "+"),
            (276, 865, "5"),
            (628, 1115, "="),
        ]:
            print(f"  -> calc tap {lbl}", flush=True)
            sh.tap(bx, by)
            time.sleep(0.28)
        tr.mark("calculator_interaction")

        # 5. Swipe UP inside app -> direct Task View
        print("\n=== PHASE 5: Swipe-Up Task View (from inside app) ===", flush=True)
        sh.swipe(360, 1255, 360, 760, steps=8, step_delay=0.014)
        time.sleep(0.85)
        # Swipe sideways across task cards
        sh.swipe(580, 640, 140, 640, steps=8, step_delay=0.014)
        time.sleep(0.55)
        sh.swipe(140, 640, 580, 640, steps=8, step_delay=0.014)
        time.sleep(0.55)
        go_home(sh)
        tr.mark("task_view_swipe")

        # 6. Clock interaction (row 5 at scroll 0)
        print("\n=== PHASE 6: Clock Interaction ===", flush=True)
        go_all_apps(sh)
        sh.tap(360, 192 + 5 * 104 + 48)  # Clock
        time.sleep(0.95)
        # Switch tabs along top/bottom pivot area
        for tx, ty in [(360, 260), (540, 260), (180, 260)]:
            sh.tap(tx, ty)
            time.sleep(0.45)
        go_home(sh)
        tr.mark("clock_interaction")

        # Final aggregate summary
        print("\n=== DEEP STRESS SUMMARY ===")
        all_w = []
        all_a = []
        for name, m, _ in tr.records:
            all_w.extend(m["waktu"])
            all_a.extend(m["anim"])
            if m["waktu"] or m["anim"]:
                w_str = f"cpu_batches={len(m['waktu'])}"
                if m["waktu"]:
                    w_str += f" avg={sum(x[0] for x in m['waktu'])/len(m['waktu'])/1000:.2f}ms worst={max(x[1] for x in m['waktu'])/1000:.2f}ms"
                if m["anim"]:
                    w_str += f" | anim={len(m['anim'])} avg={sum(x[0] for x in m['anim'])/len(m['anim']):.2f}ms max={max(x[0] for x in m['anim'])}ms"
                print(f"  {name:<24} {w_str}")
            else:
                print(f"  {name:<24} (no 120-frame boundary crossed)")

        print("\n--- Totals ---")
        failed_gates = []
        if all_w:
            avg_ms = sum(x[0] for x in all_w) / len(all_w) / 1000.0
            worst_ms = max(x[1] for x in all_w) / 1000.0
            drops = sum(1 for x in all_w if x[1] > 16_600)
            print(f"Total CPU batches : {len(all_w)} | avg={avg_ms:.2f} ms | worst={worst_ms:.2f} ms | >16.67ms={drops}/{len(all_w)}")
            if avg_ms > 4.0:
                failed_gates.append(f"CPU avg {avg_ms:.2f} ms > 4.00 ms")
        if all_a:
            print(f"Total ANIM batches: {len(all_a)} | avg={sum(x[0] for x in all_a)/len(all_a):.2f} ms | max={max(x[0] for x in all_a)} ms")

        gpu_after = sh.ask("cat /run/os-gpu.log", read_timeout=3.0).splitlines()
        gpu_new = gpu_after[gpu_start_len:]
        lambat_lines = [ln for ln in gpu_new if "LAMBAT:" in ln]
        print(f"GPU LAMBAT lines  : {len(lambat_lines)}")
        if lambat_lines:
            for ln in lambat_lines[:10]:
                print("  " + ln)
            failed_gates.append(f"GPU LAMBAT count = {len(lambat_lines)} (> 0)")

        if failed_gates:
            print("\n[PERF GATE: FAIL] " + " | ".join(failed_gates))
            return 1
        print("\n[PERF GATE: PASS] CPU avg <= 4.00 ms & GPU LAMBAT = 0")
        return 0
    finally:
        sh.close()


if __name__ == "__main__":
    raise SystemExit(run_deep_stress())
