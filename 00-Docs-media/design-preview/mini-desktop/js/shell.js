/* ===== Desktop Canvas Tiles ===== */
function renderBgTiles(){
  const host=document.getElementById('bgTiles');
  const pct=Math.round((128-28)/128*100);
  host.innerHTML=`
    <button class="tile w2" onclick="openApp('weather')" style="${tint(100)}">
      <div class="n" style="display:flex;justify-content:space-between;align-items:end;width:100%">
        <span><span style="font-size:28px;letter-spacing:-.05em;line-height:1">${TEMP[S.hr]}°</span><small>Banda Aceh · ${SKY(S.hr)[1]}</small></span>
        ${ico(SKY(S.hr)[0],24)}
      </div>
    </button>
    <button class="tile" onclick="openApp('memory')">
      <div class="c" style="top:auto;height:${pct}%;background:${mix(34)}"></div>
      <div class="n"><span style="font-size:20px;letter-spacing:-.04em">${pct}%</span><small>Memory</small></div>
    </button>
    <button class="tile" onclick="openApp('tasks')">
      <div class="n"><span style="font-size:20px;letter-spacing:-.04em">${S.tasks.length}</span><small>Tasks</small></div>
    </button>
    <button class="tile w2" onclick="openApp('droid')">
      <div class="n" style="display:flex;justify-content:space-between;align-items:center;width:100%">
        <span>DockDroid<small>Android 64-bit</small></span>${ico('Android',22)}
      </div>
    </button>
  `;
  const c=CONNS.find(x=>x[0]===S.conn);
  document.getElementById('bgHint').innerHTML=`<span class="live-dot"></span><span>${c[1]} · ${c[2]} · klik kanan untuk menu · data contoh</span>`;
}


/* ===== Dek / Overlays / Context Menu ===== */
function renderDek(){
  document.getElementById('btnStart').innerHTML=`${ico('LayoutGrid',14)}<span>Start</span>`;
  document.getElementById('btnTV').innerHTML=`${ico('AppsSwitcher',15)}`;
  document.getElementById('btnStart').classList.toggle('on',S.overlay==='start');
  document.getElementById('btnTV').classList.toggle('on',S.overlay==='tv');

  const ids=[...new Set([...PINNED,...S.order])];
  document.getElementById('dekApps').innerHTML=ids.map(id=>{
    const a=APPS[id],w=S.wins[id],open=!!w,foc=S.focused===id&&w&&!w.min;
    return `<button class="dek-app ${open?'open':''} ${foc?'focused':''}" onclick="dekClick('${id}')" aria-label="${a.title}">
      ${ico(a.ico,16)}<span class="dek-tip">${a.title}</span><i class="dot"></i>
    </button>`;
  }).join('');

  const c=CONNS.find(x=>x[0]===S.conn);
  document.getElementById('btnConn').innerHTML=`${ico(c[3],13)}<span>${c[1]}</span>`;
  const u=S.notifs.length;
  document.getElementById('btnBell').innerHTML=`${ico('Bell',14)}${u?`<span class="badge-dot">${u}</span>`:''}`;
}
function dekClick(id){
  const w=S.wins[id];
  if(!w)openApp(id);
  else if(w.min){openApp(id)}
  else if(S.focused===id)minWin(id);
  else focusWin(id);
}

