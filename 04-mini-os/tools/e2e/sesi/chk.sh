echo "== jalur"; grep -iE "gpu|cpu|darurat|gagal|mati" /run/os-renderer.log | grep -vE "ANIMASI cpu|WAKTU" | tail -8
echo "== error compositor"; grep -ciE "menolak|ditolak|gagal|error|die|rusak|berhenti" /run/os-gpu.log; grep -iE "menolak|ditolak|gagal|error|rusak|berhenti" /run/os-gpu.log | tail -6
echo "== frame"; grep -E "^GPU:" /run/os-gpu.log | tail -4; echo "lambat=$(grep -c ^LAMBAT /run/os-gpu.log) lebih33=$(awk '/^LAMBAT/{split($0,a,"total "); if (a[2]+0>33000) n++} END{print n+0}' /run/os-gpu.log)"
awk '/^LAMBAT/{split($0,a,"total "); if (a[2]+0>33000) print}' /run/os-gpu.log | tail -10
echo "== animasi terburuk"; grep "^ANIMASI:" /run/os-gpu.log | sed 's/.*terburuk //' | sort -n | tail -3
echo "== diag"; grep LAMBAT /run/os-diag.log | tail -6
echo "== kernel"; dmesg | grep -iE "kgsl|mdss|mdp|segfault|oom|out of memory" | grep -iE "err|fail|fault|timeout|hang|oom|kill" | tail -8
echo "== proses"; ps | grep -E "[c]ompositor|[o]s-init|/[i]nit" | head; uptime
