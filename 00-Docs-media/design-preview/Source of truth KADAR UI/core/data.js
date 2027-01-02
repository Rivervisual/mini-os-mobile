/* KADAR Core — Helpers & Sample Data (Source of Truth) */
const ico=(n,s=24)=>{const[b,d,f]=IC[n];return`<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${b}${d}${f}</svg>`};
const mix=n=>`color-mix(in srgb,var(--acc) ${n}%,var(--base))`;
const tint=n=>`background:${mix(n)};color:var(${n>90?'--on':n>70?'--t82':n>52?'--t58':'--fg'})`;
const p2=n=>String(Math.floor(n)).padStart(2,'0'), cl=(v,a,b)=>Math.min(b,Math.max(a,v));
const KEEP=matchMedia('(prefers-reduced-motion:reduce)').matches;

/* ---- data contoh ---- */
const PEOPLE=[['Ibu','555 0101',9,1],['Ayu Lestari','555 0142',7,1],['Budi Santoso','555 0177',5],['Citra','555 0119',4],['Dimas','555 0163',3],['Eka Putri','555 0128',3],['Fajar','555 0190',2],['Gita','555 0155',2]];
const CALLS=[['Ibu','PhoneIncoming','12 min',12],['Budi Santoso','PhoneOutgoing','4 min',4],['Ayu Lestari','PhoneMissed','Missed',0],['Ibu','PhoneOutgoing','21 min',21],['Dimas','PhoneIncoming','2 min',2]];
const D=(n,i,...c)=>({n,i,c,s:c.reduce((a,x)=>a+x.s,0)}),F=(n,i,s)=>({n,i,s});
const DISK=D('Storage','Drive',
 D('Android','Android',D('Brave','Globe',F('Cache','File',410),F('App','File',290)),D('Aurora Store','Store',F('Downloads','FileZip',240),F('App','File',60)),F('System image','File',980)),
 D('Photos','Photos',D('Camera','Camera',F('IMG_0412','FileImage',9),F('IMG_0411','FileImage',7),F('IMG_0398','FileImage',6),F('IMG_0377','FileImage',4),F('Older','Folder',260)),F('Wallpapers','FileImage',48),F('Screenshots','FileImage',96)),
 D('Videos','Video',F('Pantai.mp4','FileVideo',380),F('Ulang tahun.mp4','FileVideo',210)),
 D('Music','Media',F('Rekaman.ogg','FileAudio',90),F('Lagu.mp3','FileAudio',12)),
 D('Documents','FileText',F('Skripsi.pdf','FilePdf',38),F('Nota.txt','FileText',4),F('Backup.zip','FileZip',84)));
const TRASH=[];
const size=s=>s>=1000?(s/1000).toFixed(1)+' GB':s+' MB';
const TEMP=[24,24,23,23,23,24,25,27,29,30,31,32,33,33,32,31,30,28,27,26,26,25,25,24],RAIN=[0,0,0,0,0,0,0,0,0,0,0,0,0,20,55,80,70,30,10,0,0,0,0,0];
const SKY=h=>RAIN[h]>50?['Rain','Rain']:RAIN[h]>5?['Drizzle','Drizzle']:h<6||h>18?['MoonStars','Clear night']:h<10?['CloudSun','Partly cloudy']:['Sun','Sunny'];
const WEEK=[['Fri',24,32],['Sat',23,31],['Sun',24,33],['Mon',25,34]];
const EV={3:[[9,2,'Sprint review']],8:[[13,1,'Dentist']],10:[[8,3,'Workshop'],[14,3,'Workshop']],15:[[10,1,'Call with Ayu']],17:[[9,4,'Site visit']],22:[[9,2,'Planning'],[13,2,'Design'],[16,2,'Review']],24:[[9,1.5,'Stand-up and mail'],[13,2,'Flash test on phone'],[19,2,'Dinner with Ibu']],25:[[8,8,'Family day']],29:[[10,2,'Year review']],31:[[20,4,'New Year’s Eve']]};
const MEM=[['Android','Android apps',62],['Layers','System',17],['LayoutGrid','Mini OS',2],['Sync','Cache',19],['Memory','Free',28]];
const T9={2:'abc',3:'def',4:'ghi',5:'jkl',6:'mno',7:'pqrs',8:'tuv',9:'wxyz'};

