def potret(h):
    hp = h.buka('[data-d=timer]')
    h.foto(hp)
    teks = hp.locator('.big').first.text_content()
    ket = hp.locator('[data-d=timer] .q').first.text_content()
    return f"{int(teks[:2]) * 60 + int(teks[3:])}:{int(ket.split('set for ')[1].split()[0]) * 60}"