function renderStart(){
  document.getElementById('sIco').innerHTML=ico('Search',14);
  document.getElementById('sClose').innerHTML=ico('Close',13);
  const sel=S.selectedAll?' all-sel':'';
  const tiles=[
    `<button class="tile w2 h2 stagger${sel}" style="animation-delay:0ms" onclick="openApp('files',null,true)">
      <div class="c" style="inset:8px 8px 26px;display:grid;grid-template-columns:2fr 1fr;grid-template-rows:1fr 1fr;gap:3px">
        <i style="grid-row:span 2;border-radius:3px;background:${mix(100)}"></i>
        <i style="border-radius:3px;background:${mix(58)}"></i>
        <i style="border-radius:3px;background:${mix(34)}"></i>
      </div><div class="n" style="margin-top:auto">Files<small>2.6 GB terpakai</small></div></button>`,
    `<button class="tile w2 stagger${sel}" style="animation-delay:28ms;${tint(100)}" onclick="openApp('weather',null,true)">
      <div class="n" style="display:flex;justify-content:space-between;align-items:end;width:100%">
        <span><span style="font-size:26px;letter-spacing:-.05em">${TEMP[S.hr]}°</span><small>Banda Aceh</small></span>${ico(SKY(S.hr)[0],22)}
      </div></button>`,
    `<button class="tile stagger${sel}" style="animation-delay:56ms" onclick="openApp('memory',null,true)"><div class="n"><span style="font-size:19px;letter-spacing:-.04em">78%</span><small>Memory</small></div></button>`,
    `<button class="tile stagger${sel}" style="animation-delay:84ms" onclick="openApp('tasks',null,true)"><div class="n"><span style="font-size:19px;letter-spacing:-.04em">${S.tasks.length}</span><small>Tasks</small></div></button>`,
    `<button class="tile w2 stagger${sel}" style="animation-delay:112ms" onclick="openApp('music',null,true)"><div class="n">${ico('Media',15)}<div style="margin-top:4px">${SONGS[S.song][0]}<small>${SONGS[S.song][1]}</small></div></div></button>`,
    `<button class="tile stagger${sel}" style="animation-delay:140ms" onclick="openApp('terminal',null,true)"><div class="n">${ico('Cpu',16)}<div style="margin-top:4px">Terminal</div></div></button>`,
    `<button class="tile stagger${sel}" style="animation-delay:168ms" onclick="openApp('notes',null,true)"><div class="n">${ico('Notes',16)}<div style="margin-top:4px">Notes</div></div></button>`,
    `<button class="tile w2 stagger${sel}" style="animation-delay:196ms" onclick="openApp('droid',null,true)"><div class="n" style="display:flex;justify-content:space-between;align-items:center;width:100%"><span>DockDroid<small>Android 64-bit</small></span>${ico('Android',20)}</div></button>`,
    `<button class="tile stagger${sel}" style="animation-delay:224ms" onclick="openApp('calc',null,true)"><div class="n">${ico('Calculator',16)}<div style="margin-top:4px">Calc</div></div></button>`,
    `<button class="tile stagger${sel}" style="animation-delay:252ms" onclick="openApp('settings',null,true)"><div class="n">${ico('Settings',16)}<div style="margin-top:4px">Settings</div></div></button>`,
  ];
  document.getElementById('startGrid').innerHTML=tiles.join('');
  renderAllApps();
}
function renderAllApps(){
  const q=(document.getElementById('startSearch').value||'').toLowerCase().trim();
  const list=Object.values(APPS).filter(a=>!q||a.title.toLowerCase().includes(q)||a.sub.toLowerCase().includes(q)).sort((a,b)=>b.use-a.use);
  const mx=Math.max(1,...list.map(a=>a.use));
  const sel=S.selectedAll?' all-sel':'';
  document.getElementById('allCount').textContent=`${list.length} app`;
  document.getElementById('allList').innerHTML=list.map(a=>{
    const p=Math.round(a.use/mx*100);
    return `<button class="tr plain${sel}" style="height:31px" onclick="openApp('${a.id}',null,true)">
      <span class="t">${ico(a.ico,13)}<span class="two">${a.title}</span><small>${a.sub}</small></span>
      <i class="fill" style="clip-path:inset(0 ${100-p}% 0 0);${tint(34)}"><span class="t">${ico(a.ico,13)}<span class="two">${a.title}</span><small>${a.sub}</small></span></i>
    </button>`;
  }).join('');
}

