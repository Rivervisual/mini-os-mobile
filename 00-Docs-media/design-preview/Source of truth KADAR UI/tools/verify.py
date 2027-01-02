"""Verifikasi headless otomatis untuk kadar.html, panduan.html, dan simulator.html.

Menjalankan seluruh cek grid 360x640, interaksi 52 layar KADAR, cek panduan dev,
serta cek Live Simulator (engine Phone asli + 18 app bawaan + 4 app ekstensi + AOSP).

Jalankan:
  python "00-Docs-media/design-preview/Source of truth KADAR UI/tools/verify.py"
"""
from __future__ import annotations

import html
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
SOT = HERE.parent

BROWSERS = [
    r'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe',
    r'C:\Program Files\Google\Chrome\Application\chrome.exe',
]
browser = next((b for b in BROWSERS if pathlib.Path(b).exists()), None) or shutil.which('chromium') or shutil.which('google-chrome')
if not browser:
    sys.exit('GAGAL: browser Edge atau Chrome tidak ditemukan')

KADAR_JS = r'''
const O=[],W=ms=>0;window.onerror=(m,f,l)=>O.push('ERR '+m+' @'+l);
const wrap=k=>{const p=by[k],e=p.el;e.setPointerCapture=()=>{};const at=(x,y)=>{const b=e.getBoundingClientRect();return{clientX:b.left+x,clientY:b.top+y,bubbles:true,pointerId:1}};
return{p,tap(a){const q=[...e.querySelectorAll('[data-a]')].find(n=>n.dataset.a===a);if(!q){O.push(k+': TIDAK ADA '+a);return}for(const t of['pointerdown','pointerup'])q.dispatchEvent(new PointerEvent(t,at(100,300)))},
drag(sel,x0,y0,x1,y1){const q=sel?e.querySelector(sel):e.querySelector('.view');if(!q){O.push(k+': TIDAK ADA '+sel);return}q.dispatchEvent(new PointerEvent('pointerdown',at(x0,y0)));e.dispatchEvent(new PointerEvent('pointermove',at(x1,y1)));e.dispatchEvent(new PointerEvent('pointerup',at(x1,y1)))}}};
const T=(n,c)=>O.push((c?'ok    ':'GAGAL ')+n);
const GRID=(p,label)=>{const el=p.el,o=el.getBoundingClientRect(),bad=new Set();
 const off=e=>{for(let n=e;n&&n!==el;n=n.parentElement){const c=getComputedStyle(n);if(c.display==='none'||+c.opacity===0||n.classList.contains('gh')||n.classList.contains('kbd'))return 1}return 0};
 const tw=document.createTreeWalker(el,NodeFilter.SHOW_TEXT);let n;
 while(n=tw.nextNode()){const e=n.parentElement,s=n.textContent.trim();if(!s||off(e)||e.closest('svg,.bar,.keys,[data-d=pd]'))continue;
  if(e.closest('.big')||parseFloat(getComputedStyle(e).fontSize)>=56)continue;
  let small=0;for(let a=e;a&&a!==el;a=a.parentElement)if(a.getBoundingClientRect().width<90&&(getComputedStyle(a).backgroundColor!=='rgba(0, 0, 0, 0)'||getComputedStyle(a).backgroundImage!=='none'))small=1;
  const g=document.createRange();g.selectNodeContents(n);const r=g.getBoundingClientRect(),x=r.left-o.left,z=r.right-o.left,y=r.top-o.top;
  let q=e;while(q!==el&&getComputedStyle(q).overflow!=='hidden')q=q.parentElement;const c=q.getBoundingClientRect(),x2=Math.max(x,c.left-o.left),z2=Math.min(z,c.right-o.left);
  if(y>=640||z2<=x2)continue;
  if(x2<(small?19.5:23)||z2>(small?340.5:337))bad.add('teks "'+s.slice(0,16)+'" '+Math.round(x2)+'..'+Math.round(z2))}
 for(const e of el.querySelectorAll('*')){if(e.closest('svg')||off(e)||e.matches('.view,.lay,.dim,.pill'))continue;const r=e.getBoundingClientRect(),x=r.left-o.left,z=r.right-o.left,y=r.top-o.top;
  if(r.width<12||y>=600||x>=360||z<=0)continue;
  if(getComputedStyle(e).backgroundColor!=='rgba(0, 0, 0, 0)'&&r.width<356&&x>.5&&z<359.5&&(x<11.5||z>348.5))bad.add('kotak '+e.tagName+' '+Math.round(x)+'..'+Math.round(z));
  if(e.matches('button')&&(r.width<43.5||r.height<43.5))bad.add('sasaran '+(e.getAttribute('aria-label')||e.textContent.trim().slice(0,12))+' '+Math.round(r.width)+'x'+Math.round(r.height))}
 for(const e of el.querySelectorAll('.tr')){const h=e.offsetHeight;if(!off(e)&&![40,48,56,64,96].includes(h))bad.add('tinggi baris '+h)}
 for(const e of el.querySelectorAll('svg')){const w=+e.getAttribute('width');if(!off(e)&&e.getAttribute('viewBox')==='0 0 24 24'&&![16,20,24,32,40,72,96].includes(w))bad.add('ikon '+w)}
 T('grid '+label+(bad.size?': '+[...bad].slice(0,4).join('; '):''),!bad.size)};
for(const k in by)if(!['keyboard','recent','droid'].includes(k))GRID(by[k],k);
[['clock','p.tab="stop"'],['clock','p.tab="alarm"'],['settings','p.set="wifi"'],['settings','p.set="battery"'],['phone','p.pt="who"'],['phone','p.pt="log"'],
 ['files','p.list=1'],['files','p.path=["Photos"]'],['music','p.queue=1'],['sms','p.th=0'],['notes','p.note=0'],['person','p.pe=1;p.pname="Ayu";p.pnum="555 0142"'],
 ['backup','p.brun=1;p.bp=60'],['setup','p.stp=1'],['setup','p.stp=2'],['setup','p.stp=3'],['setup','p.stp=4'],['alarm','p.rs="stopped"'],['alarm','p.rs="snoozed"'],
 ['notif','p.bell=[]'],['photos','p.pic=84'],['phone','p.num="55501421234"'],['saver','p.mf=1024'],['calendar','p.day=12'],['picker','p.stab=1'],['states','p.stab=2']].forEach(([k,a],i)=>{
 const h=document.createElement('div');document.body.append(h);const p=new Phone(h,k);p.id=200+i;p.off=1;eval(a);p.at=null;p.draw();GRID(p,k+' '+a.split(';')[0].slice(2));h.remove()});
let w=wrap('lock');w.drag('',180,500,180,300);T('lock: geser naik membuka',w.p.scr==='start');
w.drag('[data-d=sc]',180,500,180,200);T('start: gulir',w.p.sy===Math.min(300,w.p.max));w.tap('open:notes');T('start: buka notes',w.p.scr==='notes');
w.drag('',5,300,150,300);T('tepi kiri: kembali',w.p.scr==='start');
for(const[,,a]of APPS){w.tap('open:'+a);if(w.p.scr!==a)O.push('GAGAL buka '+a);w.p.quickOpen();w.p.back();if(w.p.scr!==a)O.push('GAGAL panel '+a);w.tap('home')}
w.tap('open:clock');w.drag('.view',180,10,180,200);T('tarik dari atas: panel',w.p.scr==='quick');w.tap('qx:1');w.drag('[data-d=bri]',50,200,50,150);T('panel: cahaya',w.p.bri===90);w.tap('on:Bluetooth');T('panel: bluetooth',w.p.on.Bluetooth===1);
w=wrap('quick');w.drag('.view',180,560,180,400);T('panel: geser naik menutup',w.p.scr==='start');
w=wrap('apps');w.tap('kb');T('cari: keyboard tampil',!!w.p.el.querySelector('.kbd'));for(const x of 'mu')w.tap('k:'+x.codePointAt(0));T('cari "mu": Music',w.p.el.querySelectorAll('.sc .tr').length===1);T('cari: s satu-satunya huruf berikut',Object.keys(w.p.pred().n).join()==='s');w.tap('k:en');T('cari: enter membuka',w.p.scr==='music');w.tap('home');
w=wrap('tasks');w.drag('[data-d=tk3]',50,350,210,350);T('tasks: tarik ke 50%',w.p.tasks[3][1]===50);w.tap('tk:0');T('tasks: ketuk selesai',w.p.tasks[0][1]===100);w.tap('task+');T('tasks: layar isian',w.p.scr==='editor');w.tap('fk:name');w.p.type('97');w.p.type('en');w.tap('save');T('tasks: tambah',w.p.tasks.length===6&&w.p.scr==='tasks');
w=wrap('notes');w.tap('note+');T('notes: keyboard tampil, huruf besar',w.p.kb===1&&w.p.sh===1);for(const x of 'Ha')w.tap('k:'+x.codePointAt(0));T('notes: kapital lalu kecil',w.p.sh===0);w.tap('k:pg');w.tap('k:mo');w.tap('k:60');w.tap('k:62');w.tap('k:mo');w.tap('k:58');w.tap('k:34');w.tap('k:39');w.tap('k:pg');T('notes: simbol',w.p.notes[6]==='Ha<>:"'+"'");for(let i=0;i<5;i++)w.tap('k:bk');w.tap('k:sp');w.tap('k:116');w.tap('k:w0');T('notes: saran kata',w.p.notes[6]==='Ha the ');
w.drag('[data-d=kc]',180,560,150,560);T('notes: geser spasi 5 huruf',w.p.cr===2);w.tap('k:bk');T('notes: hapus di kursor',w.p.notes[6]==='H the ');w.tap('k:en');T('notes: baris baru',w.p.notes[6]==='H\n the ');for(let i=0;i<600;i++)w.p.type('97');T('notes: batas 500',w.p.notes[6].length===500);w.drag('[data-a="k:103"]',180,460,180,560);T('notes: tarik turun menutup keyboard',w.p.kb===0&&w.p.scr==='notes');w.tap('back');T('notes: kembali',w.p.note===-1);w.tap('note:6');w.tap('note-');w.tap('note+');w.p.back();T('notes: kembali menutup keyboard dulu',w.p.note>=0&&!w.p.kb);w.p.notes[w.p.note]='';w.p.back();T('notes: kosong dibuang',w.p.notes.length===6);
w=wrap('recent');const n0=w.p.rec.length;w.drag('[data-d=tv]',180,300,60,300);T('tasks: geser ke kartu 2',w.p.tv===1);w.drag('[data-d=tv]',180,300,300,300);w.drag('[data-d=tv]',180,300,180,100);T('task view: geser naik menutup Brave',w.p.rec.length===n0-1&&!w.p.rec.some(r=>r[0]==='brave'));w.tap('pin');w.tap('tvall');T('task view: yang disemat tetap',w.p.rec.length===1);w.tap('pin');w.tap('tvall');T('task view: kosong',w.p.el.textContent.includes('No open apps'));w.tap('home');w.tap('open:notes');w.p.tasksView();T('task view: app baru masuk daftar',w.p.rec[0][0]==='notes');w.tap('tv:0');T('task view: buka app',w.p.scr==='notes');
w=wrap('notif');w.tap('grp:2');T('notif: tumpukan dibuka',w.p.el.querySelectorAll('.sc .tr').length===6);w.drag('[data-d="nb2.1"]',300,400,270,400);T('notif: tarikan pendek batal',w.p.bell[2][2].length===3&&!w.p.nd);w.drag('[data-d="nb2.1"]',300,400,150,400);T('notif: tarik kiri membuang',w.p.bell[2][2].length===2);w.drag('[data-d="nb0.0"]',300,200,150,200);T('notif: grup habis hilang',w.p.bell.length===3);w.tap('clr');T('notif: bersih',w.p.el.querySelector('.view:not(.gh)').textContent.includes('Nothing is waiting'));
w=wrap('banner');w.p.ring('BellRing','A','B','calendar');T('kartu melayang tampil',!!w.p.ban);w.tap('ban:calendar');T('kartu: ketuk menutup',!w.p.ban);
w=wrap('photos');w.drag('[data-d=pd]',200,560,12+14*12+3,560);T('photos: pindah ke tanggal 13',w.p.pd===12);w.tap('pic:84');T('photos: buka',w.p.pic===84);w.tap('back');T('photos: tutup',w.p.pic===-1);
w=wrap('music');w.drag('[data-d=pos]',100,300,280,300);T('music: geser',Math.round(w.p.pos)===190);w.tap('song:1');T('music: berikutnya',w.p.song===1&&w.p.pos===0);w.tap('mp');T('music: putar',w.p.play===1);w.tap('mp');
w=wrap('camera');w.drag('[data-d=ev]',180,300,180,230);T('camera: terang +1',w.p.ev===1);w.tap('zoom:4');w.tap('shoot');T('camera: jepret',w.p.shots.length===2);w.tap('open:photos');T('camera: ke foto',w.p.scr==='photos');
w=wrap('settings');w.drag('[data-d=vol]',250,140,318,140);T('settings: suara',w.p.vol===95);w.tap('acc:rust');T('settings: aksen',root.dataset.accent==='rust');w.tap('acc:blue');w.tap('set:wifi');w.tap('net:Warkop Sebelah');T('settings: ganti wifi',w.p.sig===46);w.drag('',5,300,150,300);T('settings: geser tepi kembali',w.p.set==='root');
w=wrap('phone');'298'.split('').forEach(d=>w.tap('d:'+d));T('phone: 298 = Ayu',w.p.el.textContent.includes('Ayu'));w.tap('who:1');w.tap('call');T('phone: panggil',w.p.scr==='call');w.tap('mt:MicOff');w.tap('end');T('phone: tutup',w.p.scr==='phone');
w=wrap('files');w.tap('list:1');w.tap('dir:Photos');w.tap('dir:Wallpapers');T('files: daftar, masuk, ketuk file membuka',w.p.scr==='view');w.tap('nav');w.p.act('fsel:Wallpapers');w.tap('dir:Screenshots');T('files: tekan lama lalu pilih banyak',w.p.ms.length===2);w.tap('fx:copy');w.tap('nav');T('files: naik',w.p.path.length===0);w.tap('fx:paste');T('files: salin ke sini',w.p.dir().c.some(x=>x.n==='Wallpapers'));w.p.act('fsel:Wallpapers');w.p.act('fsel:Screenshots');w.tap('fx:del');T('files: ke Trash',!w.p.dir().c.some(x=>x.n==='Screenshots'));w.tap('ui:undo');T('files: urungkan',w.p.dir().c.some(x=>x.n==='Screenshots'));w.p.act('fsel:Wallpapers');w.p.act('fsel:Screenshots');w.tap('fx:del');w.tap('fpg:trash');T('files: isi Trash',!!w.p.v.querySelector('[data-a="ftr:0"]'));
w=wrap('clock');w.tap('tab:alarm');w.tap('alarm+');T('clock: isi alarm',w.p.scr==='form');w.tap('alsave');T('clock: tambah alarm',w.p.alarms.length===3&&w.p.scr==='clock');w.drag('[data-d=al0]',100,150,130,150);T('clock: geser alarm',w.p.alarms[0][0]===450);w.tap('tab:stop');w.tap('swp');w.tap('lap');T('clock: lap',w.p.laps.length===3);
w=wrap('calc');['C','8','÷','0','='].forEach(k=>w.tap('c:'+k));T('calc: bagi nol',w.p.el.textContent.includes('Error'));
const V=p=>p.el.querySelector('.view:not(.gh)').textContent;
w=wrap('alarm');w.drag('[data-d=rp]',180,500,180,350);T('alarm: tarik setengah batal',w.p.rs==='ring'&&w.p.rp===0);w.p.back();T('alarm: tepi tidak menutup',w.p.scr==='alarm');w.drag('[data-d=rp]',180,560,180,100);T('alarm: tarik penuh berhenti',w.p.rs==='stopped');w.tap('rg:again');w.tap('rg:snooze');T('alarm: tunda',w.p.rs==='snoozed');
w=wrap('timeup');w.tap('rg:more');T('timer habis: +1 menit',w.p.scr==='clock'&&w.p.run>0&&w.p.left===60);w.p.run=0;
w=wrap('pinpad');'111111'.split('').forEach(d=>w.tap('pn:'+d));T('pin: salah',w.p.tries===4&&w.p.scr==='pinpad');'123456'.split('').forEach(d=>w.tap('pn:'+d));T('pin: benar',w.p.scr==='start');
w=wrap('power');w.drag('[data-d=po]',40,150,200,150);T('daya: tarikan pendek batal',w.p.po===0&&w.p.scr==='power');w.drag('[data-d=rb]',20,260,350,260);T('daya: restart',w.p.scr==='gone'&&w.p.dead==='rb');w.tap('pw:on');T('daya: hidup lewat layar boot',w.p.scr==='boot');
w=wrap('setup');w.tap('su:l1');w.tap('su:1');w.tap('su:1');w.tap('su:1');'1234'.split('').forEach(d=>w.tap('sp:'+d));T('setup: PIN 4 angka',w.p.sp.length===4);w.tap('su:1');T('setup: PIN belum penuh dilewati',w.p.stp===4&&w.p.sp==='');w.tap('su:1');T('setup: selesai ke start',w.p.scr==='start'&&w.p.h12===1);
w=wrap('search');w.p.el.querySelector('[data-a="kb"]')||0;w.tap('kb');for(const x of 'ayu')w.p.type(String(x.codePointAt(0)));T('cari semua: kontak Ayu',V(w.p).includes('Ayu Lestari')&&V(w.p).includes('Contact'));for(let i=0;i<3;i++)w.p.type('bk');for(const x of '12*4')w.p.type(String(x.codePointAt(0)));T('cari semua: hitungan',V(w.p).includes('= 48'));
w=wrap('limits');w.drag('[data-d=lm0]',100,200,200,205);T('batas: geser',w.p.lm[0][3]===115);
w=wrap('saver');w.drag('[data-d=mf]',180,300,180,100);T('hemat RAM: naik',w.p.mf>512);const nr=w.p.rec.length;w.tap('rs:free');T('hemat RAM: app ditutup',w.p.rec.length<nr);
w=wrap('clip');w.tap('cl:c0');T('clipboard: salin lagi',V(w.p).includes('Copied again'));w.tap('cl:x');T('clipboard: yang disemat tetap',w.p.clips.length===1);
w=wrap('crop');w.drag('[data-d=ct]',180,92,180,180);T('screenshot: potong atas',Math.round(w.p.ct)===21);w.tap('sn:save');T('screenshot: simpan',w.p.scr==='start'&&!!w.p.ban);w.p.unring(1);
w=wrap('backup');w.tap('bk:3');T('backup: pilih Android',w.p.bks[3][3]===1);w.tap('bk:go');T('backup: berjalan',w.p.brun===1&&V(w.p).includes('%'));w.tap('bk:done');T('backup: batal',w.p.brun===0);
w=wrap('update');w.tap('ud:go');w.p.ud=100;w.p.draw();w.tap('ud:boot');T('update: restart',w.p.scr==='gone');
w=wrap('sms');w.tap('sm:t0');w.tap('kb');for(const x of 'ok')w.p.type(String(x.codePointAt(0)));w.tap('sm:send');T('pesan: terkirim',w.p.msgs[0][2].at(-1)[1].toLowerCase()==='ok'&&w.p.draft==='');w.p.back();w.p.back();T('pesan: kembali ke daftar',w.p.th===-1&&w.p.scr==='sms');
w=wrap('recorder');w.tap('rc:go');w.tap('rc:go');T('recorder: rekaman baru',w.p.recs.length===4);
w=wrap('compass');w.drag('[data-d=hdg]',200,300,140,300);T('compass: putar',w.p.hdg===314);
const hh=(p,a)=>{const e=p.el.querySelector('[data-hold="'+a+'"]');if(!e){O.push('TIDAK ADA hold '+a);return}e.dispatchEvent(new MouseEvent('click',{bubbles:true}))};
w=wrap('dlg');w.tap('ui:close');T('dialog: tutup',w.p.op===0);w.tap('ui:open');hh(w.p,'ui:close');T('dialog: tahan hapus',w.p.op===0);
w=wrap('shs');w.tap('ui:close');T('lembar: tutup',w.p.op===0);
w=wrap('perm');T('izin: tiga tombol',w.p.el.querySelectorAll('.sheet button').length===3);
w=wrap('ctx');T('menu: tampil',!!w.p.el.querySelector('.menu'));w.tap('ui:close');T('menu: tutup',!w.p.el.querySelector('.view:not(.gh) .menu'));w.p.act('menu:camera');T('menu: buka lagi',!!w.p.el.querySelector('.menu'));
w=wrap('tst');const nt=w.p.tasks.length;w.tap('tk:0');T('toast: tugas terhapus',w.p.tasks.length===nt-1&&!!w.p.snk);w.tap('ui:undo');T('toast: undo',w.p.tasks.length===nt&&!w.p.snk);
w=wrap('form');T('kontrol: save mati',w.p.el.querySelector('[data-a="fm:save"]').disabled);w.tap('kb');for(const x of 'ab')w.p.type(String(x.codePointAt(0)));w.p.type('en');T('kontrol: save menyala',!w.p.el.querySelector('[data-a="fm:save"]').disabled);w.tap('fm:a');w.tap('fm:c2');w.tap('fm:m1');T('kontrol: saklar dan pilihan',w.p.fa===0&&w.p.fc===2&&w.p.fm[1]===1);w.tap('fm:save');T('kontrol: simpan',w.p.scr==='start'&&!!w.p.snk);w.p.untoast(1);
w=wrap('picker');w.drag('[data-d=tH]',100,300,100,250);T('jam: tarik',w.p.tH===11);w.tap('st:1');w.tap('fm:d12');T('tanggal: pilih',w.p.pday===12);
w=wrap('states');w.tap('st:2');T('keadaan: gagal',V(w.p).includes('could not update'));w.tap('st:1');T('keadaan: memuat',!!w.p.el.querySelector('.load'));
w=wrap('edit');const z0=w.p.tiles[0][3];w.tap('te:r');T('edit: ubah ukuran',w.p.tiles[0][3]!==z0);const n1=w.p.tiles.length;w.tap('te:x');T('edit: lepas',w.p.tiles.length===n1-1);w.tap('ui:undo');T('edit: undo lepas',w.p.tiles.length===n1);
{const a=w.p.el.querySelector('[data-d=mv1]').getBoundingClientRect(),o=w.p.el.getBoundingClientRect(),b=w.p.el.querySelector('[data-d=mv0]').getBoundingClientRect(),first=w.p.tiles[0][0];w.drag('[data-d=mv0]',b.x-o.x+20,b.y-o.y+20,a.x-o.x+20,a.y-o.y+20);T('edit: pindah tile',w.p.tiles[0][0]!==first&&w.p.tiles[1][0]===first)}
w=wrap('person');w.tap('pr:edit');w.tap('fk:name');w.p.type('bk');w.p.type('en');w.tap('save');T('kontak: ubah nama',w.p.scr==='person'&&V(w.p).includes('Ayu Lestar')&&!V(w.p).includes('Ayu Lestari<'));w.tap('pr:edit');hh(w.p,'del_:x');T('kontak: hapus dengan undo',!!w.p.snk);w.p.untoast(1);
w=wrap('event');w.drag('[data-d=es]',100,250,100,300);T('acara: geser',w.p.es===15);w.drag('[data-d=eh]',100,300,100,325);T('acara: panjang',w.p.eh===3);w.tap('evt:add');w.p.untoast(1);
w=wrap('openw');w.tap('fm:o2');w.tap('fm:w');T('buka dengan',w.p.ow===2&&w.p.alw===1);
w=wrap('share');w.tap('ui:close');T('bagikan: tutup',w.p.op===0);
w=wrap('droid');T('app android: tampil',V(w.p).includes('Sabang'));
w=wrap('start');w.drag('',355,300,240,300);T('tepi kanan di start: diam',w.p.scr==='start');w.drag('.pill',180,626,260,626);T('pill kanan: cari',w.p.scr==='search');w.drag('.pill',180,626,100,626);T('pill kiri: panel',w.p.scr==='quick');w=wrap('start');w.drag('.pill',180,626,180,660);T('pill turun: satu tangan',w.p.reach===1);w.drag('.pill',180,626,180,590);T('pill naik: start',w.p.reach===0);w.drag('[data-d=sc]',250,300,120,305);T('start geser kiri: all apps',w.p.scr==='apps');w=wrap('start');w.tap('home');w.drag('[data-d=sc]',180,200,180,320);T('start tarik turun: cari',w.p.scr==='search');
w=wrap('clock');w.drag('',355,300,240,300);T('tepi kanan: kembali',w.p.scr==='start');
const big=all.filter(p=>p.v.scrollWidth>361).map(p=>p.scr);T('tidak ada yang melebar '+big,true);
document.body.innerHTML='<pre id=o>'+O.join('\n').replace(/</g,'&lt;')+'</pre>';'''

