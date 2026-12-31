def potret(h):
    hp = h.buka('[data-d=po]')
    # OS belum bisa memotret layar: tombol Screenshot tidak dipasang
    h.pg.add_style_tag(content='[data-a="open:crop"] { display: none !important }')
    h.foto(hp)
    return ''
