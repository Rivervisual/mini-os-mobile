#!/usr/bin/env python3
"""Terapkan perubahan device tree proyek ini ke dtb.bin: ubah-dtb.py <masuk> <keluar>

dtb.bin berisi beberapa DTB yang disambung. Source-nya tidak bisa dikompilasi dari
SUMBER.txt (qcom/pmi8950.dtsi tidak ada di sana), jadi perubahan dicatat di sini.
Butuh fdtget/fdtput (paket dtc).
"""
import os, struct, subprocess, sys, tempfile

# (nama, model, node, properti, nilai lama, nilai baru)
UBAH = [
    # Wingtech menurunkan bus sentuh ke 100 kHz; satu pembacaan FT5336 jadi 8,8 ms
    # padahal panel melapor tiap 13 ms. 400 kHz adalah bawaan SoC: 1,7 ms.
    ("land", "Qualcomm Technologies, Inc. MSM8937-PMI8950 QRD SKU1", "/soc/i2c@78b7000", "qcom,clk-freq-out", 100000, 400000),
    # Mode charger panel (register 0x8B) menyala tiap USB terpasang. Di HP uji itu membuat
    # 16-20% laporan sentuh terlambat (>21 ms); tanpa mode itu 2%. None = hapus properti.
    ("land", "Qualcomm Technologies, Inc. MSM8937-PMI8950 QRD SKU1", "/soc/i2c@78b7000/ftech", "focaltech,charger-detect", "", None),
]


def main(masuk, keluar):
    data, hasil, pos = open(masuk, "rb").read(), b"", 0
    kena = [0] * len(UBAH)
    with tempfile.TemporaryDirectory() as tmp:
        f = os.path.join(tmp, "x.dtb")
        while pos < len(data):
            magic, n = struct.unpack(">II", data[pos:pos + 8])
            assert magic == 0xD00DFEED, f"bukan DTB di byte {pos}"
            open(f, "wb").write(data[pos:pos + n])
            baca = lambda *a: subprocess.run(["fdtget", *a], capture_output=True, text=True).stdout.strip()
            model = baca(f, "/", "model")
            for i, (_, cocok, node, prop, lama, baru) in enumerate(UBAH):
                if model != cocok:
                    continue
                if baru is None:
                    if prop in baca("-p", f, node).split():
                        subprocess.check_call(["fdtput", "-d", f, node, prop])
                    assert prop not in baca("-p", f, node).split(), f"{node} {prop} masih ada"
                else:
                    assert baca("-tu", f, node, prop) in (str(lama), str(baru)), f"{node} {prop} tidak dikenal"
                    subprocess.check_call(["fdtput", "-tu", f, node, prop, str(baru)])
                kena[i] += 1
            hasil += open(f, "rb").read()
            pos += n
    for u, k in zip(UBAH, kena):
        assert k == 1, f"{u[0]}: cocok dengan {k} DTB, seharusnya 1"
    open(keluar, "wb").write(hasil)


main(*sys.argv[1:])
