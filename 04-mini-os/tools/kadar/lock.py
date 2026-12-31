def potret(h):
    hp = h.buka('[data-a=plug]')
    hp.evaluate("e => e.querySelectorAll('svg').forEach(s => { const d = s.parentElement; if (d.style.top === '502px') d.style.visibility = 'hidden' })")
    h.foto(hp)
    # acara, panggilan tak terjawab: OS tidak punya modem, baris itu disembunyikan
    return '64|Thursday, December 24|Dinner with Ibu at 19:00|17|24|64% battery|Lasts until about 02:00'
