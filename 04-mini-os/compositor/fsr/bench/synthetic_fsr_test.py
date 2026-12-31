#!/usr/bin/env python3
"""
Synthetic test & benchmark harness untuk modul FSR 1.0 (04-mini-os/compositor/fsr).
- Membuat scene sintetis ala game (diagonal edges, fence/foliage, sky gradient, crosshair/HUD).
- Menguji preset FSR: Ultra Quality, Quality, Balanced, Performance.
- Membandingkan Nearest vs Bilinear vs FSR (EASU) vs FSR (EASU + RCAS).
- Mengukur PSNR, SSIM, Edge Sharpness Ratio, HUD Halo Overshoot, serta cek NaN/range.
- Menyimpan gambar perbandingan visual + zoom 4x di bench/out/.
"""
from __future__ import annotations

import math
import os
import time
from pathlib import Path

import cv2
import numpy as np
from PIL import Image, ImageDraw

OUT_DIR = Path(__file__).parent / "out"


def round_even(v: float) -> int:
    n = int(round(v))
    if n < 2:
        n = 2
    if n & 1:
        n += 1
    return n


def compute_render_size(out_w: int, out_h: int, ratio: float) -> tuple[int, int]:
    w = min(out_w, round_even(out_w / ratio))
    h = min(out_h, round_even(out_h / ratio))
    return w, h


