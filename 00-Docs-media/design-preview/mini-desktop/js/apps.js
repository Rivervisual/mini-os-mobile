/* ===== Renderers ===== */
function renderApp(id){
  ({
    files:renderFiles,memory:renderMemory,tasks:renderTasks,weather:renderWeather,
    music:renderMusic,notes:renderNotes,terminal:renderTerminal,calc:renderCalc,
    droid:renderDroid,settings:renderSettings
  })[id]?.();
}

function getFolder(){let o=DISK;for(const k of S.path){o=o.c.find(x=>x.n===k)||o}return o}
function renderFiles(noAnim){
  const b=document.getElementById('b-files');if(!b)return;
  const o=getFolder();
  const bc=['Storage',...S.path].map((n,i)=>`<button class="k sm ${i===S.path.length?'on':''}" onclick="S.path=S.path.slice(0,${i});S.drill=true;renderFiles()">${esc(n)}</button>`).join('');
  b.innerHTML=`
    <div class="row-head">
      <div>
        <div class="big-sm">${fmtSize(o.s)}</div>
        <div class="ter" style="margin-top:2px">${o.c.length} isi · luas petak = ukuran asli</div>
      </div>
      <div class="chip-row">
        <button class="k sm icon ${S.fview==='blocks'?'on':''}" onclick="S.fview='blocks';S.drill=true;renderFiles()" title="Petak">${ico('Grid',13)}</button>
        <button class="k sm icon ${S.fview==='list'?'on':''}" onclick="S.fview='list';S.drill=true;renderFiles()" title="Daftar">${ico('List',13)}</button>
      </div>
    </div>
    <div class="chip-row">${bc}</div>
    ${S.fview==='blocks'
      ?`<div class="blocks-stage ${!noAnim&&S.drill?'drill':''}" id="fBlocks"></div>`
      :`<div class="${!noAnim&&S.drill?'drill':''}" style="flex:1;overflow:auto;display:flex;flex-direction:column;gap:3px">${
        o.c.slice().sort((a,b)=>b.s-a.s).map(c=>{
          const mx=Math.max(1,...o.c.map(z=>z.s)),p=Math.round(c.s/mx*100),n=c.s/mx>.55?100:c.s/mx>.2?58:34;
          const click=c.c?`onclick="S.path.push('${c.n}');S.drill=true;renderFiles()"`:`onclick="toast('${esc(c.n)} · ${fmtSize(c.s)}')"`;
          return `<button class="tr plain" ${click}>
            <span class="t">${ico(c.i,14)}<span class="two">${esc(c.n)}</span><small>${fmtSize(c.s)}</small></span>
            <i class="fill" style="clip-path:inset(0 ${100-p}% 0 0);${tint(n)}"><span class="t">${ico(c.i,14)}<span class="two">${esc(c.n)}</span><small>${fmtSize(c.s)}</small></span></i>
          </button>`;
        }).join('')
      }</div>`}
    <div class="drop-hint" id="dropHint">${ico('Upload',13)}<span>Tarik file ke sini untuk kirim ke HP (USB / Wi-Fi)</span></div>
  `;
  S.drill=false;
  if(S.fview==='blocks'){
    const st=document.getElementById('fBlocks');
    const w=st.clientWidth||480,h=st.clientHeight||200,g=3;
    const bs=makeBlocks(o,w,h,.045);
    st.innerHTML=bs.map(r=>{
      const x=r.o,n=x.t>.68?100:x.t>.36?80:x.t>.16?58:x.t>.06?34:14;
      const click=x.c?`onclick="S.path.push('${x.n}');S.drill=true;renderFiles()"`:`onclick="toast('${esc(x.n)} · ${fmtSize(x.s)}')"`;
      const big=r.w>110&&r.h>68;
      return `<button class="blk" ${click} style="left:${r.x}px;top:${r.y}px;width:${Math.max(4,r.w-g)}px;height:${Math.max(4,r.h-g)}px;${tint(n)}">
        <span class="blk-top">${r.w>50?ico(x.i,13):''}${r.w>42?`<span>${esc(x.n)}</span>`:''}</span>
        ${r.h>40?`<span class="blk-sz ${big?'lg':''}">${fmtSize(x.s)}</span>`:''}
      </button>`;
    }).join('');
  }
  const dh=document.getElementById('dropHint');
  dh.addEventListener('dragover',e=>{e.preventDefault();dh.classList.add('over')});
  dh.addEventListener('dragleave',()=>dh.classList.remove('over'));
  dh.addEventListener('drop',e=>{
    e.preventDefault();dh.classList.remove('over');
    const f=e.dataTransfer.files[0];
    toast(f?`Simulasi kirim: ${f.name} → ${o.n}/`:'File diterima (simulasi)');
  });
}

