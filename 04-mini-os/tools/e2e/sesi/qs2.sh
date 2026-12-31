G=/run/gpuroot
T="chroot $G /mnt/touch"
$T 360 1262 360 800 180; sleep 1.5; $T 620 700 80 700 160; sleep 1.5; $T 200 752 200 752 60; sleep 9
n=$(grep -c . /run/os-gpu.log); g=$(grep -E "^GPU:" /run/os-gpu.log | tail -1); echo "$g"
for i in 1 2 3 4; do
  $T 360 1262 90 1210 900; sleep 1.5; $T 360 200 360 200 40; sleep 1.2
  $T 360 1262 630 1210 900; sleep 1.8; $T 360 100 360 100 40; sleep 1.2
done
tail -n +$((n+1)) /run/os-gpu.log | grep -E "LAMBAT|^GPU" | tail -30
echo "lambat_app=$(tail -n +$((n+1)) /run/os-gpu.log | grep -c 'app 1')"
tail -2 /run/os-diag.log | cut -c1-200