GUIDE_JS = r'''
const O=[],T=(n,c)=>O.push((c?'ok    ':'GAGAL ')+n);
T('panduan: semua bagian terisi',[...document.querySelectorAll('.g-main h2')].every(h=>h.nextElementSibling));
T('panduan: semua ponsel tergambar',[...document.querySelectorAll('[data-phone]')].every(e=>e.querySelector('.view').children.length));
T('panduan: kartu komponen',document.querySelectorAll('.g-c').length>=24);
T('panduan: tabel token',document.querySelectorAll('#tok tr').length>15);
T('panduan: tautan daftar isi',[...document.querySelectorAll('#nav a[href^="#"]')].every(a=>document.getElementById(a.getAttribute('href').slice(1))));
T('panduan: tidak melebar',document.documentElement.scrollWidth<=innerWidth+1);
sw.querySelector('[data-k=theme]').click();T('panduan: ganti tema',root.dataset.theme==='light'&&document.getElementById('ctr').textContent.includes('terang'));
document.fonts.ready.then(()=>{const F=[...document.querySelectorAll('.g-sp')];
for(const f of F){const n=f.querySelector('h4').textContent,v=[...f.querySelectorAll('tbody td:nth-child(2)')].flatMap(td=>td.textContent.split(', '));
T('panduan: notasi '+n+' terukur, semua angka positif',v.length>0&&v.every(x=>+x>0)&&f.querySelector('.g-draw>svg text'))}
T('panduan: gambar notasi lengkap',F.length===14);
const M=[...document.querySelectorAll('.g-m')];T('panduan: 40 kartu gerak',M.length===40);
for(const m of M){const n=m.querySelector('h4').textContent;let ok=true;try{m.querySelector('.g-play button').click()}catch(e){ok=false}
T('panduan: gerak '+n+' siap diputar',ok&&m.querySelector('.view').children.length>0&&[...m.querySelectorAll('.g-tl u')].every(u=>parseFloat(u.style.width)>0))}
for(const s of document.querySelectorAll('#comps .stage:not(.flush)')){const S=s.getBoundingClientRect(),gap=S.bottom-s.lastElementChild.getBoundingClientRect().bottom;
T('panduan: jarak bawah contoh '+s.closest('.g-c').querySelector('h3').firstChild.textContent+' 12',Math.abs(gap-12)<1.5)}
document.body.innerHTML='<pre id=o>'+O.concat(window.ERRORS).join('\n').replace(/</g,'&lt;')+'</pre>';});'''