function renderMemory(){
  const b=document.getElementById('b-memory');if(!b)return;
  const lv=[100,58,80,32,9],sel=S.memCat;
  const mb=sel<0?100*22:MEM[sel][2]*22;
  let cells='';
  MEM.forEach((m,k)=>{for(let j=0;j<m[2];j++)cells+=`<i class="${sel>=0&&sel!==k?'dim':''}" style="border-radius:2.5px;background:${mix(lv[k])};opacity:${sel<0||sel===k?1:.18}"></i>`});
  b.innerHTML=`
    <div class="row-head">
      <div>
        <div class="big-sm">${(mb/1000).toFixed(1)}<span class="ter" style="font-size:13px;margin-left:5px;letter-spacing:0">GB</span></div>
        <div class="ter" style="margin-top:2px">${sel<0?'terpakai dari 2.8 GB':MEM[sel][1]+' · klik lagi untuk semua'} · 1 sel = 22 MB</div>
      </div>
      <button class="k sm" onclick="toast('Tidak ada app idle untuk ditutup')">Bersihkan</button>
    </div>
    <div class="cells-stage"><div class="cells-grid" style="grid-template-columns:repeat(16,1fr)">${cells}</div></div>
    <div class="chip-row">${MEM.map((m,k)=>`
      <button class="k sm ${sel===k?'on':''}" onclick="S.memCat=S.memCat===${k}?-1:${k};renderMemory()">
        <span style="width:7px;height:7px;border-radius:2px;background:${mix(lv[k])};display:inline-block"></span>${m[1]}
      </button>`).join('')}
    </div>
  `;
}

function renderTasks(){
  const b=document.getElementById('b-tasks');if(!b)return;
  const done=S.tasks.filter(t=>t[1]>=100).length;
  b.innerHTML=`
    <div class="row-head">
      <div>
        <div class="big-sm">${done}<span class="ter" style="font-size:14px;margin-left:3px">/${S.tasks.length}</span></div>
        <div class="ter" style="margin-top:2px">Tarik baris untuk ubah progres · tahan ikon hapus 0.8s</div>
      </div>
      <button class="k sm go" onclick="addTask()">${ico('Plus',12)} Tambah</button>
    </div>
    <div style="flex:1;overflow:auto;display:flex;flex-direction:column;gap:4px">${
      S.tasks.map((t,i)=>{
        const p=t[1],n=p>=100?100:p>50?80:p>0?58:34;
        return `<div class="task-row">
          <div class="tr plain drag" data-ti="${i}" style="flex:1">
            <span class="t"><span class="two" style="${p>=100?'text-decoration:line-through;opacity:.65':''}">${esc(t[0])}</span><small>${p}%</small></span>
            <i class="fill" style="clip-path:inset(0 ${100-p}% 0 0);${tint(n)}"><span class="t"><span class="two" style="${p>=100?'text-decoration:line-through':''}">${esc(t[0])}</span><small>${p}%</small></span></i>
          </div>
          <button class="task-del" data-di="${i}" title="Tahan untuk hapus">${ico('Trash',13)}<span class="hl">${ico('Trash',13)}</span></button>
        </div>`;
      }).join('')
    }</div>
  `;
  b.querySelectorAll('.tr.drag').forEach(el=>{
    const i=+el.dataset.ti;
    const upd=ev=>{
      const r=el.getBoundingClientRect();
      const v=Math.round(cl((ev.clientX-r.left)/r.width,0,1)*20)*5;
      S.tasks[i][1]=v;
      const n=v>=100?100:v>50?80:v>0?58:34;
      el.querySelectorAll('small').forEach(s=>s.textContent=v+'%');
      el.querySelector('.fill').style.cssText=`clip-path:inset(0 ${100-v}% 0 0);${tint(n)}`;
      el.querySelectorAll('.two').forEach(sp=>{sp.style.textDecoration=v>=100?'line-through':'none'});
    };
    el.addEventListener('pointerdown',e=>{
      e.preventDefault();el.classList.add('dragging');upd(e);
      const mv=ev=>upd(ev);
      const up=()=>{el.classList.remove('dragging');document.removeEventListener('pointermove',mv);document.removeEventListener('pointerup',up);renderTasks();renderBgTiles()};
      document.addEventListener('pointermove',mv);document.addEventListener('pointerup',up);
    });
  });
  b.querySelectorAll('.task-del').forEach(btn=>{
    const i=+btn.dataset.di,hl=btn.querySelector('.hl');let anim;
    const cancel=()=>{if(anim){anim.cancel();anim=null}};
    btn.addEventListener('pointerdown',e=>{
      e.preventDefault();
      anim=hl.animate([{clipPath:'inset(0 100% 0 0)'},{clipPath:'inset(0 0% 0 0)'}],{duration:800,fill:'forwards'});
      anim.onfinish=()=>{const [nm]=S.tasks.splice(i,1);renderTasks();renderBgTiles();toast(`Dihapus: ${nm}`)};
    });
    btn.addEventListener('pointerup',cancel);
    btn.addEventListener('pointerleave',cancel);
    btn.addEventListener('pointercancel',cancel);
  });
}
function addTask(){
  const name=prompt('Tugas baru:');if(!name||!name.trim())return;
  S.tasks.unshift([name.trim(),0]);renderTasks();renderBgTiles();toast('Tugas ditambahkan');
}

