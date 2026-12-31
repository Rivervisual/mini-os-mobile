G=/run/gpuroot
T="chroot $G /mnt/touch"
$T 360 1262 360 800 180; sleep 1.5
for i in 1 2 3; do
  $T 620 700 80 700 160; sleep 1.5; $T 200 752 200 752 60; sleep 6
  n=$(grep -c . /run/os-gpu.log)
  $T 360 1262 360 760 160; sleep 2.5
  echo "-- tutup $i"; tail -n +$((n+1)) /run/os-gpu.log | grep -E "^APP|LAMBAT" | tail -8
  tail -1 /run/os-diag.log | cut -c1-120
done
grep -E "menolak|darurat" /run/os-renderer.log
