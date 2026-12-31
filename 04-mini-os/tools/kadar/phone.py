def potret(h):
    hp = h.buka('[data-a="d:1"]')
    # tanpa modem tidak ada tombol Call: tiga tab mengisi dek. Kontak OS tidak punya bobot warna
    hp.evaluate("""e => { e.querySelector('[data-a=call]').remove()
        e.querySelectorAll('[data-a^="pt:"]').forEach(b => b.style.flex = '1')
        e.querySelectorAll('[data-a^="who:"] i').forEach(i => { i.style.background = 'color-mix(in srgb,var(--acc) 34%,var(--base))'; i.style.color = 'var(--fg)' })
        e.querySelector('.hd small').textContent = 'Your contacts' }""")
    h.foto(hp)
    return '-'
