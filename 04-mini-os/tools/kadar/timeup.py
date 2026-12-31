def potret(h):
    hp = h.buka('[data-a="rg:more"]')
    # denyut belum ditiru; lewat stylesheet karena layar digambar ulang tiap detik
    h.pg.add_style_tag(content='[data-d=rp] div[style*="top:360px"], [data-d=rp] div[style*="top: 360px"] { visibility: hidden }')
    # detik bisa berganti di tengah pemotretan: ulangi sampai angkanya sama sebelum dan sesudah
    while True:
        o = hp.locator('.big').first.text_content()
        h.foto(hp)
        if hp.locator('.big').first.text_content() == o:
            break
    menit = int(hp.locator('.hd small').first.text_content().split()[0])
    return f"{int(o[1:3]) * 60 + int(o[4:6])}:{menit}"
