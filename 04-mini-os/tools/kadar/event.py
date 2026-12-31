def potret(h):
    hp = h.buka('[data-a="evnew"]').element_handle()
    h.pg.add_style_tag(content='.ban{display:none!important}')
    h.ketuk(hp, 'evnew')
    h.pg.wait_for_timeout(600)
    # judul acara di blok diganti jam mulainya, seperti yang ditampilkan OS
    hp.evaluate("""e => [...e.querySelectorAll('[data-d=es]')].forEach(es => [...es.parentElement.children].forEach(x => {
        const jam = { 'Stand-up and mail': '09:00', 'Flash test on phone': '13:00', 'Dinner with Ibu': '19:00' }[x.textContent]
        if (jam) x.textContent = jam
    }))""")
    h.foto(hp)
    return '-'
