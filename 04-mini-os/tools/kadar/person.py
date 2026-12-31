def potret(h):
    hp = h.buka('[data-a="d:1"]').element_handle()
    h.ketuk(hp, 'pt:who')
    h.pg.wait_for_timeout(300)
    h.ketuk(hp, 'card:1')
    h.pg.wait_for_timeout(600)
    # favorit belum ada; di bawah blok nama (tombol Call/Message/Edit/Share) tidak dibandingkan
    hp.evaluate("""e => { const f = e.querySelector('[data-a="pr:fav"]'); if (f) f.remove() }""")
    h.foto(hp)
    return '-', 250
