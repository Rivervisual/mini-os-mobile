"""Galeri semua layar prototype Kadar di samping layar OS yang sebenarnya.

    python tools/galeri_kadar.py            potret ulang semuanya, lalu tulis tools/out/kadar/galeri/index.html
    python tools/galeri_kadar.py --tulis    hanya tulis ulang halamannya

Mockup dipotret apa adanya (tidak disesuaikan seperti di uji_kadar.py), jadi yang belum ada di OS kelihatan.
STATUS di bawah diisi dengan tangan setelah layarnya dilihat: s = sudah, k = sebagian, b = belum."""
import html, json, pathlib, re, subprocess, sys
import uji_kadar as U

dir_ = U.out / 'galeri'
SUMBER = U.MOCKUP.with_name('kadar.src.html')

# kunci prototype: (status, layar OS sebagai "nama" skrip tools/kadar atau "layar:keadaan", yang masih kurang)
from galeri_status import LAIN, STATUS


def kelompok():
    """[(kelompok, [(kunci, judul, keterangan)])] dari daftar CAP di prototype."""
    s = SUMBER.read_text(encoding='utf-8')
    b = s[s.index('const CAP='):s.index('const AC=')]
    hasil = []
    for g in re.finditer(r"\['([^']+)',\{(.*?)\}\]", b, re.S):
        hasil.append((g[1], re.findall(r"(\w+):\['([^']*)','([^']*)'\]", g[2])))
    return hasil


def daftar():
    """[(kelompok, [(id, judul, keterangan, kunci mockup, aksi mockup, status, OS, kurang)])]"""
    hasil = [(g, [(k, t, d, k, [], *STATUS[k]) for k, t, d in isi]) for g, isi in kelompok()]
    return hasil + [(g, [(i, t, '', k, a, *sisa) for i, t, k, a, *sisa in isi]) for g, isi in LAIN]


def potret_mockup(semua):
    from playwright.sync_api import sync_playwright
    with sync_playwright() as P:
        b = P.chromium.launch(channel='msedge')
        pg, dipakai = None, set()
        for id_, _, _, kunci, aksi, *_ in semua:
            # potret lama tetap berlaku selama mockup dan aksinya sama
            tanda, isi = dir_ / f'{id_}.sidik', f'{U.sidik(pathlib.Path(U.__file__))} {kunci} {aksi}'
            if tanda.exists() and tanda.read_text() == isi and (dir_ / f'{id_}.mockup.png').exists():
                continue
            if pg is None or kunci in dipakai:
                pg and pg.close()
                pg = b.new_page(viewport={'width': 1600, 'height': 900}, device_scale_factor=2)
                pg.set_default_timeout(15000)
                pg.route('**/Inter.ttf', lambda r: r.fulfill(path=str(U.FONT), content_type='font/ttf', headers={'Access-Control-Allow-Origin': '*'}))
                pg.goto(U.MOCKUP.as_uri())
                dipakai.clear()
            dipakai.add(kunci)
            try:
                h = U.H(pg, 'galeri/' + id_)
                h.foto(h.layar(kunci, *aksi))
                tanda.write_text(isi)
            except Exception as e:
                print(f'{id_}: mockup gagal dipotret: {str(e).splitlines()[0]}', flush=True)
        b.close()


def potret_os(semua):
    for f in dir_.glob('*.keadaan'):
        f.unlink()
    for id_, *_, os_, _ in semua:
        if not os_:
            continue
        if ':' not in os_:
            d = U.out / f'{os_}.json'
            k = json.loads(d.read_text(encoding='utf-8'))['keadaan'] if d.exists() else '-'
            os_ = k if k.startswith('halaman:') else f'{os_}:{k}'
        (dir_ / f'{id_}.keadaan').write_text(os_, encoding='utf-8')
    exe = U.bangun('dev')
    U.out, lama = dir_, U.out
    U.jalankan_os(exe, U.PEKERJA_OS, KADAR_FRAME='0')
    U.out = lama


def ringkas(semua):
    from PIL import Image
    for id_, *_, os_, _ in semua:
        m, r = dir_ / f'{id_}.mockup.png', dir_ / f'{id_}.rgb'
        if m.exists():
            Image.open(m).convert('RGB').resize((540, 960), Image.LANCZOS).save(dir_ / f'{id_}.m.jpg', quality=88)
        if os_ and r.exists():
            Image.frombytes('RGB', (720, 1280), r.read_bytes()).resize((540, 960), Image.LANCZOS).save(dir_ / f'{id_}.o.jpg', quality=88)


NAMA = {'s': 'Sudah', 'k': 'Sebagian', 'b': 'Belum'}