function renderWeather(){
  const b=document.getElementById('b-weather');if(!b)return;
  const h=S.hr,sky=SKY(h);
  b.innerHTML=`
    <div class="row-head">
      <div style="display:flex;align-items:center;gap:12px">
        <div class="big">${TEMP[h]}°</div>
        <div>
          <div style="font-size:15px">Banda Aceh</div>
          <div class="q" style="margin-top:2px">${p2(h)}:00 · ${sky[1]} · hujan ${RAIN[h]}%</div>
        </div>
      </div>
      <span style="color:var(--acc)">${ico(sky[0],34)}</span>
    </div>
    <div id="wxStage" style="flex:1;min-height:130px;position:relative;cursor:ew-resize"></div>
    <div class="ter">Geser melintasi grafik untuk membaca suhu &amp; hujan tiap jam</div>
  `;
  const st=document.getElementById('wxStage');
  const w=st.clientWidth||460,ht=st.clientHeight||145;
  const c=curvePath(w,ht,18),cx=c.X(h),cy=c.Y(TEMP[h]);
  const rainBars=RAIN.map((v,i)=>v?`<rect x="${c.X(i)-2}" y="${ht-v/100*42}" width="4" height="${v/100*42}" rx="2" fill="var(--acc)" opacity=".5"/>`:'').join('');
  st.innerHTML=`<svg viewBox="0 0 ${w} ${ht}" width="100%" height="100%">
    <path d="${c.d}" fill="var(--acc)" opacity=".17"/>
    <path d="${c.line}" fill="none" stroke="var(--acc)" stroke-width="2.2"/>
    ${rainBars}
    <line x1="${cx}" y1="0" x2="${cx}" y2="${ht}" stroke="var(--fg)" stroke-opacity=".26" stroke-dasharray="3 3"/>
    <circle cx="${cx}" cy="${cy}" r="5" fill="var(--acc)" stroke="var(--base)" stroke-width="2"/>
  </svg>`;
  const scrub=ev=>{const r=st.getBoundingClientRect();S.hr=Math.round(cl((ev.clientX-r.left)/r.width,0,1)*23);renderWeather();renderBgTiles()};
  st.addEventListener('pointerdown',e=>{
    scrub(e);const mv=ev=>scrub(ev);
    const up=()=>{document.removeEventListener('pointermove',mv);document.removeEventListener('pointerup',up)};
    document.addEventListener('pointermove',mv);document.addEventListener('pointerup',up);
  });
}

