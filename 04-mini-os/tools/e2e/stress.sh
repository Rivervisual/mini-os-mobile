# Uji beban di HP: sh stress.sh <PIN|-> [putaran]. Perlu /tmp/touch.bin (touch.c) dan compositor jalan.
# PIN hanya argumen; jangan ditulis ke berkas di repo.
PIN=$1
G=/run/gpuroot
mkdir -p $G/dev/input; grep -q " $G/dev/input " /proc/mounts || mount --bind /dev/input $G/dev/input
cp /tmp/touch.bin $G/mnt/touch; chmod 755 $G/mnt/touch
T="chroot $G /mnt/touch"
sw() { $T "$@"; sleep 0.35; }
if [ "$PIN" != - ]; then
    sw 360 1100 360 300 200 # buka kunci
    for d in $(echo "$PIN" | sed 's/./& /g'); do
        case $d in
            0) x=359; y=887 ;;
            *) x=$((156 + (d - 1) % 3 * 203)); y=$((491 + (d - 1) / 3 * 132)) ;;
        esac
        sw $x $y $x $y 40
    done
    sleep 1
fi
i=0
while [ $i -lt ${2:-4} ]; do
    sw 620 700 80 700 140  # All apps
    sw 360 900 360 300 160 # gulir
    sw 360 300 360 900 160
    sw 80 700 620 700 140  # kembali
    sw 180 640 180 640 40  # buka tile
    sw 360 1262 360 800 180
    sw 360 1262 360 1262 500 # Task View
    sw 360 1262 360 800 180
    sw 360 10 360 900 200 # tirai
    sw 360 1100 360 200 200
    i=$((i + 1))
done
grep -c ANIMASI /run/os-gpu.log
grep -E "^GPU:|GAGAL|berhenti" /run/os-gpu.log | tail -5
grep -E "darurat|gagal" /run/os-renderer.log
