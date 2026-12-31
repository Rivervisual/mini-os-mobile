def potret(h):
    hp = h.buka('[data-a="evnew"]')
    # pemberitahuan melayang di atas mockup ini bukan bagian layar
    h.pg.add_style_tag(content='.ban{display:none!important}')
    # OS belum punya kolom judul acara: judul di mockup diganti teks yang ditampilkan OS
    hp.evaluate("""e => e.querySelectorAll('[data-a^="hold:ev."]').forEach((b, i) => b.lastChild.textContent = 'Until ' + ['10:30', '15:00', '21:00'][i])""")
    h.foto(hp)
    return '-'