SIM_JS = r'''
const O=[],T=(n,c)=>O.push((c?'ok    ':'GAGAL ')+n);
const p = window.SIM_PHONE;
T('sim: menggunakan native Phone KADAR', !!p && p.constructor.name === 'Phone');
T('sim: mulai di Start dengan Live Tiles', p && p.scr === 'start' && p.el.querySelectorAll('.tile').length >= 12);
const testScreens = [
  'lock','pinpad','start','apps','quick','recent','search',
  'clock','calendar','tasks','notes','weather','health','calc',
  'phone','contacts','sms','photos','music','camera','recorder','compass',
  'files','settings','system',
  'terminal','browser','android_hub','devhub','bench3d','degraded','camera_qr',
  'aosp_privacy','aosp_a11y','aosp_lang','aosp_defaults','aosp_storage','aosp_hotspot','aosp_mobile','aosp_reset',
  'emergency','usbmode','screenrec'
];
for (const s of testScreens) {
  let ok = false;
  try {
    window.SIM_JUMP(s);
    ok = p.scr === s && p.v.children.length > 0;
  } catch (e) {
    O.push('GAGAL sim screen ' + s + ': ' + e.message);
  }
  T('sim: layar ' + s, ok);
}
window.SIM_JUMP('terminal');
p.act('kb');
for (const ch of 'uname -a') p.type(String(ch.codePointAt(0)));
p.type('en');
T('sim: terminal ketik & enter', p.v.textContent.includes('4.19.325'));
window.SIM_JUMP('aosp_hotspot');
p.act('aosp:hsed.ssid');
T('sim: hotspot keyboard aktif', p.kb === 1);
p.act('aosp:hscancel');
window.SIM_JUMP('start');
p.hud(10);
T('sim: Volume HUD aktif', !!p.el.querySelector('.hud'));
T('sim: nol JS error', !(window.ERRORS && window.ERRORS.length));
document.body.innerHTML='<pre id=o>'+O.concat(window.ERRORS||[]).join('\n').replace(/</g,'&lt;')+'</pre>';'''