function renderQuick(){
  const items=[['Wifi','Wi-Fi'],['Bluetooth','Bluetooth'],['Flashlight','Torch'],['Focus','Focus'],['RotateLock','Rotation'],['Airplane','Flight'],['BatterySaver','Saver'],['Lock','Lock']];
  document.getElementById('qsGrid').innerHTML=items.map(([k,l])=>`
    <button class="qt ${S.qs[k]?'on':''}" onclick="${k==='Lock'?"toast('Layar HP dikunci (simulasi)')":`S.qs.${k}=S.qs.${k}?0:1;renderQuick()`}">
      ${ico(k,15)}<span>${l}</span>
    </button>`).join('');
  document.getElementById('qpSliders').innerHTML=[['Sun','Kecerahan','bri',S.bri],['Volume','Volume','vol',S.vol]].map(([i,l,key,v])=>`
    <div class="tr drag" data-sk="${key}" style="height:32px">
      <span class="t">${ico(i,13)}<span>${l}</span><small>${v}%</small></span>
      <i class="fill" style="clip-path:inset(0 ${100-v}% 0 0);${tint(100)}"><span class="t">${ico(i,13)}<span>${l}</span><small>${v}%</small></span></i>
    </div>`).join('');
  document.querySelectorAll('#qpSliders .tr.drag').forEach(el=>{
    const key=el.dataset.sk;
    const upd=ev=>{
      const r=el.getBoundingClientRect(),v=Math.round(cl((ev.clientX-r.left)/r.width,0,1)*100);
      S[key]=v;el.querySelectorAll('small').forEach(s=>s.textContent=v+'%');
      el.querySelector('.fill').style.clipPath=`inset(0 ${100-v}% 0 0)`;
    };
    el.addEventListener('pointerdown',e=>{
      e.preventDefault();el.classList.add('dragging');upd(e);
      const mv=ev=>upd(ev);
      const up=()=>{el.classList.remove('dragging');document.removeEventListener('pointermove',mv);document.removeEventListener('pointerup',up)};
      document.addEventListener('pointermove',mv);document.addEventListener('pointerup',up);
    });
  });
  document.getElementById('themeBtn').innerHTML=`${ico(S.theme==='dark'?'Moon':'Sun',11)} ${S.theme==='dark'?'Gelap':'Terang'}`;
  document.getElementById('accentRow').innerHTML=ACCENTS.map(a=>`<button class="sw-dot ${S.accent===a[0]?'on':''}" onclick="setAccent('${a[0]}')" title="${a[0]}"><i style="background:${S.theme==='dark'?a[1]:a[2]}"></i></button>`).join('');
}

function renderNotifs(){
  const host=document.getElementById('notifList');
  if(!S.notifs.length){
    host.innerHTML=`<div style="text-align:center;padding:28px 12px;color:var(--ter)">${ico('BellOff',32)}<div style="margin-top:8px;font-size:12.5px;color:var(--fg)">Tidak ada notifikasi</div></div>`;
    return;
  }
  host.innerHTML=S.notifs.map(n=>`
    <button class="notif-item" onclick="openApp('${n.open}')">
      <span style="color:var(--acc);margin-top:2px">${ico(n.ico,15)}</span>
      <span style="flex:1;min-width:0"><b>${esc(n.title)}</b><small>${esc(n.body)}</small></span>
      <em>${n.age}</em>
    </button>`).join('');
}
function clearNotifs(){S.notifs=[];renderNotifs();renderDek();toast('Semua notifikasi dibersihkan')}

function renderTV(){
  const host=document.getElementById('tvGrid'),open=Object.values(S.wins);
  if(!open.length){host.innerHTML=`<div class="ter" style="padding:18px 0">Belum ada jendela terbuka.</div>`;return}
  host.innerHTML=open.map((w,i)=>{
    const a=APPS[w.id];
    return `<div class="tv-card" style="animation-delay:${i*35}ms" onclick="openApp('${w.id}')">
      <div class="tv-card-top">
        <span style="display:flex;align-items:center;gap:6px">${ico(a.ico,14)}<span>${a.title}</span></span>
        <button class="wb cl" onclick="event.stopPropagation();closeWin('${w.id}')">${ico('Close',12)}</button>
      </div>
      <div class="tv-card-prev">${ico(a.ico,26)}<span>${w.min?'Diminimize':w.max?'Maximize':`${w.el.offsetWidth}×${w.el.offsetHeight}`}</span></div>
      <div class="ter">${a.sub}</div>
    </div>`;
  }).join('');
}

