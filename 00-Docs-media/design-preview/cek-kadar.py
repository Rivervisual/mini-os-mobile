"""Wrapper verifikasi KADAR UI -> meneruskan ke Source of truth KADAR UI/tools/verify.py."""
import pathlib
import runpy

target = pathlib.Path(__file__).resolve().parent / 'Source of truth KADAR UI' / 'tools' / 'verify.py'
runpy.run_path(str(target), run_name='__main__')