const APPS=[['Calculator','Calculator','calc',4],['Calendar','Calendar','calendar',11],['Camera','Camera','camera',7],['Clock','Clock','clock',6],['Contacts','Users','contacts',2],['Files','Files','files',9],['Memory','Memory','system',2],['Music','Media','music',38],['Notes','Notes','notes',16],['Phone','Phone','phone',41],['Photos','Photos','photos',23],['Settings','Settings','settings',5],['Tasks','Tasks','tasks',8],['Water','Water','health',1],['Weather','Weather','weather',3]];
const NOTES=['Ideas for the phone\nEvery app should be one tool, not a form. Fill means amount. The tile and the app are the same picture at two sizes. Try the timer first, it is the simplest and shows right away whether it feels smooth.','Groceries\nRice, eggs, chili, coffee, dish soap, two lemons','Wi-Fi at the office\nAsk Budi for the new one','Trip to Sabang\nFerry leaves 08:00. Bring snorkel, sunscreen, power bank. Book the room before Friday.','Gift for Ibu\nThe blue scarf','Book list\nLaskar Pelangi, Bumi Manusia'];
const TASKS=[['Port the timer to Rust',60],['Test gestures on the phone',30],['Back up the kernel source',100],['Buy a USB cable',0],['Write the design system',80]];
const SONGS=[['Pagi di Ulee Lheue','Kamar Belakang',214],['Hujan Jam Tiga','Kamar Belakang',187],['Lampu Dermaga','Teras Utara',256],['Pulang','Teras Utara',142]];
const NET=[['Rumah',88],['Rumah 5G',71],['Warkop Sebelah',46],['IndoTetangga',33],['Printer kantor',14]];
const SHOTS=[0,2,5,0,0,3,1,0,4,2,0,0,6,1,3,0,0,2,0,5,1,4,7,3];
// App terbuka: [layar, nama, ikon, MB]. 0 = app bawaan, menumpang di proses Mini OS.
const RECENT=[['brave','Brave','Globe',618],['weather','Weather','Weather',0],['aurora','Aurora Store','Store',214],['clock','Clock','Clock',0],['files','Files','Files',0]];
// Notifikasi per app: [judul, isi, umur menit, tujuan].
const BELL=()=>[['Phone','Phone',[['Ayu Lestari','Missed call, rang for 20 seconds',44,'open:phone']]],['Tasks','Tasks',[['Test gestures on the phone','Due today at 17:30',6,'open:tasks']]],['Brave','Globe',[['kernel-4.9-source.zip','Download finished, 184 MB',190,'open:files'],['msm8937-dtsi.zip','Download finished, 3 MB',320,'open:files'],['Alerts blocked','A site asked to send you news',505,'open:brave']]],['Memory','Memory',[['Closed Chess to free 120 MB','It was idle for 40 minutes',610,'open:system']]]];
const WORDS='yang dan di the to and a is aku saya ini itu of for in on you ada ke dari tidak untuk with it bisa sudah besok hari phone we be sama apa kalau mau time timer first test beli bawa jam makan rumah kerja have not this that will can Ibu Ayu Budi kopi coffee rice water telur cabai minum pulang pergi nanti lagi juga baru buat telepon kirim foto ferry book buku back boot battery bagus malam pagi siang sore terima kasih tolong lupa ingat jangan sekarang kapan mana siapa kenapa karena tapi atau dengan semua satu dua tiga read write screen simple smooth snorkel sunscreen Sabang pantai laut kernel flash fill feel find open order one only out over please plan power print put quick right room run ready see send set shop small soon start stop take tell thanks then there today tomorrow tool try two under up use very wait want week what when where who why work yes your'.split(' ');
const esc=t=>t.replace(/[&<"]/g,c=>({'&':'&amp;','<':'&lt;','"':'&quot;'})[c]);
const ROWS=[['qwertyuiop','asdfghjkl','zxcvbnm'],['1234567890','@#$_&-+()/','*"\':;!?'],['~`|^=<>%\\','{}[]','.,-_+/?']];
// App Android: [nama, ikon, MB]. Saat belum berjalan, DockDroid butuh waktu.
const ANDROID={brave:['Brave','Globe',618],aurora:['Aurora Store','Store',214]};
const FN={notes:'notes_',tasks:'tasks_',call:'calling'},WP='cubic-bezier(.1,.9,.2,1)';
// Satu sumber untuk semua durasi gerak (ms). Panduan membaca tabel ini.
const MO={into:{ms:240},outof:{ms:200},tileOut:{ms:260,spread:140,hit:160},appIn:{ms:280,delay:230},appOut:{ms:210},tileIn:{ms:300,step:18},lock:{ms:360},quick:{ms:320},tasks:{ms:280},snap:{ms:340},
 page:{ms:150,wait:60},pan:{ms:320},tab:{ms:200},card:{ms:300},search:{ms:300},searchOut:{ms:200},quickOut:{ms:240},rise:{ms:360},lift:{ms:260},mode:{ms:220},dark:{ms:600},
 settle:{ms:220},shift:{ms:260},gone:{ms:180},fill:{ms:240},tilt:{ms:120},menuOut:{ms:140},splash:{ms:1800},boot:{ms:2400},hud:{ms:220},hudShow:{ms:2000},
 close:{ms:260,step:40},reflow:{ms:380},ram:{ms:520},clearRow:{ms:240,step:40},clearFade:{ms:120,delay:140},clearAll:{ms:160},banIn:{ms:320},banShow:{ms:5000},banOut:{ms:200},
 toastIn:{ms:260},toastShow:{ms:5000},toastOut:{ms:200},kb:{ms:300},kbOut:{ms:200},sheet:{ms:300},sheetOut:{ms:200},hold:{ms:800},pin:{ms:260},shutter:{ms:260}};
// Hapus elemen bayangan setelah animasinya selesai, secepat atau selambat apa pun ia diputar.
// Denyut alarm dan petak memuat berulang tanpa akhir, jadi tidak ditunggu.
const after=el=>Promise.all(el.getAnimations({subtree:true}).filter(a=>a.effect.getComputedTiming().endTime!==Infinity).map(a=>a.finished)).then(()=>el.remove(),()=>{});
const wav=(n,k=1)=>[...Array(n)].map((_,i)=>.16+.84*Math.abs(Math.sin(i*.9*k+1)*Math.sin(i*.23+k)*Math.cos(i*.061*k)));
// Foto contoh: bidang datar, tanpa gambar luar.
const scene=n=>{const R=k=>{const v=Math.sin(n*127.1+k*311.7)*43758.5;return v-Math.floor(v)},pal=[['#f6b36b','#f28a5b','#c9525b','#5b2c4f','#2b1a33'],['#bfe3f2','#8cc8e6','#4c9cc4','#2b6e86','#17414f'],['#fbe3b5','#f3c77e','#7ba05b','#4a7443','#28482f'],['#27305c','#3a4480','#5a5a9c','#1a2145','#0e1330'],['#f7d9d0','#eeb0a4','#d9776c','#8e4350','#4a2536']][n%5],b=(y,h,c)=>`<rect y="${y}" width="200" height="${h}" fill="${c}"/>`,sky=b(0,200,pal[0])+b(48,152,pal[1])+`<circle cx="${40+R(1)*120}" cy="${50+R(2)*26}" r="${14+R(3)*10}" fill="#fff4d8"/>`,hill=(y,a,c,k)=>`<path d="M0 ${y}C40 ${y-a*R(k)} 70 ${y+a*.5} 110 ${y-a*.4}S170 ${y-a*R(k+1)} 200 ${y-a*.2}V200H0Z" fill="${c}"/>`;
 const T=[()=>sky+b(112,88,pal[2])+[0,1,2,3].map(i=>`<rect x="${50+R(i)*60}" y="${122+i*15}" width="${54-i*9}" height="3" rx="1.5" fill="${pal[0]}"/>`).join('')+`<path d="M${60+R(8)*70} 122h34l-7 9h-20z" fill="${pal[4]}"/><path d="M${78+R(8)*70} 119V84l18 35z" fill="#fff4d8"/>`,()=>sky+hill(104,44,pal[2],4)+hill(134,36,pal[3],6)+hill(166,26,pal[4],8),()=>sky+[...Array(9)].map((_,i)=>{const h=44+R(i+9)*84;return`<rect x="${i*23-4}" y="${200-h}" width="21" height="${h}" fill="${pal[3+i%2]}"/>`+[0,1,2].map(j=>R(i*3+j)>.45?`<rect x="${i*23+1}" y="${210-h+j*15}" width="4" height="6" fill="#ffe2a0"/>`:'').join('')}).join(''),()=>sky+b(122,30,pal[2])+`<path d="M0 158C60 140 130 150 200 138V200H0Z" fill="#ecd3a0"/><path d="M138 170C134 130 140 104 152 78" stroke="${pal[4]}" stroke-width="6" fill="none"/><path d="M152 80c-22-14-38-6-44 8 16-6 28-6 44-8-14 6-20 18-18 32 6-14 12-24 18-32 6 6 16 14 18 30 4-18-4-28-18-30 12-6 24-4 34 6-4-18-20-24-34-14z" fill="${pal[4]}"/>`,()=>b(0,200,pal[3])+`<circle cx="100" cy="104" r="72" fill="${pal[4]}"/><circle cx="100" cy="98" r="72" fill="#f4efe6"/><circle cx="100" cy="98" r="50" fill="${pal[1]}"/><circle cx="84" cy="92" r="22" fill="${pal[2]}"/><circle cx="118" cy="84" r="14" fill="#fff4d8"/><circle cx="118" cy="84" r="6" fill="#f2a33a"/><path d="M92 124c14-12 32-12 40-4-8 14-28 16-40 4z" fill="#4a7443"/>`];
 return`<svg viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" width="100%" height="100%" style="position:absolute;inset:0">${T[n%7%5]()}</svg>`};
const FACE=`<svg viewBox="0 0 200 200" preserveAspectRatio="xMidYMid slice" width="100%" height="100%" style="position:absolute;inset:0"><rect width="200" height="200" fill="#cfd9d2"/><rect x="118" width="82" height="96" fill="#e9efe9"/><path d="M52 200c0-42 20-58 48-58s48 16 48 58z" fill="#3b5b6b"/><rect x="88" y="116" width="24" height="36" fill="#c98f6c"/><ellipse cx="100" cy="94" rx="31" ry="38" fill="#dba27d"/><path d="M66 96c-4-46 16-58 36-58s38 12 32 58c-4-22-12-32-20-34-14 6-34 4-40 8-4 6-6 14-8 26z" fill="#2b2320"/><circle cx="88" cy="96" r="3" fill="#2b2320"/><circle cx="112" cy="96" r="3" fill="#2b2320"/><path d="M90 113c6 5 14 5 20 0" stroke="#8c4f3a" stroke-width="3" fill="none" stroke-linecap="round"/></svg>`;

const NOBACK=['start','apps','ctx','edit','lock','quick','notif','recent','boot','setup','pinpad','alarm','timeup','ringing','call','gone','opening','power','volume','droid','keyboard','banner'];
// halaman yang selalu berada di bawah halaman lain
const SUB=['person','form','view','pinset','crop','backup','update','limits','saver','clip'];
// tombol panel: [ikon, nama, aksi]
const QS={Wifi:['Wifi','Wi-Fi','on:Wifi'],Bluetooth:['Bluetooth','Bluetooth','on:Bluetooth'],Flashlight:['Flashlight','Torch','on:Flashlight'],Focus:['Focus','Focus','on:Focus'],RotateLock:['RotateLock','Rotation','on:RotateLock'],Airplane:['Airplane','Flight','on:Airplane'],BatterySaver:['BatterySaver','Saver','on:BatterySaver'],Settings:['Settings','Settings','open:settings'],Screenshot:['Scan','Screenshot','open:crop'],Timer:['Timer','Timer','open:clock'],Lock:['Lock','Lock','open:lock'],Calculator:['Calculator','Calculator','open:calc']};

const HOME_SCR=['start','apps','lock','quick','recent','search','droid'];
const CITIES=['Banda Aceh','Sabang','Lhokseumawe','Medan','Jakarta'];
const BT=[['Headphones','Headphones','TWS Ayu',1],['Speaker','Speaker','Speaker teras',0],['Keyboard','Keyboard','Keyboard kantor',0]];
const num=s=>s.replace(/\s/g,'');
// [ikon, nama, tujuan, kata kunci]
const SETS=[['Sun','Brightness','set:display','screen light kecerahan'],['Moon','Dark theme','set:display','light tema'],['Sun','Accent colour','set:display','warna'],['Volume','Volume','set:sound','loud suara'],['Volume','Vibrate','set:sound','getar'],['Volume','Ringtone','set:sound','nada dering'],['Clock','Alarm sound','set:sound',''],['Wifi','Wi-Fi','set:wifi','network internet password jaringan'],['Bluetooth','Bluetooth','set:bt','headphones speaker pair'],['Bell','Notifications','set:notif','focus quiet hours'],['Shield','Lock and PIN','set:lock','password security kunci'],['Key','Change PIN','set:lock',''],['Hand','Gestures','set:gestures','back start home'],['Clock','Date and time','set:date','time zone jam 24-hour'],['Android','Android apps','set:android','dockdroid brave aurora'],['Battery','Battery','set:battery','charge power baterai'],['Drive','Storage','open:files','space memory card'],['Memory','Memory','open:system','ram'],['Timer','Screen time','open:limits','limit'],['Memory','Keep memory free','open:saver','saver'],['Clipboard','Clipboard','open:clip','copy paste'],['Update','System update','open:update','version upgrade'],['CloudUpload','Backup','open:backup','restore microsd'],['Power','Power','open:power','restart off shutdown screenshot'],['Info','About','set:about','version']];
