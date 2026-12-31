def potret(h):
    # pegang elemennya: sesudah pindah tab, penanda timer hilang
    hp = h.buka('[data-d=timer]').element_handle()
    h.ketuk(hp, 'tab:stop')
    for aksi, jeda in (('swp', 700), ('lap', 500), ('lap', 300), ('swp', 700)):
        h.ketuk(hp, aksi)
        h.pg.wait_for_timeout(jeda)
    h.pg.mouse.move(0, 0)
    h.foto(hp)
    w = hp.query_selector('.big').text_content()
    ms = int(w[:2]) * 60000 + int(w[3:5]) * 1000 + int(w[6:8]) * 10
    baris = [e.inner_text() for e in hp.query_selector_all('.row span')]
    return f"{ms};{','.join(str(int(float(t.split()[-2]) * 1000)) for t in reversed(baris))}"