function toggleOverlay(name){
  hideCtx();
  if(S.overlay===name){closeOverlays();return}
  closeOverlays();S.overlay=name;
  if(name==='start'){renderStart();document.getElementById('startFly').classList.add('show');setTimeout(()=>document.getElementById('startSearch').focus(),60)}
  else if(name==='quick'){renderQuick();document.getElementById('quickFly').classList.add('show');document.getElementById('dim').classList.add('show')}
  else if(name==='notif'){renderNotifs();document.getElementById('notifFly').classList.add('show');document.getElementById('dim').classList.add('show')}
  else if(name==='tv'){renderTV();document.getElementById('tvOv').classList.add('show')}
  renderDek();
}
function closeOverlays(){
  S.overlay=null;S.selectedAll=false;syncSelection();hideCtx();
  ['startFly','quickFly','notifFly'].forEach(id=>document.getElementById(id).classList.remove('show'));
  document.getElementById('dim').classList.remove('show');
  document.getElementById('tvOv').classList.remove('show');
  renderDek();
}

/* Right-click desktop, Start & Dek context menu */
const ctx=document.getElementById('ctxMenu');
function hideCtx(){ctx.classList.remove('show')}
document.getElementById('desktop').addEventListener('contextmenu',e=>{
  if(e.target.closest('.win'))return;
  if(e.target.closest('.fly')&&!e.target.closest('#startFly'))return;
  e.preventDefault();
  const n=Object.keys(APPS).length;
  const hasWins=Object.keys(S.wins).length>0;
  const allMin=hasWins&&Object.values(S.wins).every(w=>w.min);
  ctx.innerHTML=`
    <button onclick="hideCtx();openAllApps()" style="${S.selectedAll?'color:var(--acc)':''}">${ico('ExternalLink',13)} Buka semua app (${n})</button>
    ${S.selectedAll?`<button onclick="hideCtx();S.selectedAll=false;syncSelection()">${ico('Close',13)} Batal pilih</button>`:''}
    <hr/>
    <button onclick="hideCtx();arrangeTile()">${ico('LayoutGrid',13)} Rapikan (Tile)</button>
    <button onclick="hideCtx();arrangeCascade()">${ico('Layers',13)} Susun Bertingkat</button>
    ${allMin
      ?`<button onclick="hideCtx();restoreAll()">${ico('Up',13)} Pulihkan Semua</button>`
      :`<button onclick="hideCtx();minAll()">${ico('Minus',13)} Minimize Semua</button>`}
    <button onclick="hideCtx();closeAll()" style="color:var(--bad)">${ico('Close',13)} Tutup Semua App</button>
    <hr/>
    <button onclick="hideCtx();openApp('terminal',null,S.overlay==='start')">${ico('Cpu',13)} Buka Terminal</button>
    <button onclick="hideCtx();openApp('files',null,S.overlay==='start')">${ico('Files',13)} Buka Files</button>
    <hr/>
    <button onclick="hideCtx();toggleTheme()">${ico(S.theme==='dark'?'Sun':'Moon',13)} Ganti Tema</button>
    <button onclick="hideCtx();openApp('settings',null,S.overlay==='start')">${ico('Settings',13)} Pengaturan</button>
  `;
  ctx.style.left=Math.min(e.clientX,window.innerWidth-215)+'px';
  ctx.style.top=Math.min(e.clientY,window.innerHeight-330)+'px';
  ctx.classList.add('show');
});
document.addEventListener('pointerdown',e=>{if(!e.target.closest('#ctxMenu'))hideCtx()});

/* Keyboard shortcuts */
document.addEventListener('keydown',e=>{
  const typing=e.target.tagName==='INPUT'||e.target.tagName==='TEXTAREA';
  if(e.key==='Escape'){
    if(S.selectedAll){S.selectedAll=false;syncSelection()}
    else closeOverlays();
  }
  else if(e.ctrlKey&&e.key.toLowerCase()==='a'&&!typing){
    e.preventDefault();
    S.selectedAll=true;syncSelection();
    toast(`${Object.keys(APPS).length} app dipilih — klik kanan untuk buka semua`);
  }
  else if(e.ctrlKey&&e.code==='Space'){e.preventDefault();toggleOverlay('start')}
  else if(e.altKey&&e.key==='Tab'){e.preventDefault();toggleOverlay('tv')}
  else if(e.altKey&&e.key.toLowerCase()==='m'){e.preventDefault();toggleShowDesktop()}
  else if(e.altKey&&!e.shiftKey&&e.key.toLowerCase()==='w'){e.preventDefault();closeAll()}
  else if(e.altKey&&S.focused&&e.key==='ArrowLeft'){e.preventDefault();snapWin(S.focused,'left')}
  else if(e.altKey&&S.focused&&e.key==='ArrowRight'){e.preventDefault();snapWin(S.focused,'right')}
  else if(e.altKey&&S.focused&&e.key==='ArrowUp'){e.preventDefault();toggleMax(S.focused)}
});

