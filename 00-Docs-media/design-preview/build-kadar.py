"""Rakit kadar.html (galeri layar) dan panduan.html (panduan dev). Jalankan: python design-preview/build-kadar.py"""
import json, pathlib, re, sys
here = pathlib.Path(__file__).resolve().parent
root = here.parent
read = lambda p: p.read_text(encoding='utf-8').replace('\r\n', '\n')
art = read(root / 'crates/mini-ui-kit/src/icon_art.rs')
icons = {m[0]: list(m[1:]) for m in re.findall(r'MiniIcon::(\w+) => art\(\s*r#"(.*?)"#,\s*r#"(.*?)"#,\s*r#"(.*?)"#', art, re.S)}
gallery = read(here / 'kadar.src.html')
guide = read(here / 'panduan.src.html')
doc = read(root / 'docs/07-design-system-kadar.md')


def inline(t):
    t = t.replace('&', '&amp;').replace('<', '&lt;')
    t = re.sub(r'\*\*(.+?)\*\*', r'<b>\1</b>', t)
    t = re.sub(r'`(.+?)`', r'<code>\1</code>', t)
    # Tautan ke bagian lain tetap hidup; tautan berkas cukup tulisannya.
    t = re.sub(r'\[(.+?)\]\(#warna-dan-kontras\)', r'<a href="#kontras">\1</a>', t)
    return re.sub(r'\[(.+?)\]\(.+?\)', r'\1', t)


def section(name):
    """Bagian "## name" dari dokumen desain sebagai HTML (tabel, daftar, paragraf)."""
    m = re.search(r'^## %s\n(.*?)(?=^## |\Z)' % re.escape(name), doc, re.M | re.S)
    if not m:
        sys.exit(f'bagian dokumen tidak ada: {name}')
    out = []
    for block in re.split(r'\n\s*\n', m[1].strip()):
        lines = block.split('\n')
        while lines:
            kind = 't' if lines[0].startswith('|') else 'u' if lines[0].startswith('- ') else 'o' if re.match(r'\d+\. ', lines[0]) else 'p'
            test = {'t': r'\|', 'u': r'- ', 'o': r'\d+\. ', 'p': r'(?!\||- |\d+\. )'}[kind]
            n = 1
            while n < len(lines) and re.match(test, lines[n]):
                n += 1
            part, lines = lines[:n], lines[n:]
            if kind == 't':
                rows = [[inline(c.strip()) for c in l.strip().strip('|').split('|')] for l in part if not re.match(r'\|\s*-', l)]
                head = ''.join(f'<th>{c}</th>' for c in rows[0])
                body = ''.join('<tr>' + ''.join(f'<td>{c}</td>' for c in r) + '</tr>' for r in rows[1:])
                out.append(f'<div class="g-tw"><table class="g-t"><tr>{head}</tr>{body}</table></div>')
            elif kind == 'p':
                out.append('<p>' + inline(' '.join(part)) + '</p>')
            else:
                items = ''.join('<li>' + inline(re.sub(r'^(- |\d+\. )', '', l)) + '</li>' for l in part)
                out.append(f'<{kind}l>{items}</{kind}l>')
    return '\n'.join(out)


def bundle(name, html):
    used = {k: v for k, v in icons.items() if re.search(r"['\"]%s['\"]" % k, gallery + guide)}
    missing = [n for n in re.findall(r"ico\('(\w+)'", html) if n not in icons]
    if missing:
        sys.exit(f'ikon tidak ada di library: {missing}')
    (here / name).write_text(html.replace('/*ICONS*/', json.dumps(used, separators=(',', ':'))), encoding='utf-8', newline='\n')
    print(name, len(used), 'ikon')


css = gallery.split('<style>')[1].split('</style>')[0]
lib = gallery.split('<script>{', 1)[1].split('/*GALERI*/')[0]
page = guide.replace('/*KADAR_CSS*/', css).replace('/*KADAR_LIB*/', lib)
page = re.sub(r'<!--dok:(.*?)-->', lambda m: section(m[1]), page)
bundle('kadar.html', gallery)
bundle('panduan.html', page)
