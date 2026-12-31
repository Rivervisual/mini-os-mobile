ROUNDS=4 sh /tmp/stress.sh
grep -c ANIMASI /run/os-gpu.log
grep -E "LAMBAT|GAGAL|berhenti" /run/os-gpu.log | head -12
grep ANIMASI: /run/os-gpu.log | head -12
grep -E "darurat|gagal" /run/os-renderer.log
awk "/ANIMASI cpu/{n++; s+=\$4; k+=\$6; if(\$4>m)m=\$4} /WAKTU cpu/{print} END{print \"ANIM n=\"n\" rata_ms=\"s/n\" maks_ms=\"m\" KB=\"k/n}" /run/os-renderer.log | tail -4
