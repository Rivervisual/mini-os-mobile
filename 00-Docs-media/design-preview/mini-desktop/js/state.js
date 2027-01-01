/* ===== State ===== */
const S={
  theme:'dark',accent:'blue',conn:'usb',bri:72,vol:58,
  qs:{Wifi:1,Bluetooth:0,Flashlight:0,Focus:0,RotateLock:1,Airplane:0,BatterySaver:0},
  opt:{snap:1,dd:1,gesture:1},
  path:[],fview:'blocks',drill:false,
  memCat:-1,
  tasks:[
    ['Port timer ke Rust',60],
    ['Uji gestur di Redmi 3S',30],
    ['Cadangkan kernel 4.19',100],
    ['Rancang mini-desktopd',45],
    ['Tulis panduan desain',80],
  ],
  hr:15,song:0,pos:83,play:0,
  notes:[
    'Ide Mini Desktop\nSetiap app tetap satu alat khas Kadar, dengan ruang kerja desktop yang rapat dan nyaman dipakai mouse.\n\nDi mode Hybrid, UI desktop dirender langsung di browser (0% beban GPU HP). Hanya window DockDroid yang men-stream frame.',
    'Belanja\nKabel USB data, beras, kopi, cabai, lemon.',
    'Catatan kernel mi8937\nUSB RNDIS aktif di 192.168.7.2.\nSelalu cek baterai sebelum flash boot.'
  ],
  noteIdx:0,
  term:[
    {t:'Mini OS Shell — ketik "help" (panah ↑/↓ riwayat)',c:'ter'},
    {t:'$ status',c:'hi'},
    {t:'land (mi8937) · kernel 4.19 · RAM 1.4/2.8 GB · GPU: 0 LAMBAT · DockDroid: siap',c:'ac'},
  ],
  termHist:['status'],termPtr:1,
  ex:'1250×3',tape:[['420+85','505'],['505×2','1010']],
  droidApp:'brave',droidMode:'phone',
  notifs:[
    {app:'Phone',ico:'Phone',title:'Ayu Lestari',body:'Panggilan tak terjawab, berdering 20 detik',age:'44 m',open:'droid'},
    {app:'Tasks',ico:'Tasks',title:'Uji gestur di Redmi 3S',body:'Jatuh tempo hari ini pukul 17:30',age:'6 m',open:'tasks'},
    {app:'DockDroid',ico:'Globe',title:'kernel-4.9-source.zip',body:'Unduhan selesai, 184 MB',age:'3 j',open:'files'},
    {app:'Memory',ico:'Memory',title:'Chess ditutup (+120 MB)',body:'Tidak aktif selama 40 menit',age:'10 j',open:'memory'},
  ],
  wins:{},order:[],focused:null,overlay:null,topZ:100,selectedAll:false,
};

let toastTimer;
function toast(msg){
  const el=document.getElementById('toast');
  el.innerHTML=`<span style="color:var(--acc)">${ico('Check',14)}</span><span>${esc(msg)}</span><i class="tbar"></i>`;
  el.classList.remove('show');
  void el.offsetWidth;
  el.classList.add('show');
  clearTimeout(toastTimer);
  toastTimer=setTimeout(()=>el.classList.remove('show'),2450);
}

/* ===== Theme / Accent / Connection ===== */
function applyTheme(){
  document.documentElement.dataset.theme=S.theme;
  document.documentElement.dataset.accent=S.accent;
  renderQuick();renderBgTiles();renderStart();
  if(S.wins.weather)renderWeather();
  if(S.wins.music)renderMusic();
  if(S.wins.settings)renderSettings();
}
function toggleTheme(){S.theme=S.theme==='dark'?'light':'dark';applyTheme();toast(`Tema ${S.theme==='dark'?'gelap':'terang'}`)}
function setAccent(a){S.accent=a;applyTheme()}
function setConn(id){
  S.conn=id;
  const c=CONNS.find(x=>x[0]===id);
  document.getElementById('qpConn').textContent=`${c[1]} · ${c[2].split('· ')[1]||''}`;
  renderDek();renderBgTiles();
  if(S.wins.settings)renderSettings();
  if(S.wins.droid)renderDroid();
  toast(`Koneksi: ${c[1]}`);
}