def tulis(kel):
    e = html.escape
    pokok = [x for g, isi in kel[:-len(LAIN)] for x in isi]
    semua = [x for g, isi in kel for x in isi]
    n = lambda L, s: sum(x[5] == s for x in L)
    bagian = ''
    for g, isi in kel:
        kartu = ''
        for id_, judul, ket, _, _, st, os_, kurang in isi:
            ada = os_ and (dir_ / f'{id_}.o.jpg').exists()
            kanan = f'<img loading="lazy" src="{id_}.o.jpg" alt="Layar OS">' if ada else f'<div class="kosong">{"Belum dibuat" if st == "b" else "Belum dipotret"}</div>'
            kartu += (f'<article data-s="{st}"><h3>{e(judul)}<span class="st {st}">{NAMA[st]}</span></h3>'
                      f'<div class="dua"><figure><img loading="lazy" src="{id_}.m.jpg" alt="Prototype"><figcaption>Prototype</figcaption></figure>'
                      f'<figure>{kanan}<figcaption>OS</figcaption></figure></div>'
                      + (f'<p>{"Kurang: " if st == "k" else ""}{e(kurang)}</p>' if kurang else '') + '</article>')
        bagian += f'<section><h2>{e(g)}</h2><div class="petak">{kartu}</div></section>'
    tombol = ''.join(f'<button data-f="{s}" aria-pressed="{"true" if s == "" else "false"}">{t} ({c})</button>' for s, t, c in
                     [('', 'Semua', len(semua))] + [(s, NAMA[s], n(semua, s)) for s in 'skb'])
    (dir_ / 'index.html').write_text(f'''<!DOCTYPE html>
<html lang="id"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Galeri port Kadar</title>
<style>
:root{{color-scheme:dark}}
body{{margin:0;padding:32px;background:#111215;color:#f2f2f3;font:16px/1.5 Inter,"Segoe UI",sans-serif}}
h1{{font-size:28px;font-weight:600;margin:0 0 4px}} h2{{font-size:20px;font-weight:600;margin:40px 0 16px}}
.info{{color:#b4b6bd;margin:0 0 4px;max-width:70ch}}
nav{{position:sticky;top:0;z-index:2;display:flex;flex-wrap:wrap;gap:8px;padding:16px 0;background:#111215}}
button{{font:inherit;color:inherit;background:#26282e;border:0;border-radius:8px;padding:8px 16px;min-height:44px;cursor:pointer}}
button[aria-pressed=true]{{background:#f2f2f3;color:#111215}} button:focus-visible{{outline:2px solid #6cb8f6;outline-offset:2px}}
.petak{{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,440px),1fr));gap:24px}}
article{{background:#1b1c21;border-radius:12px;padding:16px}}
h3{{display:flex;justify-content:space-between;align-items:center;gap:8px;font-size:16px;font-weight:600;margin:0 0 12px}}
.st{{font-size:14px;font-weight:500;border-radius:6px;padding:2px 10px;white-space:nowrap}}
.s{{background:#12492a;color:#b9f3cd}} .k{{background:#594107;color:#ffe3a1}} .b{{background:#5c2020;color:#ffd0cc}}
.dua{{display:grid;grid-template-columns:1fr 1fr;gap:12px}} figure{{margin:0}}
img,.kosong{{display:block;width:100%;aspect-ratio:9/16;border-radius:8px;background:#000}} img{{cursor:zoom-in}}
.kosong{{display:grid;place-items:center;background:none;box-shadow:inset 0 0 0 1px #3a3c44;color:#b4b6bd;font-size:14px}}
figcaption{{font-size:14px;color:#b4b6bd;margin-top:6px}} article p{{margin:12px 0 0;font-size:14px;color:#d5d6da}}
dialog{{border:0;padding:0;background:#111215;max-width:100vw;max-height:100vh}} dialog::backdrop{{background:rgba(0,0,0,.85)}}
dialog .dua{{gap:16px;padding:16px}} dialog img{{width:auto;height:calc(100vh - 64px);cursor:zoom-out}}
[hidden]{{display:none!important}}
</style></head><body>
<h1>Galeri port Kadar ke OS</h1>
<p class="info">{len(pokok)} layar di galeri prototype: {n(pokok, "s")} sudah, {n(pokok, "k")} sebagian, {n(pokok, "b")} belum. Ditambah {len(semua) - len(pokok)} halaman dan keadaan di dalamnya.</p>
<p class="info">Kiri prototype asli, kanan gambar dari kode OS. Klik gambar untuk membesarkan keduanya. Isi data boleh berbeda; yang dinilai susunan dan kelengkapannya.</p>
<nav>{tombol}</nav>{bagian}
<dialog></dialog>
<script>
const tb=[...document.querySelectorAll('button')],dl=document.querySelector('dialog');
tb.forEach(b=>b.onclick=()=>{{tb.forEach(x=>x.setAttribute('aria-pressed',x===b));
  document.querySelectorAll('article').forEach(a=>a.hidden=!!b.dataset.f&&a.dataset.s!==b.dataset.f);
  document.querySelectorAll('section').forEach(s=>s.hidden=!s.querySelector('article:not([hidden])'))}});
document.querySelectorAll('article img').forEach(i=>i.onclick=()=>{{
  dl.innerHTML='<div class="dua">'+[...i.closest('.dua').querySelectorAll('img')].map(x=>'<img src="'+x.src+'" alt="'+x.alt+'">').join('')+'</div>';dl.showModal()}});
dl.onclick=()=>dl.close();
</script></body></html>''', encoding='utf-8')
    print(f'{len(pokok)} layar: {n(pokok, "s")} sudah, {n(pokok, "k")} sebagian, {n(pokok, "b")} belum; {len(semua) - len(pokok)} keadaan lain')
    print(dir_ / 'index.html')


def main():
    dir_.mkdir(parents=True, exist_ok=True)
    kel = daftar()
    semua = [x for _, isi in kel for x in isi]
    if len(sys.argv) > 2 and sys.argv[1] == '--mockup':
        i, n = map(int, sys.argv[2].split('/'))
        return potret_mockup(semua[i::n])
    if '--tulis' not in sys.argv:
        browser = [subprocess.Popen([sys.executable, __file__, '--mockup', f'{i}/4']) for i in range(4)]
        potret_os(semua)
        for p in browser:
            p.wait()
        ringkas(semua)
    tulis(kel)


if __name__ == '__main__':
    main()
