def potret(h):
    hp = h.buka('[data-d=timer]').element_handle()
    h.ketuk(hp, 'tab:alarm')
    h.pg.wait_for_timeout(600)
    # tahan baris pertama. Nama dan sakelar belum dipasang (butuh keyboard), jadi tidak dibandingkan
    r = hp.query_selector('[data-a="al:0"]').bounding_box()
    h.pg.mouse.move(r['x'] + 100, r['y'] + 50)
    h.pg.mouse.down()
    h.pg.wait_for_timeout(900)
    h.pg.mouse.up()
    h.pg.mouse.move(0, 0)
    h.foto(hp)
    return '-', hp.evaluate("e => e.querySelector('[data-d=am]').getBoundingClientRect().bottom - e.getBoundingClientRect().y")
