# foto mockup berupa lukisan SVG, jadi yang dibandingkan hari tanpa foto (keadaan buatan mockup sendiri)
def potret(h):
    hp = h.buka('[data-d=pd]')
    b = hp.locator('[data-d=pd]').bounding_box()
    # tanggal 4: kosong di mockup
    h.pg.mouse.move(b['x'] + 200, b['y'] + 60)
    h.pg.mouse.down()
    h.pg.mouse.move(b['x'] + 3 * 14 + 5, b['y'] + 60, steps=8)
    h.pg.mouse.up()
    h.pg.mouse.move(0, 0)
    h.foto(hp)
    n = hp.evaluate("e => [...e.querySelectorAll('[data-d=pd] i')].map(i => Math.round((parseFloat(i.style.height) - 4) / 9.5))")
    return '4;' + ','.join(map(str, n))
