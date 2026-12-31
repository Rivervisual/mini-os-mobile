"""Uji headless layar Kadar di OS terhadap mockup.

    python tools/uji_kadar.py [layar...]          banding piksel (K2)
    python tools/uji_kadar.py --ms [layar...]     tambah kecepatan (K6, build `ukur`)
    python tools/uji_kadar.py --ukuran 800x1280   potret di kanvas lain, tanpa banding

Status bar (48 px atas) dan pill (56 px bawah) milik OS, tidak ikut dibandingkan.
Pekerjaan dibagi ke beberapa proses. Potret mockup disimpan dan hanya diulang bila mockup,
skrip layarnya, atau berkas ini berubah.

Tiap layar punya tools/kadar/<nama>.py (nama = ui/<nama>.html) dengan potret(h):
  memotret mockup lewat h.layar / h.buka / h.foto, lalu mengembalikan keadaan (string) untuk
  potret() di jembatan OS-nya, atau (keadaan, batas_bawah_css[, batas_atas_css]) bila hanya
  sebagian yang dibandingkan. Tiap layar mendapat halaman mockup baru."""
import argparse, hashlib, importlib.util, json, os, pathlib, re, subprocess, sys

akar = pathlib.Path(__file__).resolve().parents[1]
out = akar / 'tools/out/kadar'
MOCKUP = akar.parent / '00-Docs-media/design-preview/Source of truth KADAR UI/kadar.html'
FONT = akar / 'crates/os-ui/assets/Inter.ttf'
PEKERJA_BROWSER, PEKERJA_OS = 4, 8


class H:
    mockup = MOCKUP

    def __init__(self, pg, nama):
        self.pg, self.nama = pg, nama

    def layar(self, nama, *aksi):
        """HP galeri `nama`, setelah menjalankan aksi (nilai data-a) lewat kode mockup sendiri."""
        i = self.pg.evaluate("n => [...document.querySelectorAll('.ph')].findIndex(e => e.ph && e.ph.demo === n)", nama)
        assert i >= 0, f'tidak ada layar {nama} di galeri'
        hp = self._siap(self.pg.locator('.ph').nth(i))
        for a in aksi:
            hp.evaluate('(e, a) => e.ph.act(a)', a)
        return hp

    def buka(self, penanda):
        return self._siap(self.pg.locator(f'.ph:has({penanda})').first)

    def _siap(self, hp):
        hp.scroll_into_view_if_needed()
        # HP galeri bisa berada di posisi pecahan; Edge lalu membulatkan kotak dan teksnya berbeda arah
        hp.evaluate("e => { const y = e.getBoundingClientRect().y + scrollY; e.style.position = 'relative'; e.style.top = Math.ceil(y) - y + 'px' }")
        hp.evaluate("e => { e.style.borderRadius = '0'; e.style.outline = 'none'; e.querySelectorAll('.bar,.pill').forEach(x => x.style.visibility = 'hidden') }")
        return hp

    def foto(self, hp):
        self.pg.wait_for_timeout(600)
        r = hp.bounding_box()
        self.pg.screenshot(path=str(out / f'{self.nama}.mockup.png'), clip={'x': r['x'], 'y': round(r['y']), 'width': 360, 'height': 640})

    def ketuk(self, el, aksi):
        # tombol digambar ulang tiap frame: ketuk dengan tetikus di posisinya (el = element_handle)
        k = el.evaluate("(e, a) => { const r = e.querySelector(`[data-a=\"${a}\"]`).getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2] }", aksi)
        self.pg.mouse.click(*k)


def sidik(berkas):
    h = hashlib.sha256()
    for f in (MOCKUP, pathlib.Path(__file__), berkas):
        h.update(f.read_bytes())
    return h.hexdigest()


def tersimpan(nama):
    """(keadaan, atas, bawah) dari potret sebelumnya bila masih berlaku."""
    f = out / f'{nama}.json'
    if f.exists() and (out / f'{nama}.mockup.png').exists():
        d = json.loads(f.read_text(encoding='utf-8'))
        if d['sidik'] == sidik(akar / f'tools/kadar/{nama}.py'):
            return d


def potret_mockup(daftar):
    from playwright.sync_api import sync_playwright
    gagal = 0
    with sync_playwright() as P:
        b = P.chromium.launch(channel='msedge')
        for nama in daftar:
            berkas = akar / f'tools/kadar/{nama}.py'
            spec = importlib.util.spec_from_file_location(nama, berkas)
            modul = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(modul)
            pg = b.new_page(viewport={'width': 1600, 'height': 900}, device_scale_factor=2)
            pg.set_default_timeout(15000)
            # Mockup menunjuk ../crates/... relatif ke folder lamanya; tanpa ini browser diam-diam memakai font lain.
            pg.route('**/Inter.ttf', lambda r: r.fulfill(path=str(FONT), content_type='font/ttf', headers={'Access-Control-Allow-Origin': '*'}))
            try:
                pg.goto(MOCKUP.as_uri())
                assert pg.evaluate("document.fonts.load('16px Inter').then(f => f.length > 0)"), 'font Inter tidak termuat'
                hasil = modul.potret(H(pg, nama))
                keadaan, bawah, atas = (hasil + (24,))[:3] if isinstance(hasil, tuple) else (hasil, 612, 24)
                (out / f'{nama}.json').write_text(json.dumps(dict(sidik=sidik(berkas), keadaan=keadaan, atas=round(atas * 2), bawah=round(bawah * 2))), encoding='utf-8')
            except Exception as e:
                gagal += 1
                print(f'{nama}: mockup gagal dipotret: {str(e).splitlines()[0]}', flush=True)
            pg.close()
        b.close()
    sys.exit(gagal)


