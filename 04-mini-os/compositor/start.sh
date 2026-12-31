#!/bin/sh
# Menyiapkan lingkungan driver (chroot dari image vendor, binder sendiri, layanan gralloc)
# lalu menjalankan compositor. Dipanggil os-init: stdin/stdout dipakai untuk protokol.
HERE=$(dirname "$0")
exec 3>&1 1>&2
G=/run/gpuroot
V=/run/gpuvendor
D=/var/lib/dockdroid
LOG=/tmp/compositor.log
mounted() { grep -q " $1 " /proc/mounts; }
CHROOT=$(command -v chroot)
case $CHROOT in /*) ;; *) CHROOT="busybox chroot" ;; esac

mkdir -p $G $V
mount_ro_img() {
    mount -t erofs -o loop,ro "$1" "$2" 2>/dev/null || mount -t ext4 -o loop,ro,noload "$1" "$2"
}
mounted $G || mount_ro_img $D/images/system.img $G || exit 1
mounted $G/apex || mount --bind $G/system/apex $G/apex
mounted $V || mount_ro_img $D/images/vendor.img $V || exit 1
OVL_CODEC="$D/overlays/codec-overlay"
[ -d "$OVL_CODEC" ] || OVL_CODEC="$D/codec-overlay"
OVL_GPU="$D/overlays/gpu-overlay"
[ -d "$OVL_GPU" ] || OVL_GPU="$D/gpu-overlay"
grep -q " $G/vendor overlay " /proc/mounts || mount -t overlay overlay \
    -o ro,lowerdir=$OVL_CODEC:$OVL_GPU:$V $G/vendor || exit 1
mounted $G/proc || mount -t proc proc $G/proc
mounted $G/sys || mount -t sysfs sysfs $G/sys
mounted $G/mnt || mount -t tmpfs tmpfs $G/mnt

# /dev sendiri, dibuat baru tiap kali.
if [ ! -e $G/dev/gpu-boot-own ]; then
    mount -t tmpfs tmpfs $G/dev || exit 1
    touch $G/dev/gpu-boot-own
    mknod -m 666 $G/dev/null c 1 3
    mknod -m 666 $G/dev/zero c 1 5
    mknod -m 666 $G/dev/urandom c 1 9
    mknod -m 600 $G/dev/kmsg c 1 11
    for n in ${GFX_NODES:-kgsl-3d0 ion ashmem fb0}; do
        F=/dev/$n
        [ -e $F ] || F=/dev/graphics/$n
        set -- $(stat -c '%t %T' $F)
        mknod -m 666 $G/dev/$n c $((0x$1)) $((0x$2))
    done
    mkdir $G/dev/binderfs
    mount -t binder binder $G/dev/binderfs || exit 1
fi

# Nama gralloc dibaca dari driver yang ada, supaya tidak ditulis mati per HP.
GRALLOC=$(ls $G/vendor/lib64/hw | sed -n 's/^gralloc\.\(msm.*\|mt.*\|exynos.*\)\.so$/\1/p' | head -1)

cp $HERE/envd $HERE/compositor $G/mnt/ || exit 1
chmod 755 $G/mnt/envd $G/mnt/compositor
APEX=/apex/com.android.runtime/lib64/bionic:/apex/com.android.vndk.current/lib64
export LD_LIBRARY_PATH=/vendor/lib64:/vendor/lib64/egl:/vendor/lib64/hw:/system/lib64:$APEX

# Layanan sisa jalan sebelumnya.
[ -f /run/gpu.pids ] && kill -9 $(cat /run/gpu.pids) 2>/dev/null
PIDS=""
start() {
    $CHROOT $G "$@" >> $LOG 2>&1 &
    PIDS="$PIDS $!"
}

: > $LOG
rm -rf $G/dev/__properties__
timeout -s KILL 10 $CHROOT $G /mnt/envd \
    ro.hardware.gralloc=$GRALLOC ro.hardware.egl=${GFX_EGL:-adreno} $GFX_PROPS \
    hwservicemanager.ready=true servicemanager.ready=true \
    /vendor/build.prop /vendor/default.prop /system/build.prop >> $LOG 2>&1
echo "envd $?  gralloc=$GRALLOC"

start /system/bin/hwservicemanager
start /system/bin/servicemanager
sleep 1
start /vendor/bin/hw/android.hardware.graphics.allocator@2.0-service
sleep 1
echo $PIDS > /run/gpu.pids
$CHROOT $G /mnt/compositor 1>&3
echo "compositor berhenti: $?"
kill -9 $PIDS 2>/dev/null
exit 1