let musicTimer;
function renderMusic(){
  const b=document.getElementById('b-music');if(!b)return;
  const sg=SONGS[S.song],bars=wav(48,S.song+1),p=S.pos/sg[2];
  b.innerHTML=`
    <div class="row-head">
      <div><div style="font-size:16px">${sg[0]}</div><div class="q">${sg[1]}</div></div>
      <div class="ter" style="font-variant-numeric:tabular-nums">${p2(S.pos/60)}:${p2(S.pos%60)} / ${p2(sg[2]/60)}:${p2(sg[2]%60)}</div>
    </div>
    <div class="comb" id="mComb">${bars.map((v,i)=>`<i style="height:${Math.round(v*100)}%;background:${i/bars.length<=p?'var(--acc)':mix(20)}"></i>`).join('')}</div>
    <div class="chip-row" style="justify-content:center">
      <button class="k sm icon" onclick="S.song=(S.song+SONGS.length-1)%SONGS.length;S.pos=0;renderMusic()">${ico('Prev',14)}</button>
      <button class="k sm go" style="min-width:86px" onclick="togglePlay()">${ico(S.play?'Pause':'Play',13)} ${S.play?'Jeda':'Putar'}</button>
      <button class="k sm icon" onclick="S.song=(S.song+1)%SONGS.length;S.pos=0;renderMusic()">${ico('Next',14)}</button>
    </div>
    <div style="flex:1;overflow:auto;display:flex;flex-direction:column;gap:3px">${
      SONGS.map((x,i)=>`<button class="tr plain" style="height:32px" onclick="S.song=${i};S.pos=0;renderMusic()">
        <span class="t"><span class="two">${x[0]}</span><small>${p2(x[2]/60)}:${p2(x[2]%60)}</small></span>
        ${i===S.song?`<i class="fill" style="clip-path:inset(0 ${100-p*100}% 0 0);${tint(100)}"><span class="t"><span class="two">${x[0]}</span><small>${p2(x[2]/60)}:${p2(x[2]%60)}</small></span></i>`:''}
      </button>`).join('')
    }</div>
  `;
  const cb=document.getElementById('mComb');
  cb.addEventListener('pointerdown',e=>{const r=cb.getBoundingClientRect();S.pos=Math.round(cl((e.clientX-r.left)/r.width,0,1)*sg[2]);renderMusic()});
}
function togglePlay(){
  S.play=S.play?0:1;clearInterval(musicTimer);
  if(S.play)musicTimer=setInterval(()=>{
    const sg=SONGS[S.song];S.pos++;if(S.pos>=sg[2]){S.pos=0;S.song=(S.song+1)%SONGS.length}
    if(S.wins.music)renderMusic();
  },1000);
  renderMusic();
}

function renderNotes(){
  const b=document.getElementById('b-notes');if(!b)return;
  b.innerHTML=`
    <div class="row-head">
      <div class="ter">${S.notes.length} catatan</div>
      <button class="k sm go" onclick="S.notes.unshift('Catatan baru\\n');S.noteIdx=0;renderNotes()">${ico('Plus',12)} Baru</button>
    </div>
    <div class="notes-split">
      <div class="notes-list">${S.notes.map((n,i)=>{
        const [t,...rest]=n.split('\n');
        return `<button class="note-card ${i===S.noteIdx?'on':''}" onclick="S.noteIdx=${i};renderNotes()"><b>${esc(t||'Kosong')}</b><small>${esc(rest.join(' ').trim()||'—')}</small></button>`;
      }).join('')}</div>
      <textarea class="note-ed" id="noteEd" placeholder="Tulis catatan...">${esc(S.notes[S.noteIdx]||'')}</textarea>
    </div>
  `;
  document.getElementById('noteEd').addEventListener('input',e=>{S.notes[S.noteIdx]=e.target.value});
}

function renderTerminal(){
  const b=document.getElementById('b-terminal');if(!b)return;
  b.innerHTML=`
    <div class="term-box">
      <div class="term-out" id="tOut">${S.term.map(l=>`<div class="${l.c||''}">${esc(l.t)}</div>`).join('')}</div>
      <div class="term-in">
        <span class="pr">root@land:~#</span>
        <input id="tIn" placeholder="help, status, ls, free, ps, theme, open <app>, tile, clear" autocomplete="off" />
      </div>
    </div>
  `;
  const out=document.getElementById('tOut'),inp=document.getElementById('tIn');
  out.scrollTop=out.scrollHeight;
  inp.addEventListener('keydown',e=>{
    if(e.key==='ArrowUp'){e.preventDefault();if(S.termPtr>0){S.termPtr--;inp.value=S.termHist[S.termPtr]||''}return}
    if(e.key==='ArrowDown'){e.preventDefault();if(S.termPtr<S.termHist.length){S.termPtr++;inp.value=S.termHist[S.termPtr]||''}return}
    if(e.key!=='Enter')return;
    const cmd=inp.value.trim();inp.value='';if(!cmd)return;
    S.termHist.push(cmd);S.termPtr=S.termHist.length;
    S.term.push({t:`root@land:~# ${cmd}`,c:'hi'});
    if(cmd==='clear'){S.term=[];renderTerminal();return}
    let res='perintah tidak dikenal (coba: help)';
    if(cmd==='help')res='help  status  ls  free  ps  uname  theme  tile  cascade  open <app>  clear';
    else if(cmd==='status')res=`device=land(mi8937)  conn=${S.conn}  mem=1.4/2.8GB  gpu=0 LAMBAT  dockdroid=${S.opt.dd?'aktif':'mati'}`;
    else if(cmd==='ls')res='images/  overlays/  stubs/  dockdroid  dockdroid.prop  init.zygote64_only.rc';
    else if(cmd==='free')res='Mem: 2840 MB total, 1412 MB used, 616 MB free, 418 MB cache';
    else if(cmd==='ps')res='  102 os-init\n  148 compositor (GPU)\n  212 os-ui (Kadar)\n  310 dockdroid (64-bit)\n  405 mini-desktopd (USB/Wi-Fi)';
    else if(cmd==='uname')res='Linux land 4.19.x-mi8937 aarch64 MiniOS-Rust';
    else if(cmd==='theme'){toggleTheme();res=`tema diubah ke ${S.theme}`}
    else if(cmd==='tile'){arrangeTile();res='jendela dirapikan'}
    else if(cmd==='cascade'){arrangeCascade();res='jendela disusun bertingkat'}
    else if(cmd.startsWith('open ')){const a=cmd.slice(5).trim();if(APPS[a]){openApp(a);res=`membuka ${a}`}else res=`app tidak ada: ${a}`}
    S.term.push({t:res,c:'ac'});
    renderTerminal();
  });
}

