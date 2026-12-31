"""Semua uji os-ui sekaligus, ringkas: python tools/uji_os.py [saringan nama uji...]"""
import json, pathlib, re, subprocess, sys

akar = pathlib.Path(__file__).resolve().parents[1]
r = subprocess.run(['cargo', 'test', '-p', 'os-ui', '--lib', '--no-run', '--message-format=json'], cwd=akar, capture_output=True, text=True, encoding='utf-8', errors='replace')
pesan = [json.loads(b) for b in r.stdout.splitlines() if b.startswith('{')]
if r.returncode:
    sys.exit(''.join(p['message']['rendered'] for p in pesan if p.get('message', {}).get('level') == 'error') or r.stderr)
exe = [p['executable'] for p in pesan if p.get('executable') and p['target']['name'] == 'os_ui'][-1]
r = subprocess.run([exe, '--test-threads', '16', *sys.argv[1:]], cwd=akar / 'crates/os-ui', capture_output=True, text=True, encoding='utf-8', errors='replace')
print('\n'.join(b for b in r.stdout.splitlines() + r.stderr.splitlines() if re.search(r'FAILED|panicked|^test result|assertion|^ +(left|right):', b)))
print(re.sub(r'(?s).*?(---- .*)', r'\1', r.stdout)[:6000] if r.returncode else '')
sys.exit(r.returncode)
