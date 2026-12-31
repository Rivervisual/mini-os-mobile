def potret(h):
    hp = h.buka('.sheet[aria-label="Share photo"]')
    h.foto(hp)
    r = hp.evaluate("e => { const a = e.getBoundingClientRect(), s = e.querySelector('.sheet').getBoundingClientRect(); return s.top - a.top }")
    return '-', 612, r + 12