function renderCalc(){
  const b=document.getElementById('b-calc');if(!b)return;
  const keys=['C','÷','×','⌫','7','8','9','-','4','5','6','+','1','2','3','=','0','.'];
  b.innerHTML=`
    <div class="calc-disp">
      <div class="calc-tape">${S.tape.slice(-2).map(x=>`<div>${esc(x[0])} = ${esc(x[1])}</div>`).join('')}</div>
      <div class="calc-expr">${esc(S.ex||'0')}</div>
    </div>
    <div class="calc-keys">${keys.map(k=>`<button class="k ${k==='='?'go':''}" style="${k==='0'?'grid-column:span 2':''}" onclick="calcKey('${k}')">${k}</button>`).join('')}</div>
  `;
}
function calcKey(k){
  if(k==='C')S.ex='';
  else if(k==='⌫')S.ex=S.ex.slice(0,-1);
  else if(k==='='){const r=evalCalc(S.ex);if(r!==null){S.tape.push([S.ex,r]);S.ex=r}}
  else S.ex+=k;
  renderCalc();
}

function renderDroid(){
  const b=document.getElementById('b-droid');if(!b)return;
  const isBrave=S.droidApp==='brave',cn=CONNS.find(c=>c[0]===S.conn);
  b.innerHTML=`
    <div class="droid-chrome">
      <button class="k sm ${isBrave?'on':''}" onclick="S.droidApp='brave';renderDroid()">${ico('Globe',12)} Brave</button>
      <button class="k sm ${!isBrave?'on':''}" onclick="S.droidApp='aurora';renderDroid()">${ico('Store',12)} Aurora</button>
      <div class="droid-url">${ico('Lock',11)}<span>${isBrave?'https://mini-os.local':'aurora://apps'}</span></div>
      <button class="k sm icon" onclick="toggleDroidSize()" title="Rasio HP / Desktop">${ico(S.droidMode==='phone'?'Resize':'Collapse',12)}</button>
    </div>
    <div class="droid-stage">
      <div style="display:flex;justify-content:space-between;align-items:center;flex-wrap:wrap;gap:6px">
        <span class="droid-badge">${ico('Android',12)} Container 64-bit · ${S.opt.dd?'Aktif':'Mati'}</span>
        <span class="ter">Stream hanya window ini (Hybrid)</span>
      </div>
      ${isBrave?`
        <div style="background:var(--card);border-radius:var(--r-tombol);padding:14px;display:flex;flex-direction:column;gap:8px">
          <div style="font-size:16px">Brave Browser (Android)</div>
          <div class="q">Surface dari container <b>DockDroid</b> dikirim lewat ${cn[1]}. UI desktop lain tetap dirender langsung di browser.</div>
          <div style="display:grid;grid-template-columns:1fr 1fr;gap:5px;margin-top:2px">
            <div style="background:var(--base);padding:9px;border-radius:var(--r-petak)"><div class="ter">Codec</div><div style="font-size:12.5px;margin-top:2px">${S.conn==='webrtc'?'H.264 / WebRTC':'Adaptive MJPEG'}</div></div>
            <div style="background:var(--base);padding:9px;border-radius:var(--r-petak)"><div class="ter">Latensi</div><div style="font-size:12.5px;margin-top:2px">${cn[2].split('· ')[1]||'—'}</div></div>
          </div>
        </div>
      `:`
        <div style="display:flex;flex-direction:column;gap:4px">${
          [['Brave','Globe',618],['Aurora Store','Store',214],['F-Droid','Download',84],['Organic Maps','Maps',146]].map(a=>`
            <button class="tr plain" style="height:40px" onclick="toast('Buka ${a[0]} di DockDroid')">
              <span class="t">${ico(a[1],15)}<span class="two">${a[0]}<small>arm64-v8a</small></span><small>${a[2]} MB</small></span>
            </button>`).join('')
        }</div>
      `}
    </div>
  `;
}
function toggleDroidSize(){
  const w=S.wins.droid;if(!w)return;
  S.droidMode=S.droidMode==='phone'?'wide':'phone';
  w.el.classList.add('anim');setTimeout(()=>w.el.classList.remove('anim'),260);
  w.el.style.width=(S.droidMode==='phone'?390:700)+'px';
  w.el.style.height=(S.droidMode==='phone'?460:430)+'px';
  renderDroid();
}

