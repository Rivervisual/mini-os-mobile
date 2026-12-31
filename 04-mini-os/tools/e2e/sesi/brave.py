from phone import run
run('chroot /run/gpuroot /mnt/touch 360 100 360 100 40; sleep 1',30)
for f in ['qs2','drag','close']:
    o=run('sh /tmp/%s.sh; echo SELESAI'%f,150)
    print('=====',f); print('\n'.join(l for l in o.splitlines() if 'linker' not in l)[-1800:])
