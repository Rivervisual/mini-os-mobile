def potret(h):
    # ulangi riwayat dan ketikan yang tampil di mockup
    hp = h.buka('.keys [data-a="c:÷"]')
    h.foto(hp)
    riwayat = hp.locator('[data-a^="use:"]').all_inner_texts()
    ketikan = hp.evaluate("e => e.querySelector('.keys').parentElement.querySelector('.big').previousElementSibling.textContent")
    rapi = lambda s: s.replace('−', '-').replace(' ', '').replace('\xa0', '')
    return ''.join(rapi(x.split('=')[0]) + '=C' for x in riwayat) + rapi(ketikan)