def generate_game_scene(w: int, h: int) -> tuple[np.ndarray, tuple[int, int, int, int]]:
    """Buat scene sintetis deterministik yang mewakili elemen visual game FPS/battle royale."""
    img = np.zeros((h, w, 3), dtype=np.uint8)
    horizon = int(h * 0.48)

    # 1. Gradasi langit halus (uji banding/ringing)
    y_sky = np.linspace(0.0, 1.0, horizon, dtype=np.float32)[:, None]
    r = 35 + 145 * (y_sky ** 1.2)
    g = 85 + 125 * (y_sky ** 1.1)
    b = 165 + 70 * (y_sky ** 0.9)
    img[:horizon, :, 0] = np.clip(r, 0, 255).astype(np.uint8)
    img[:horizon, :, 1] = np.clip(g, 0, 255).astype(np.uint8)
    img[:horizon, :, 2] = np.clip(b, 0, 255).astype(np.uint8)

    # 2. Tanah & rumput bertekstur (uji detail frekuensi tinggi)
    y_gnd = np.linspace(0.0, 1.0, h - horizon, dtype=np.float32)[:, None]
    rng = np.random.default_rng(42)
    noise = rng.normal(0.0, 12.0, (h - horizon, w)).astype(np.float32)
    noise = cv2.GaussianBlur(noise, (3, 3), 0.7)
    base_r = 78 + 38 * y_gnd + noise * 0.7
    base_g = 104 + 28 * y_gnd + noise * 1.0
    base_b = 58 + 18 * y_gnd + noise * 0.5
    img[horizon:, :, 0] = np.clip(base_r, 0, 255).astype(np.uint8)
    img[horizon:, :, 1] = np.clip(base_g, 0, 255).astype(np.uint8)
    img[horizon:, :, 2] = np.clip(base_b, 0, 255).astype(np.uint8)

    pil = Image.fromarray(img, mode="RGB")
    draw = ImageDraw.Draw(pil)

    # 3. Bukit & bangunan miring / garis diagonal kontras tinggi (uji jagged/aliasing)
    draw.polygon(
        [(0, horizon), (int(w * 0.22), int(h * 0.34)), (int(w * 0.48), horizon)],
        fill=(62, 74, 82),
    )
    draw.polygon(
        [(int(w * 0.36), horizon), (int(w * 0.65), int(h * 0.28)), (int(w * 0.92), horizon)],
        fill=(50, 62, 72),
    )
    # Gedung miring perspektif + atap diagonal
    draw.polygon(
        [
            (int(w * 0.14), int(h * 0.72)),
            (int(w * 0.14), int(h * 0.38)),
            (int(w * 0.30), int(h * 0.30)),
            (int(w * 0.33), int(h * 0.72)),
        ],
        fill=(188, 178, 160),
        outline=(28, 28, 30),
    )
    # Jendela kontras
    for row in range(4):
        for col in range(3):
            wx0 = int(w * (0.165 + col * 0.045))
            wy0 = int(h * (0.41 + row * 0.068))
            draw.rectangle(
                [wx0, wy0, wx0 + int(w * 0.028), wy0 + int(h * 0.042)],
                fill=(24, 34, 48),
                outline=(225, 220, 208),
            )
    # Jalan raya perspektif (garis diagonal tajam)
    draw.polygon(
        [
            (int(w * 0.46), horizon),
            (int(w * 0.54), horizon),
            (int(w * 0.80), h),
            (int(w * 0.20), h),
        ],
        fill=(66, 68, 72),
    )
    for s in range(7):
        t0 = s / 7.0 + 0.02
        t1 = t0 + 0.07
        y0 = int(horizon + (h - horizon) * (t0 ** 1.35))
        y1 = int(horizon + (h - horizon) * (t1 ** 1.35))
        lw = max(1, int((w / 1280.0) * (2 + 7 * t0)))
        draw.line([(w // 2, y0), (w // 2, y1)], fill=(238, 210, 78), width=lw)

    # 4. Pagar kisi halus (uji moire / aliasing frekuensi tinggi)
    fx0, fx1 = int(w * 0.66), int(w * 0.94)
    fy0, fy1 = int(h * 0.46), int(h * 0.72)
    step = max(6, int(round(w / 120)))
    for x in range(fx0, fx1, step):
        draw.line([(x, fy0), (x, fy1)], fill=(215, 220, 224), width=1)
    for y in range(fy0, fy1, step):
        draw.line([(fx0, y), (fx1, y)], fill=(195, 202, 210), width=1)
    # Garis diagonal menyilang di pagar
    for k in range(-fy1, fx1 - fx0, step * 2):
        draw.line([(fx0 + k, fy0), (fx0 + k + (fy1 - fy0), fy1)], fill=(38, 44, 52), width=1)
    # Klip ulang batas area pagar biar rapi
    arr = np.asarray(pil, dtype=np.uint8).copy()
    mask_pad = np.asarray(Image.fromarray(img, mode="RGB"), dtype=np.uint8)
    # Gambar ulang area luar kanan saja tidak perlu; langsung gambar HUD di atas.
    pil = Image.fromarray(arr, mode="RGB")
    draw = ImageDraw.Draw(pil)

    # 5. HUD / Crosshair tipis & minimap (uji RCAS halo/ringing)
    cx, cy = w // 2, h // 2
    gap = max(4, int(w * 0.005))
    arm = max(10, int(w * 0.014))
    th = max(1, int(round(w / 1000)))
    for seg in [
        ((cx - arm - gap, cy), (cx - gap, cy)),
        ((cx + gap, cy), (cx + arm + gap, cy)),
        ((cx, cy - arm - gap), (cx, cy - gap)),
        ((cx, cy + gap), (cx, cy + arm + gap)),
    ]:
        draw.line(seg, fill=(245, 255, 245), width=th)
    draw.rectangle([cx - 1, cy - 1, cx + 1, cy + 1], fill=(255, 65, 65))

    # Teks HUD & minimap kecil
    mm_size = int(h * 0.19)
    mm_x0, mm_y0 = w - mm_size - int(w * 0.025), int(h * 0.04)
    draw.rectangle([mm_x0, mm_y0, mm_x0 + mm_size, mm_y0 + mm_size],
                   fill=(24, 34, 28), outline=(230, 235, 230), width=max(1, th))
    draw.line([(mm_x0, mm_y0 + mm_size // 2), (mm_x0 + mm_size, mm_y0 + mm_size // 2)],
              fill=(95, 160, 105), width=1)
    draw.line([(mm_x0 + mm_size // 2, mm_y0), (mm_x0 + mm_size // 2, mm_y0 + mm_size)],
              fill=(95, 160, 105), width=1)
    draw.ellipse([mm_x0 + mm_size // 2 - 4, mm_y0 + mm_size // 2 - 4,
                  mm_x0 + mm_size // 2 + 4, mm_y0 + mm_size // 2 + 4], fill=(255, 220, 60))

    draw.rectangle([int(w * 0.025), int(h * 0.04), int(w * 0.18), int(h * 0.095)],
                   fill=(18, 22, 26), outline=(220, 225, 230), width=1)
    draw.text((int(w * 0.036), int(h * 0.056)), "FPS 60  ALIVE 32", fill=(240, 248, 240))
    # HP Bar
    draw.rectangle([int(w * 0.35), int(h * 0.92), int(w * 0.65), int(h * 0.945)],
                   fill=(28, 30, 34), outline=(235, 235, 235), width=1)
    draw.rectangle([int(w * 0.353), int(h * 0.924), int(w * 0.59), int(h * 0.941)],
                   fill=(230, 235, 228))

    hud_box = (cx - arm * 2, cy - arm * 2, cx + arm * 2, cy + arm * 2)
    return np.asarray(pil, dtype=np.float32) / 255.0, hud_box


def fast_luma(c: np.ndarray) -> np.ndarray:
    return 0.5 * c[..., 0] + c[..., 1] + 0.5 * c[..., 2]


def _fetch(src: np.ndarray, y: np.ndarray, x: np.ndarray) -> np.ndarray:
    h, w, _ = src.shape
    yc = np.clip(y, 0, h - 1)
    xc = np.clip(x, 0, w - 1)
    return src[yc, xc]


def fsr_easu(src: np.ndarray, out_w: int, out_h: int) -> np.ndarray:
    """Port numerik vektorisasi persis dari shaders/easu.frag."""
    in_h, in_w, _ = src.shape
    sx = in_w / float(out_w)
    sy = in_h / float(out_h)

    # gl_FragCoord.xy sudah berada di pixel-center (x + 0.5), jadi offset cukup -0.5.
    gx = np.arange(out_w, dtype=np.float32) + 0.5
    gy = np.arange(out_h, dtype=np.float32) + 0.5
    px = gx[None, :] * sx - 0.5
    py = gy[:, None] * sy - 0.5

    fpx = np.floor(px)
    fpy = np.floor(py)
    ix = fpx.astype(np.int32)
    iy = fpy.astype(np.int32)
    ppx = px - fpx
    ppy = py - fpy

    # Broadcast grid (out_h, out_w)
    ppx = np.broadcast_to(ppx, (out_h, out_w))
    ppy = np.broadcast_to(ppy, (out_h, out_w))
    ix = np.broadcast_to(ix, (out_h, out_w))
    iy = np.broadcast_to(iy, (out_h, out_w))

    b = _fetch(src, iy - 1, ix + 0)
    c = _fetch(src, iy - 1, ix + 1)
    e = _fetch(src, iy + 0, ix - 1)
    f = _fetch(src, iy + 0, ix + 0)
    g = _fetch(src, iy + 0, ix + 1)
    h = _fetch(src, iy + 0, ix + 2)
    i = _fetch(src, iy + 1, ix - 1)
    j = _fetch(src, iy + 1, ix + 0)
    k = _fetch(src, iy + 1, ix + 1)
    l = _fetch(src, iy + 1, ix + 2)
    n = _fetch(src, iy + 2, ix + 0)
    o = _fetch(src, iy + 2, ix + 1)

    bL, cL = fast_luma(b), fast_luma(c)
    eL, fL, gL, hL = fast_luma(e), fast_luma(f), fast_luma(g), fast_luma(h)
    iL, jL, kL, lL = fast_luma(i), fast_luma(j), fast_luma(k), fast_luma(l)
    nL, oL = fast_luma(n), fast_luma(o)

    dir_x = np.zeros((out_h, out_w), dtype=np.float32)
    dir_y = np.zeros((out_h, out_w), dtype=np.float32)
    leng = np.zeros((out_h, out_w), dtype=np.float32)

    quads = [
        ((1.0 - ppx) * (1.0 - ppy), bL, eL, fL, gL, jL),
        (ppx * (1.0 - ppy),         cL, fL, gL, hL, kL),
        ((1.0 - ppx) * ppy,         fL, iL, jL, kL, nL),
        (ppx * ppy,                 gL, jL, kL, lL, oL),
    ]
    for wq, lA, lB, lC, lD, lE in quads:
        lenX = np.maximum(np.abs(lD - lC), np.abs(lC - lB))
        invX = np.where(lenX > 1e-6, 1.0 / np.maximum(lenX, 1e-6), 0.0)
        dX = lD - lB
        dir_x += dX * wq
        lx = np.clip(np.abs(dX) * invX, 0.0, 1.0)
        leng += (lx * lx) * wq

        lenY = np.maximum(np.abs(lE - lC), np.abs(lC - lA))
        invY = np.where(lenY > 1e-6, 1.0 / np.maximum(lenY, 1e-6), 0.0)
        dY = lE - lA
        dir_y += dY * wq
        ly = np.clip(np.abs(dY) * invY, 0.0, 1.0)
        leng += (ly * ly) * wq

    dirR = dir_x * dir_x + dir_y * dir_y
    zro = dirR < (1.0 / 32768.0)
    invR = np.where(zro, 1.0, 1.0 / np.sqrt(np.maximum(dirR, 1e-12)))
    dir_x = np.where(zro, 1.0, dir_x * invR)
    dir_y = np.where(zro, 0.0, dir_y * invR)

    leng = leng * 0.5
    leng = leng * leng

    stretch = (dir_x * dir_x + dir_y * dir_y) / np.maximum(np.abs(dir_x), np.abs(dir_y))
    len2_x = 1.0 + (stretch - 1.0) * leng
    len2_y = 1.0 - 0.5 * leng
    lob = 0.5 + ((0.25 - 0.04) - 0.5) * leng
    clp = 1.0 / lob

    min4 = np.minimum(np.minimum(f, g), np.minimum(j, k))
    max4 = np.maximum(np.maximum(f, g), np.maximum(j, k))

    taps = [
        (0.0, -1.0, b), (1.0, -1.0, c), (-1.0, 1.0, i), (0.0, 1.0, j),
        (0.0,  0.0, f), (-1.0, 0.0, e), (1.0,  1.0, k), (2.0, 1.0, l),
        (2.0,  0.0, h), (1.0,  0.0, g), (1.0,  2.0, o), (0.0, 2.0, n),
    ]
    aC = np.zeros((out_h, out_w, 3), dtype=np.float32)
    aW = np.zeros((out_h, out_w), dtype=np.float32)
    for tx, ty, col in taps:
        off_x = tx - ppx
        off_y = ty - ppy
        vx = (off_x * dir_x + off_y * dir_y) * len2_x
        vy = (off_x * (-dir_y) + off_y * dir_x) * len2_y
        d2 = np.minimum(vx * vx + vy * vy, clp)
        wB = 0.4 * d2 - 1.0
        wA = lob * d2 - 1.0
        wB = (25.0 / 16.0) * (wB * wB) - (25.0 / 16.0 - 1.0)
        wt = wB * (wA * wA)
        aC += col * wt[..., None]
        aW += wt

    out = aC / np.maximum(aW[..., None], 1e-6)
    return np.clip(out, min4, max4)


def fsr_rcas(src: np.ndarray, sharpness: float = 0.2) -> np.ndarray:
    """Port numerik vektorisasi persis dari shaders/rcas.frag."""
    h, w, _ = src.shape
    ys = np.arange(h, dtype=np.int32)[:, None]
    xs = np.arange(w, dtype=np.int32)[None, :]

    b = _fetch(src, ys - 1, xs)
    d = _fetch(src, ys, xs - 1)
    e = src
    f = _fetch(src, ys, xs + 1)
    hh = _fetch(src, ys + 1, xs)

    bL, dL, eL, fL, hL = fast_luma(b), fast_luma(d), fast_luma(e), fast_luma(f), fast_luma(hh)
    nz = 0.25 * (bL + dL + fL + hL) - eL
    maxL = np.maximum(np.maximum(np.maximum(bL, dL), np.maximum(eL, fL)), hL)
    minL = np.minimum(np.minimum(np.minimum(bL, dL), np.minimum(eL, fL)), hL)
    rangeL = np.maximum(maxL - minL, 1e-6)
    nz = np.clip(np.abs(nz) / rangeL, 0.0, 1.0)
    nz = -0.5 * nz + 1.0

    mn4 = np.minimum(np.minimum(b, d), np.minimum(f, hh))
    mx4 = np.maximum(np.maximum(b, d), np.maximum(f, hh))

    hit_min = np.minimum(mn4, e) / np.maximum(4.0 * mx4, 1e-6)
    hit_max = (1.0 - np.maximum(mx4, e)) / np.minimum(4.0 * mn4 - 4.0, -1e-6)
    lobe_rgb = np.maximum(-hit_min, hit_max)
    max_lobe = np.max(lobe_rgb, axis=-1)

    sharp = math.pow(2.0, -np.clip(sharpness, 0.0, 1.0) * 2.0)
    limit = 0.25 - (1.0 / 16.0)
    lobe = np.maximum(-limit, np.minimum(max_lobe, 0.0)) * sharp * nz
    rcpL = 1.0 / (4.0 * lobe + 1.0)
    out = (lobe[..., None] * (b + d + f + hh) + e) * rcpL[..., None]
    return np.clip(out, 0.0, 1.0)


def psnr(ref: np.ndarray, test: np.ndarray) -> float:
    mse = float(np.mean((ref - test) ** 2))
    if mse <= 1e-12:
        return 99.9
    return 10.0 * math.log10(1.0 / mse)


def ssim(ref: np.ndarray, test: np.ndarray) -> float:
    # Hitung SSIM di channel luma (window Gaussian 11x11 standar).
    r = 0.299 * ref[..., 0] + 0.587 * ref[..., 1] + 0.114 * ref[..., 2]
    t = 0.299 * test[..., 0] + 0.587 * test[..., 1] + 0.114 * test[..., 2]
    c1, c2 = 0.01 ** 2, 0.03 ** 2
    mu_r = cv2.GaussianBlur(r, (11, 11), 1.5)
    mu_t = cv2.GaussianBlur(t, (11, 11), 1.5)
    sig_r = cv2.GaussianBlur(r * r, (11, 11), 1.5) - mu_r * mu_r
    sig_t = cv2.GaussianBlur(t * t, (11, 11), 1.5) - mu_t * mu_t
    sig_rt = cv2.GaussianBlur(r * t, (11, 11), 1.5) - mu_r * mu_t
    num = (2.0 * mu_r * mu_t + c1) * (2.0 * sig_rt + c2)
    den = (mu_r * mu_r + mu_t * mu_t + c1) * (sig_r + sig_t + c2)
    return float(np.mean(num / np.maximum(den, 1e-12)))


def edge_sharpness_ratio(ref: np.ndarray, test: np.ndarray) -> float:
    """Rasio kekuatan gradient Sobel terhadap ground truth (1.00 = setajam native)."""
    rl = 0.299 * ref[..., 0] + 0.587 * ref[..., 1] + 0.114 * ref[..., 2]
    tl = 0.299 * test[..., 0] + 0.587 * test[..., 1] + 0.114 * test[..., 2]
    rg = np.hypot(cv2.Sobel(rl, cv2.CV_32F, 1, 0, ksize=3), cv2.Sobel(rl, cv2.CV_32F, 0, 1, ksize=3))
    tg = np.hypot(cv2.Sobel(tl, cv2.CV_32F, 1, 0, ksize=3), cv2.Sobel(tl, cv2.CV_32F, 0, 1, ksize=3))
    return float(np.mean(tg) / max(float(np.mean(rg)), 1e-6))


def hud_overshoot(ref: np.ndarray, test: np.ndarray, box: tuple[int, int, int, int]) -> float:
    """Overshoot maksimum di sekitar crosshair (uji halo RCAS)."""
    x0, y0, x1, y1 = box
    diff = np.abs(test[y0:y1, x0:x1] - ref[y0:y1, x0:x1])
    return float(np.percentile(diff, 99.5))


def to_u8(arr: np.ndarray) -> np.ndarray:
    return np.clip(arr * 255.0 + 0.5, 0, 255).astype(np.uint8)


def save_comparison(name: str, gt: np.ndarray, nearest: np.ndarray, bilinear: np.ndarray,
                    easu: np.ndarray, fsr: np.ndarray, out_path: Path) -> None:
    """Simpan sheet perbandingan 4x zoom (Native | Nearest | Bilinear | EASU | FSR EASU+RCAS)."""
    h, w, _ = gt.shape
    # Ambil 3 crop representative: tepi diagonal gedung, pagar kisi, dan crosshair HUD.
    crops = [
        ("Diagonal Edge", int(w * 0.12), int(h * 0.28), 96, 64),
        ("Fence / Grid",  int(w * 0.68), int(h * 0.48), 96, 64),
        ("Crosshair HUD", w // 2 - 48,   h // 2 - 32,   96, 64),
    ]
    zoom = 4
    cols = [("Native", gt), ("Nearest", nearest), ("Bilinear", bilinear),
            ("FSR EASU", easu), ("FSR EASU+RCAS", fsr)]
    cw, ch = 96 * zoom, 64 * zoom
    pad = 8
    header = 34
    sheet_w = len(cols) * cw + (len(cols) + 1) * pad
    sheet_h = header + len(crops) * (ch + 24) + pad
    sheet = Image.new("RGB", (sheet_w, sheet_h), (22, 24, 28))
    draw = ImageDraw.Draw(sheet)

    draw.text((pad, 10), f"{name} — 4x Nearest-Pixel Crop Comparison", fill=(235, 240, 245))
    for ri, (label, cx, cy, rw, rh) in enumerate(crops):
        y = header + ri * (ch + 24)
        for ci, (cname, img) in enumerate(cols):
            x = pad + ci * (cw + pad)
            patch = to_u8(img[cy:cy + rh, cx:cx + rw])
            patch_z = cv2.resize(patch, (cw, ch), interpolation=cv2.INTER_NEAREST)
            sheet.paste(Image.fromarray(patch_z), (x, y + 18))
            title = f"{cname} ({label})" if ci == 0 else cname
            draw.text((x + 2, y + 2), title, fill=(210, 220, 230))
    sheet.save(out_path)


def run_suite(out_w: int, out_h: int) -> None:
    gt, hud_box = generate_game_scene(out_w, out_h)
    Image.fromarray(to_u8(gt)).save(OUT_DIR / f"gt_{out_w}x{out_h}.png")

    presets = [
        ("Ultra Quality", 1.3),
        ("Quality",       1.5),
        ("Balanced",      1.7),
        ("Performance",   2.0),
    ]
    print(f"\n=== Target Output: {out_w}x{out_h} (sharpness=0.2) ===")
    print(f"{'Preset':<14} {'Input':<10} {'Method':<15} {'PSNR(dB)':>8} {'SSIM':>7} {'Sharp':>7} {'Halo99.5':>9} {'CPU ms':>8}")
    print("-" * 86)

    for pname, ratio in presets:
        in_w, in_h = compute_render_size(out_w, out_h, ratio)
        low = cv2.resize(gt, (in_w, in_h), interpolation=cv2.INTER_AREA)

        t0 = time.perf_counter()
        up_near = cv2.resize(low, (out_w, out_h), interpolation=cv2.INTER_NEAREST)
        t_near = (time.perf_counter() - t0) * 1000.0

        t0 = time.perf_counter()
        up_bil = cv2.resize(low, (out_w, out_h), interpolation=cv2.INTER_LINEAR)
        t_bil = (time.perf_counter() - t0) * 1000.0

        t0 = time.perf_counter()
        up_easu = fsr_easu(low, out_w, out_h)
        t_easu = (time.perf_counter() - t0) * 1000.0

        t0 = time.perf_counter()
        up_fsr = fsr_rcas(up_easu, sharpness=0.2)
        t_rcas = (time.perf_counter() - t0) * 1000.0

        for arr_name, arr in [("easu", up_easu), ("fsr", up_fsr)]:
            assert np.isfinite(arr).all(), f"NaN/Inf terdeteksi di {arr_name}!"
            assert arr.min() >= 0.0 and arr.max() <= 1.0, f"Out of range di {arr_name}!"

        rows = [
            ("Nearest",       up_near, t_near),
            ("Bilinear",      up_bil,  t_bil),
            ("FSR EASU",      up_easu, t_easu),
            ("FSR EASU+RCAS", up_fsr,  t_easu + t_rcas),
        ]
        for mname, img, ms in rows:
            print(
                f"{pname:<14} {in_w}x{in_h:<5} {mname:<15} "
                f"{psnr(gt, img):8.2f} {ssim(gt, img):7.4f} "
                f"{edge_sharpness_ratio(gt, img):7.3f} {hud_overshoot(gt, img, hud_box):9.3f} {ms:8.1f}"
            )
        if pname in ("Quality", "Performance"):
            slug = pname.lower().replace(" ", "_")
            save_comparison(
                f"{out_w}x{out_h} {pname} ({in_w}x{in_h}->{out_w}x{out_h})",
                gt, up_near, up_bil, up_easu, up_fsr,
                OUT_DIR / f"compare_{out_w}x{out_h}_{slug}.png",
            )


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    run_suite(1280, 720)   # Kelas layar Redmi 3S / HD
    run_suite(1920, 1080)  # Kelas layar Redmi Note 8 Pro / FHD
    print(f"\nSemua gambar perbandingan tersimpan di: {OUT_DIR}")


if __name__ == "__main__":
    main()
