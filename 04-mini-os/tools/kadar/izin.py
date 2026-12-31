def potret(h):
    hp = h.buka('.sheet[aria-label="Let Recorder use the microphone?"]')
    h.foto(hp)
    # hanya lembarnya: di belakangnya gambar app contoh
    r = hp.evaluate("e => { const a = e.getBoundingClientRect(), s = e.querySelector('.sheet').getBoundingClientRect(); return s.top - a.top }")
    return '-', 612, r