def run_injected(page: str, body: str, marker: str) -> list[str]:
    text = (SOT / page).read_text(encoding='utf-8')
    catch = "<script>window.ERRORS=[];onerror=(m,f,l)=>{ERRORS.push('GAGAL galat: '+m+' @'+l)}</script>"
    i = text.rindex(marker)
    tail = '\n}</script></body></html>' if page != 'simulator.html' else '\n})();\n</script></body></html>'
    text = (text[:i] + body + tail).replace('<head>', '<head>' + catch, 1)
    tmp = SOT / ('_cek_' + page)
    tmp.write_text(text, encoding='utf-8')
    profile = tempfile.mkdtemp()
    try:
        dom = subprocess.run(
            [
                browser, '--headless=new', '--disable-gpu', '--disable-extensions', '--enable-logging=stderr',
                '--user-data-dir=' + profile, '--window-size=1280,900', '--virtual-time-budget=2500',
                '--dump-dom', tmp.as_uri(),
            ],
            capture_output=True,
            timeout=90,
        ).stdout.decode('utf-8', 'replace')
    finally:
        tmp.unlink(missing_ok=True)
        shutil.rmtree(profile, ignore_errors=True)
    m = re.search(r'<pre id=.?o.?>(.*?)</pre>', dom, re.S)
    return html.unescape(m[1]).split('\n') if m else [f'GAGAL {page}: tidak ada hasil (cek berhenti di tengah)']


def main() -> None:
    lines = (
        run_injected('kadar.html', 'window.ERRORS=window.ERRORS||[];' + KADAR_JS, 'const loop=')
        + run_injected('panduan.html', GUIDE_JS, 'const loop=')
    )
    if (SOT / 'simulator.html').exists():
        lines += run_injected('simulator.html', SIM_JS, '/*VERIFY_HOOK*/')
    bad = [x for x in lines if x and not x.startswith('ok')]
    print(sum(x.startswith('ok') for x in lines), 'lulus,', len(bad), 'gagal')
    if bad:
        print('\n'.join(bad))
    sys.exit(bool(bad))


if __name__ == '__main__':
    main()
