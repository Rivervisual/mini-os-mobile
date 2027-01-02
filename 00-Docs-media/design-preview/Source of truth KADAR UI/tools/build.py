"""Rakit kadar.src.html, kadar.html, panduan.html, dan core/icons.js dari sumber modular.

Sumber kebenaran modular:
  - core/   (tokens.css, kadar.css, data.js, components.js, phone.js, specimens.js)
  - shell/  (9 modul permukaan OS Shell)
  - apps/   (18 app bawaan KADAR; 1 folder = 1 app)
  - panduan.src.html + 00-Docs-media/docs/07-design-system-kadar.md
  - 04-mini-os/crates/mini-ui-kit/src/icon_art.rs (ikon resmi)

Jalankan:
  python "00-Docs-media/design-preview/Source of truth KADAR UI/tools/build.py"
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
SOT = HERE.parent
DESIGN_PREVIEW = SOT.parent
DOCS_MEDIA = DESIGN_PREVIEW.parent
REPO_ROOT = DOCS_MEDIA.parent

ICON_ART = REPO_ROOT / '04-mini-os/crates/mini-ui-kit/src/icon_art.rs'
DESIGN_DOC = DOCS_MEDIA / 'docs/07-design-system-kadar.md'

CSS_FILES = [
    'core/tokens.css',
    'core/kadar.css',
]

# Urutan modul inti yang dirakit menjadi kadar.src.html (Source of Truth galeri & panduan)
CORE_JS_FILES = [
    'core/data.js',
    'core/components.js',
    'core/phone.js',
    'shell/start/shell.js',
    'shell/lock/shell.js',
    'shell/quick-panel/shell.js',
    'shell/task-view/shell.js',
    'shell/all-apps/shell.js',
    'shell/search/shell.js',
    'shell/system-moments/shell.js',
    'shell/system-tools/shell.js',
    'shell/dialogs/shell.js',
    'apps/notes/app.js',
    'apps/tasks/app.js',
    'apps/photos/app.js',
    'apps/music/app.js',
    'apps/camera/app.js',
    'apps/settings/app.js',
    'apps/phone/app.js',
    'apps/clock/app.js',
    'apps/contacts/app.js',
    'apps/files/app.js',
    'apps/weather/app.js',
    'apps/water/app.js',
    'apps/memory/app.js',
    'apps/calculator/app.js',
    'apps/calendar/app.js',
    'apps/messages/app.js',
    'apps/recorder/app.js',
    'apps/compass/app.js',
    'core/specimens.js',
]

# Modul ekstensi yang dipakai simulator.html (ikut divalidasi ikonnya)
EXT_JS_FILES = [
    'core/extensions.js',
    'shell/system-moments/extensions.js',
    'apps/settings/aosp.js',
    'apps/camera/qr.js',
    'apps/terminal/app.js',
    'apps/browser/app.js',
    'apps/android-apps/app.js',
    'apps/dev-hardware/app.js',
]

GALLERY_BOOT = """/*GALERI*/
const wall=document.getElementById('wall'),all=[],by={},seen=new IntersectionObserver(es=>es.forEach(e=>e.target.ph.off=!e.isIntersecting));
CAP.forEach(([g,list])=>{wall.insertAdjacentHTML('beforeend',`<h2 class="sec">${g}</h2><div class="wall"></div>`);const w=wall.lastChild;Object.entries(list).forEach(([k,[t,d]])=>{const f=document.createElement('figure');f.innerHTML=`<div></div><figcaption><b>${t}</b>${d}</figcaption>`;w.append(f);Phone.prototype.id=all.length;const p=new Phone(f.firstChild,{keyboard:'notes',banner:'calendar'}[k]||k);p.demo=k;if(k==='keyboard'){p.notes[2]='Wi-Fi at the office\\nAsk Budi for the new one, then t';p.note=2;p.cr=p.notes[2].length;p.kb=1}p.id=all.length;f.firstChild.ph=p;seen.observe(f.firstChild);p.at=null;p.draw();all.push(p);by[k]=p})});
by.start.act('play');