/* Sync Show Desktop indicator + Hold-to-Close-All button */
const _origRenderDek=renderDek;
renderDek=function(){
  _origRenderDek();
  const sd=document.getElementById('btnShowDesk');
  if(sd){
    const hasWins=Object.keys(S.wins).length>0;
    const allMin=hasWins&&Object.values(S.wins).every(w=>w.min);
    sd.classList.toggle('on',allMin);
  }
};
(function bindHoldCloseAll(){
  const btn=document.getElementById('btnHoldCloseAll');
  if(!btn)return;
  const lay=btn.querySelector('.lay');
  let anim;
  const cancel=()=>{if(anim){anim.cancel();anim=null}};
  btn.addEventListener('pointerdown',e=>{
    e.preventDefault();
    if(!Object.keys(S.wins).length)return;
    anim=lay.animate([{clipPath:'inset(0 100% 0 0)'},{clipPath:'inset(0 0% 0 0)'}],{duration:800,fill:'forwards'});
    anim.onfinish=()=>{closeOverlays();closeAll()};
  });
  btn.addEventListener('pointerup',cancel);
  btn.addEventListener('pointerleave',cancel);
  btn.addEventListener('pointercancel',cancel);
})();

/* Trackpad swipe gesture (wheel 2-jari di area kosong desktop, Task View, atau Dek) */
let gTimer,gLock=0,gAccX=0,gAccY=0,gReset;
function showGesture(label){
  const el=document.getElementById('gesturePill');
  if(!el)return;
  el.innerHTML=`<span style="color:var(--acc)">${ico('Hand',12)}</span><span>${esc(label)}</span>`;
  el.classList.add('show');
  clearTimeout(gTimer);
  gTimer=setTimeout(()=>el.classList.remove('show'),950);
}
document.getElementById('desktop').addEventListener('wheel',e=>{
  if(!S.opt.gesture)return;
  if(e.target.closest('.win-body')||e.target.closest('.fly')||e.target.closest('.tv-grid'))return;
  e.preventDefault();
  const now=performance.now();
  if(now<gLock)return;
  gAccX+=e.deltaX;gAccY+=e.deltaY;
  clearTimeout(gReset);
  gReset=setTimeout(()=>{gAccX=0;gAccY=0},160);
  const T=55;
  if(Math.abs(gAccY)>=T&&Math.abs(gAccY)>Math.abs(gAccX)){
    gLock=now+420;const up=gAccY>0;gAccX=0;gAccY=0;
    if(up){
      if(S.overlay==='tv')return;
      toggleOverlay('tv');showGesture('↑ Task View');
    }else{
      if(S.overlay==='tv'){closeOverlays();showGesture('↓ Tutup Task View')}
      else{toggleShowDesktop();showGesture('↓ Show Desktop')}
    }
  }else if(Math.abs(gAccX)>=T&&Math.abs(gAccX)>Math.abs(gAccY)){
    gLock=now+360;const right=gAccX>0;gAccX=0;gAccY=0;
    if(!S.overlay)cycleFocus(right?1:-1);
  }
},{passive:false});

/* Clock */
function tick(){
  const d=new Date(),t=`${p2(d.getHours())}:${p2(d.getMinutes())}`;
  document.getElementById('clockT').textContent=t;
  document.getElementById('bgTime').textContent=t;
  const bl=['Jan','Feb','Mar','Apr','Mei','Jun','Jul','Agu','Sep','Okt','Nov','Des'];
  const hr=['Minggu','Senin','Selasa','Rabu','Kamis','Jumat','Sabtu'];
  document.getElementById('clockD').textContent=`${d.getDate()} ${bl[d.getMonth()]}`;
  document.getElementById('bgDate').textContent=`${hr[d.getDay()]}, ${d.getDate()} ${bl[d.getMonth()]} · Mini OS Kadar Desktop`;
}

