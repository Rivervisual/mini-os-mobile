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
    buka_tanpa(h, 'const CALLS=[[', 'const CALLS=[],_CALLS=[[')
    # OS belum punya riwayat panggilan: yang tampil keadaan kosongnya
    hp = h.buka('[data-a="d:1"]').element_handle()
    h.ketuk(hp, 'pt:log')
    hp.evaluate("""e => e.querySelectorAll('[data-a^="pt:"]').forEach(b => b.style.flex = '1')""")
    h.foto(hp)
    return '-'
