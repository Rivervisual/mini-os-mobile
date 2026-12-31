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
    # tanpa favorit
    buka_tanpa(h, 'const PEOPLE=[[', "const PEOPLE=[['Ibu','555 0101',9],['Ayu Lestari','555 0142',7],['Budi Santoso','555 0177',5],['Citra','555 0119',4],['Dimas','555 0163',3],['Eka Putri','555 0128',3],['Fajar','555 0190',2],['Gita','555 0155',2]],_P=[[")
    hp = h.buka('[data-a="d:1"]').element_handle()
    # OS belum punya favorit, bobot warna, cari, dan tampilan petak
    h.ketuk(hp, 'pt:who')
    hp.evaluate("""e => { e.querySelectorAll('[data-a^="card:"] i').forEach(i => { i.style.background = 'color-mix(in srgb,var(--acc) 34%,var(--base))'; i.style.color = 'var(--fg)' })
        e.querySelector('[data-a=cview]').remove()
        e.querySelector('[data-a=kb]').remove()
        const b = e.querySelector('[data-a=newc]'); b.className = 'k f1'; b.append(' New contact')
        e.querySelectorAll('[data-a^="pt:"]').forEach(b => b.style.flex = '1') }""")
    h.foto(hp)
    return '-'
