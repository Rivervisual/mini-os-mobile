"""Setelah boot: pastikan Android hidup, buka kunci (PIN uji), buka Brave."""
import os, time, phone

def t(c, d=1.5):
    phone.run('/tmp/touch ' + c); time.sleep(d)

def booted():
    return '1' in phone.run('/root/dockdroid exec $(cat /run/dockdroid/guest.pid) /system/bin/getprop sys.boot_completed').split('\n')[0]

time.sleep(100)
if not booted():
    print('composer macet saat boot, restart')
    phone.run("kill $(ps | grep composer@2.1 | grep -v grep | awk '{print $1}' | head -1)"); time.sleep(60)
phone.shot(os.environ['SHOT'])
t('power', 3); t('swipe 360 1150 360 300 200', 2.5)
for p in ['360 882', '360 486', '156 618', '564 750']:
    t('tap ' + p, 1.2)
time.sleep(3); t('swipe 360 1262 360 500 200', 2.5); t('swipe 660 700 60 700 200', 2.5); t('tap 200 624', 30)
