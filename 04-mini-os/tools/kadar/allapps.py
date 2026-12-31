def potret(h):
    hp = h.buka('[aria-label="Sort by use"]')
    el = hp.element_handle()
    # Pastikan menu tekan lama tertutup agar yang difoto murni All apps
    if hp.locator('.menu').count() > 0:
        hp.locator('.dim').click(position={'x': 10, 'y': 10})
    h.foto(el)
    return 'biasa'