document.getElementById('sys').innerHTML=[['Komponen dasar',KIT],['Komponen kadar',SP]].map(([g,L])=>`<h2 class="sec">${g}</h2><div class="spec">${L.map(([t,d,h,c])=>`<div>${stage(h,c)}<p><b>${t}</b>${d}</p></div>`).join('')}</div>`).join('');

const q=new URLSearchParams(location.search);if(q.get('t')){Phone.prototype.diam=1;by.notif.act('grp:2');by.recent.act('tv:2');by.apps.act('kb');by.apps.type('109');by.keyboard.type('pg');by.notes.act('note:1');by.settings.set='battery';by.settings.draw();by.music.act('queue');by.phone.act('d:2');by.phone.act('d:9');by.phone.num='5550142';by.phone.act('call');by.files.act('list:1');by.photos.act('pic:5');by.camera.act('face');by.lock.act('plug');by.start.sy=400;by.start.draw();delete Phone.prototype.diam}
if(q.get('guide')){root.classList.add('guides');paint()}if(q.get('theme')){root.dataset.theme=q.get('theme');root.dataset.accent=q.get('accent')||'blue';paint();by.settings.draw()}
const loop=t=>{if(!KEEP||all.some(p=>p.run||p.swRun))all.forEach(p=>p.tick(KEEP?0:t));requestAnimationFrame(loop)};requestAnimationFrame(loop);"""


def read(p: pathlib.Path) -> str:
    return p.read_text(encoding='utf-8').replace('\r\n', '\n')


def inline_md(t: str) -> str:
    t = t.replace('&', '&amp;').replace('<', '&lt;')
    t = re.sub(r'\*\*(.+?)\*\*', r'<b>\1</b>', t)
    t = re.sub(r'`(.+?)`', r'<code>\1</code>', t)
    t = re.sub(r'\[(.+?)\]\(#warna-dan-kontras\)', r'<a href="#kontras">\1</a>', t)
    return re.sub(r'\[(.+?)\]\(.+?\)', r'\1', t)


def doc_section(doc: str, name: str) -> str:
    """Bagian '## name' dari dokumen desain sebagai HTML (tabel, daftar, paragraf)."""
    m = re.search(r'^## %s\n(.*?)(?=^## |\Z)' % re.escape(name), doc, re.M | re.S)
    if not m:
        sys.exit(f'GAGAL: bagian dokumen tidak ada: {name}')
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
                rows = [[inline_md(c.strip()) for c in l.strip().strip('|').split('|')] for l in part if not re.match(r'\|\s*-', l)]
                head = ''.join(f'<th>{c}</th>' for c in rows[0])
                body = ''.join('<tr>' + ''.join(f'<td>{c}</td>' for c in r) + '</tr>' for r in rows[1:])
                out.append(f'<div class="g-tw"><table class="g-t"><tr>{head}</tr>{body}</table></div>')
            elif kind == 'p':
                out.append('<p>' + inline_md(' '.join(part)) + '</p>')
            else:
                items = ''.join('<li>' + inline_md(re.sub(r'^(- |\d+\. )', '', l)) + '</li>' for l in part)
                out.append(f'<{kind}l>{items}</{kind}l>')
    return '\n'.join(out)


def main() -> None:
    if not ICON_ART.exists():
        sys.exit(f'GAGAL: tidak ditemukan {ICON_ART}')
    if not DESIGN_DOC.exists():
        sys.exit(f'GAGAL: tidak ditemukan {DESIGN_DOC}')

    art = read(ICON_ART)
    icons = {
        m[0]: list(m[1:])
        for m in re.findall(r'MiniIcon::(\w+) => art\(\s*r#"(.*?)"#,\s*r#"(.*?)"#,\s*r#"(.*?)"#', art, re.S)
    }

    # 1. Perbarui core/icons.js agar selalu 100% sinkron dengan mini-ui-kit
    (SOT / 'core/icons.js').write_text(
        '/* KADAR Official Icons — generated from 04-mini-os/crates/mini-ui-kit/src/icon_art.rs */\n'
        'const IC=' + json.dumps(icons, separators=(',', ':')) + ';\n',
        encoding='utf-8',
        newline='\n',
    )

    # 2. Gabungkan CSS (sesuaikan jalur relatif Inter.ttf untuk HTML di root SOT)
    css = '\n'.join(read(SOT / f).strip() for f in CSS_FILES)
    css = css.replace("url('../../../../04-mini-os/", "url('../../../04-mini-os/")

    # 3. Gabungkan JS modular menjadi kadar.src.html
    lib_js = '\n\n'.join(read(SOT / f).strip() for f in CORE_JS_FILES)
    gallery_src = (
        '<!DOCTYPE html>\n'
        '<html lang="id" data-theme="dark" data-accent="blue">\n'
        '<head>\n'
        '<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">\n'
        '<title>Kadar app bawaan</title>\n'
        '<style>\n' + css + '\n</style>\n'
        '</head>\n'
        '<body>\n'
        '<div class="top"><div><h1>Kadar, bahasa desain Mini OS</h1>'
        '<p>Warna aksen selalu berarti kadar: seberapa penuh, seberapa jauh, seberapa sibuk. '
        'Semua layar di bawah hidup, jadi geser dan ketuk saja. Pill membawa ke Start, geser dari tepi kiri untuk kembali, '
        'tarik dari atas untuk panel cepat, dan tahan pill untuk melihat app yang terbuka. Isinya data contoh.</p></div>'
        '<div class="sw" id="sw"></div></div>\n'
        '<nav class="nav"><a href="#wall">Layar</a><a href="#sys">Katalog komponen</a>'
        '<a href="panduan.html">Panduan dev</a><a href="simulator.html">Simulator 1 HP</a></nav>'
        '<main id="wall"></main>\n'
        '<section id="sys"></section>\n'
        '<script>{\n'
        'const IC=/*ICONS*/;\n' + lib_js + '\n' + GALLERY_BOOT + '\n'
        '}</script>\n'
        '</body></html>\n'
    )

    # Validasi semua nama ikon di sumber inti + ekstensi + panduan
    guide_src = read(SOT / 'panduan.src.html')
    ext_blob = '\n'.join(read(SOT / f) for f in EXT_JS_FILES if (SOT / f).exists())
    all_code = gallery_src + '\n' + guide_src + '\n' + ext_blob
    missing = sorted({n for n in re.findall(r"ico\('(\w+)'", all_code) if n not in icons})
    if missing:
        sys.exit(f'GAGAL: ikon tidak ada di mini-ui-kit: {missing}')

    # Tulis kadar.src.html (sumber terakit yang kompatibel dengan galeri_kadar.py & SKILL.md)
    (SOT / 'kadar.src.html').write_text(gallery_src, encoding='utf-8', newline='\n')

    # Rakit kadar.html & panduan.html
    doc = read(DESIGN_DOC)
    lib_for_guide = gallery_src.split('<script>{', 1)[1].split('/*GALERI*/')[0]
    guide_page = guide_src.replace('/*KADAR_CSS*/', css).replace('/*KADAR_LIB*/', lib_for_guide)
    guide_page = re.sub(r'<!--dok:(.*?)-->', lambda m: doc_section(doc, m[1]), guide_page)

    used = {k: v for k, v in icons.items() if re.search(r"['\"]%s['\"]" % k, gallery_src + guide_src)}
    icons_json = json.dumps(used, separators=(',', ':'))

    for name, html_out in [('kadar.html', gallery_src), ('panduan.html', guide_page)]:
        (SOT / name).write_text(html_out.replace('/*ICONS*/', icons_json), encoding='utf-8', newline='\n')
        print(f'OK {name}: {len(used)} ikon (total library {len(icons)})')

    print(f'OK core/icons.js: {len(icons)} ikon')
    print(f'OK kadar.src.html: dirakit dari {len(CSS_FILES)} CSS + {len(CORE_JS_FILES)} modul JS')


if __name__ == '__main__':
    main()
