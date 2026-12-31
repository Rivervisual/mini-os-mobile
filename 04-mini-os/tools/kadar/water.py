def potret(h):
    # tombol Goal belum dipasang (lembarnya belum ada); gelombang permukaan belum ditiru
    hp = h.buka('[data-d=water]')
    gelas = int(hp.locator('.big').first.text_content())
    hp.evaluate("(e, n) => { e.querySelector('[data-a=goal]').style.visibility = 'hidden'; const a = e.querySelector('[data-w]'); a.removeAttribute('data-w'); a.style.clipPath = `inset(${100 - n / 8 * 82}% 0 0 0)` }", gelas)
    h.foto(hp)
    return str(gelas)