def bangun(profil):
    cmd = ['cargo', 'test', '-p', 'os-ui', '--lib', '--no-run'] + (['--profile', 'ukur'] if profil == 'ukur' else [])
    r = subprocess.run(cmd, cwd=akar, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode:
        sys.exit(r.stderr)
    return akar / re.findall(r'Executable .*\((.+?)\)', r.stderr)[-1]


def jalankan_os(exe, n, **env):
    semua = [subprocess.Popen([str(exe), 'potret_kadar', '--ignored'], cwd=akar / 'crates/os-ui', stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                              env=dict(os.environ, KADAR_BAGIAN=f'{i}/{n}', KADAR_OUT=str(out), **env)) for i in range(n)]
    keluaran = [p.communicate()[0].decode('utf-8', 'replace') for p in semua]
    for p, k in zip(semua, keluaran):
        if p.returncode:
            sys.exit(k)


def banding(nama, d):
    from PIL import Image, ImageChops
    kotak = (0, d['atas'], 720, d['bawah'])
    acuan = Image.open(out / f'{nama}.mockup.png').convert('RGB')
    kita = Image.frombytes('RGB', (720, 1280), (out / f'{nama}.rgb').read_bytes())
    r, g, b = ImageChops.difference(acuan.crop(kotak), kita.crop(kotak)).split()
    m = ImageChops.lighter(ImageChops.lighter(r, g), b).point(lambda v: 255 if v > 64 else 0)
    tanda = kita.copy()
    tanda.paste((255, 0, 0), kotak[:2], m)
    lembar = Image.new('RGB', (2190, 1280), (0, 255, 0))
    for i, im in enumerate([acuan, kita, tanda]):
        lembar.paste(im, (i * 735, 0))
    lembar.resize((1095, 640)).save(out / f'{nama}.png')
    return m.histogram()[255] / (720 * (d['bawah'] - d['atas']))


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('layar', nargs='*')
    a.add_argument('--ms', action='store_true')
    a.add_argument('--ukuran')
    a.add_argument('--mockup', action='store_true', help=argparse.SUPPRESS)
    a = a.parse_args()
    out.mkdir(parents=True, exist_ok=True)
    nama = a.layar or sorted(f.stem for f in (akar / 'tools/kadar').glob('*.py'))
    if a.mockup:
        potret_mockup(nama)

    for f in out.glob('*.keadaan'):
        f.unlink()
    kurang = [n for n in nama if not tersimpan(n)]
    bagi = [kurang[i::PEKERJA_BROWSER] for i in range(PEKERJA_BROWSER)]
    browser = [subprocess.Popen([sys.executable, __file__, '--mockup', *b]) for b in bagi if b]
    exe = bangun('ukur' if a.ms else 'dev')
    for p in browser:
        p.wait()
    data = {n: d for n in nama if (d := tersimpan(n))}
    for n, d in data.items():
        (out / f'{n}.keadaan').write_text(d['keadaan'], encoding='utf-8')

    if a.ukuran:
        from PIL import Image
        w, h = map(int, a.ukuran.split('x'))
        jalankan_os(exe, PEKERJA_OS, KADAR_UKURAN=a.ukuran)
        (out / a.ukuran).mkdir(exist_ok=True)
        for n in data:
            Image.frombytes('RGB', (w, h), (out / f'{n}.rgb').read_bytes()).save(out / a.ukuran / f'{n}.png')
        print(f'{len(data)} layar: {out / a.ukuran}')
        return
    # kecepatan diukur berurutan: proses lain yang sibuk membuat angkanya salah
    jalankan_os(exe, 1 if a.ms else PEKERJA_OS, KADAR_FRAME='60' if a.ms else '0')
    gagal = len(nama) - len(data)
    for n, d in data.items():
        beda, teks, lulus = banding(n, d), '', True
        if a.ms:
            ms = float((out / f'{n}.ms').read_text())
            teks, lulus = f'  K6 {ms:.2f} ms (batas 16)', ms <= 16
        lulus &= beda <= 0.01
        gagal += not lulus
        print(f"{n:20} {'LULUS' if lulus else 'GAGAL'}  K2 {beda * 100:.2f}% (batas 1%){teks}")
    print(f'{len(nama) - gagal} dari {len(nama)} lulus')
    sys.exit(1 if gagal else 0)


if __name__ == '__main__':
    main()