function renderSettings(){
  const b=document.getElementById('b-settings');if(!b)return;
  b.innerHTML=`
    <div style="display:flex;flex-direction:column;gap:12px">
      <div>
        <div class="sec-lbl"><span>Koneksi Desktop</span><span>PIN 482-910</span></div>
        <div style="display:flex;flex-direction:column;gap:4px">${
          CONNS.map(c=>`
            <button class="tr tall" onclick="setConn('${c[0]}')">
              <span class="t">${ico(c[3],15)}<span class="two">${c[1]}<small>${c[2]}</small></span><small>${S.conn===c[0]?ico('Check',15):''}</small></span>
              ${S.conn===c[0]?`<i class="fill" style="clip-path:inset(0 0 0 0);${tint(100)}"><span class="t">${ico(c[3],15)}<span class="two">${c[1]}<small>${c[2]}</small></span><small>${ico('Check',15)}</small></span></i>`:''}
            </button>`).join('')
        }</div>
      </div>
      <div>
        <div class="sec-lbl"><span>Tampilan Kadar</span></div>
        <div style="display:flex;align-items:center;justify-content:space-between;background:var(--card);border-radius:var(--r-petak);padding:8px 10px;margin-bottom:6px">
          <span style="font-size:12px">Tema</span>
          <div class="chip-row">
            <button class="k sm ${S.theme==='dark'?'on':''}" onclick="S.theme='dark';applyTheme()">Gelap</button>
            <button class="k sm ${S.theme==='light'?'on':''}" onclick="S.theme='light';applyTheme()">Terang</button>
          </div>
        </div>
        <div class="sw-row">${ACCENTS.map(a=>`<button class="sw-dot ${S.accent===a[0]?'on':''}" onclick="setAccent('${a[0]}')" title="${a[0]}"><i style="background:${S.theme==='dark'?a[1]:a[2]}"></i></button>`).join('')}</div>
      </div>
      <div>
        <div class="sec-lbl"><span>Jendela &amp; Runtime</span></div>
        <div style="display:flex;flex-direction:column;gap:4px">
          ${toggleRow('Snap tepi layar','Seret ke kiri/kanan/atas',S.opt.snap,`S.opt.snap=S.opt.snap?0:1;renderSettings()`)}
          ${toggleRow('Swipe gesture trackpad','Atas: Task View · Bawah: Desktop · Kiri/Kanan: Window',S.opt.gesture,`S.opt.gesture=S.opt.gesture?0:1;renderSettings()`)}
          ${toggleRow('DockDroid 64-bit','Container app Android',S.opt.dd,`S.opt.dd=S.opt.dd?0:1;renderSettings();if(S.wins.droid)renderDroid()`)}
        </div>
      </div>
      <div class="ter">Acuan: Source of truth KADAR UI (kadar.src.html). Seluruh data pada prototype adalah data contoh.</div>
    </div>
  `;
}
function toggleRow(lbl,sub,on,code){
  return `<button class="tr tall" onclick="${code}">
    <span class="t"><span class="two">${lbl}<small>${sub}</small></span><small>${on?'On':'Off'}</small></span>
    ${on?`<i class="fill" style="clip-path:inset(0 0 0 0);${tint(100)}"><span class="t"><span class="two">${lbl}<small>${sub}</small></span><small>On</small></span></i>`:''}
  </button>`;
}

