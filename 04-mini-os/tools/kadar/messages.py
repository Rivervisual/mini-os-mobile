import pathlib


def buka_tanpa(h, lama, baru):
    """Muat ulang mockup dengan data contoh diganti (const-nya tidak terjangkau dari luar)."""
    akar = pathlib.Path(__file__).resolve().parents[2]
    s = h.mockup.read_text(encoding='utf-8')
    assert lama in s, lama
    salinan = akar / f'tools/out/kadar/{h.nama}.html'
    salinan.write_text(s.replace(lama, baru, 1), encoding='utf-8')
    h.pg.goto(salinan.as_uri())
    h.pg.evaluate('document.fonts.ready')


def potret(h):
    # OS belum punya modem / pesan: hanya tampilkan keadaan kosong
    hp = h.buka('[data-a="d:2"]')
    h.foto(hp)
    return '-'
