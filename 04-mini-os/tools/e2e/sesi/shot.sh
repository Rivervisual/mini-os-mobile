G=/run/gpuroot
T="chroot $G /mnt/touch"
[ -n "$1" ] && { $T "$@"; sleep 2; }
rm -f $G/mnt/screen.raw; touch $G/mnt/shot
$T 4 700 4 700 30; sleep 1.5
gzip -c $G/mnt/screen.raw > /tmp/screen.gz
base64 /tmp/screen.gz
