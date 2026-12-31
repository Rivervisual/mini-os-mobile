def potret(h):
    hp = h.buka('[data-d=timer]').element_handle()
    h.ketuk(hp, 'tab:alarm')
    h.foto(hp)
    return '-'
