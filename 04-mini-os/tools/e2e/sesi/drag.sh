G=/run/gpuroot
T="chroot $G /mnt/touch"
$T 360 1262 360 800 180; sleep 1.5; $T 620 700 80 700 160; sleep 1.5; $T 200 752 200 752 60; sleep 9
grep ^APP /run/os-gpu.log | tail -1
for i in 1 2 3; do $T 360 1262 360 900 1500; sleep 3; $T 360 800 360 800 60; sleep 1; $T 200 500 200 500 60; sleep 2; done
grep -E "^APP|LAMBAT" /run/os-gpu.log | tail -14
grep -E "menolak|darurat" /run/os-renderer.log
