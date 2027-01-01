/* ===== Window Manager (dengan animasi penuh!) ===== */
const wsEl=document.getElementById('ws');
const ghost=document.getElementById('snapGhost');

function createWin(id,rect,delayMs=0){
  const app=APPS[id];
  const el=document.createElement('section');
  el.className='win entering';
  el.id=`w-${id}`;
  el.style.left=rect.x+'px';el.style.top=rect.y+'px';
  el.style.width=rect.w+'px';el.style.height=rect.h+'px';
  if(delayMs)el.style.animationDelay=delayMs+'ms';
  setTimeout(()=>{el.classList.remove('entering');el.style.animationDelay=''},340+delayMs);

  el.innerHTML=`
    <header class="win-head">
      <div class="win-id">
        <span class="win-ico">${ico(app.ico,14)}</span>
        <span class="win-title">${app.title}</span>
        <span class="win-sub">${app.sub}</span>
      </div>
      <div class="win-ctl">
        <button class="wb" data-act="snapL" title="Snap kiri (Alt+←)">${ico('Left',12)}</button>
        <button class="wb" data-act="snapR" title="Snap kanan (Alt+→)">${ico('Right',12)}</button>
        <button class="wb" data-act="min" title="Minimize">${ico('Minus',12)}</button>
        <button class="wb" data-act="max" title="Maximize">${ico('Resize',12)}</button>
        <button class="wb cl" data-act="close" title="Tutup">${ico('Close',12)}</button>
      </div>
    </header>
    <div class="win-body ${id==='droid'?'flush':id==='settings'?'scroll':''}" id="b-${id}"></div>
    <div class="win-rs" title="Ubah ukuran"></div>
  `;
  wsEl.appendChild(el);

  const w={id,el,min:false,max:false,saved:null};
  S.wins[id]=w;
  if(!S.order.includes(id))S.order.push(id);

  el.addEventListener('pointerdown',()=>focusWin(id));
  el.querySelectorAll('.wb').forEach(b=>b.addEventListener('click',e=>{
    e.stopPropagation();
    const act=b.dataset.act;
    if(act==='min')minWin(id);
    else if(act==='max')toggleMax(id);
    else if(act==='close')closeWin(id);
    else if(act==='snapL')snapWin(id,'left');
    else if(act==='snapR')snapWin(id,'right');
  }));

  /* Drag + live snap */
  const head=el.querySelector('.win-head');
  head.addEventListener('dblclick',e=>{if(!e.target.closest('button'))toggleMax(id)});
  head.addEventListener('pointerdown',e=>{
    if(e.target.closest('button'))return;
    e.preventDefault();focusWin(id);
    const wsR=wsEl.getBoundingClientRect();
    let ox=e.clientX-el.offsetLeft,oy=e.clientY-el.offsetTop,snap=null;
    const onMove=ev=>{
      if(w.max){
        const ratio=(ev.clientX-wsR.left)/wsR.width;
        w.max=false;el.classList.remove('maximized');
        if(w.saved){el.style.width=w.saved.w+'px';el.style.height=w.saved.h+'px';ox=w.saved.w*cl(ratio,.15,.85)}
      }
      el.style.left=cl(ev.clientX-ox,-el.offsetWidth+100,wsR.width-100)+'px';
      el.style.top=cl(ev.clientY-oy,0,wsR.height-42)+'px';
      if(S.opt.snap){
        if(ev.clientX<24)snap='left';
        else if(ev.clientX>window.innerWidth-24)snap='right';
        else if(ev.clientY<16)snap='max';
        else snap=null;
        showGhost(snap);
      }
    };
    const onUp=()=>{
      document.removeEventListener('pointermove',onMove);
      document.removeEventListener('pointerup',onUp);
      showGhost(null);
      if(snap==='left')snapWin(id,'left');
      else if(snap==='right')snapWin(id,'right');
      else if(snap==='max')toggleMax(id);
    };
    document.addEventListener('pointermove',onMove);
    document.addEventListener('pointerup',onUp);
  });

  /* Resize */
  const rs=el.querySelector('.win-rs');
  rs.addEventListener('pointerdown',e=>{
    e.stopPropagation();e.preventDefault();focusWin(id);
    const sw=el.offsetWidth,sh=el.offsetHeight,sx=e.clientX,sy=e.clientY;
    const wsR=wsEl.getBoundingClientRect();
    const onMove=ev=>{
      el.style.width=cl(sw+(ev.clientX-sx),260,wsR.width-el.offsetLeft)+'px';
      el.style.height=cl(sh+(ev.clientY-sy),200,wsR.height-el.offsetTop)+'px';
    };
    const onUp=()=>{document.removeEventListener('pointermove',onMove);document.removeEventListener('pointerup',onUp)};
    document.addEventListener('pointermove',onMove);
    document.addEventListener('pointerup',onUp);
  });

  const ro=new ResizeObserver(()=>{
    if(id==='files'&&S.fview==='blocks')renderFiles(true);
    if(id==='weather')renderWeather();
  });
  ro.observe(el.querySelector('.win-body'));
  w.ro=ro;

  renderApp(id);
  focusWin(id);
}

function showGhost(mode){
  if(!mode){ghost.classList.remove('show');return}
  const r=wsEl.getBoundingClientRect(),g=6;
  const box=mode==='left'?{x:r.left,y:r.top,w:(r.width-g)/2,h:r.height}
    :mode==='right'?{x:r.left+(r.width+g)/2,y:r.top,w:(r.width-g)/2,h:r.height}
    :{x:r.left,y:r.top,w:r.width,h:r.height};
  ghost.style.left=box.x+'px';ghost.style.top=box.y+'px';
  ghost.style.width=box.w+'px';ghost.style.height=box.h+'px';
  ghost.classList.add('show');
}

function openApp(id,rect,keepOpen=false){
  if(!keepOpen)closeOverlays();
  const w=S.wins[id];
  if(w){
    w.min=false;w.el.classList.remove('hidden','minimizing','closing');
    w.el.classList.add('entering');
    setTimeout(()=>w.el.classList.remove('entering'),290);
    focusWin(id);
  }else{
    const wsR=wsEl.getBoundingClientRect(),d=APPS[id].def;
    const off=(Object.keys(S.wins).length%6)*22;
    const r=rect||{
      x:cl(Math.round((wsR.width-d.w)/2)+off-36,8,Math.max(8,wsR.width-d.w-8)),
      y:cl(Math.round((wsR.height-d.h)/2)+off-20,6,Math.max(6,wsR.height-d.h-6)),
      w:Math.min(d.w,wsR.width-12),
      h:Math.min(d.h,wsR.height-12),
    };
    createWin(id,r);
  }
  renderDek();
}
function openAllApps(){
  const ids=Object.keys(APPS);
  ids.forEach((id,i)=>{
    if(!S.wins[id])createWin(id,{x:0,y:0,w:320,h:240},i*28);
    else{S.wins[id].min=false;S.wins[id].el.classList.remove('hidden','minimizing','closing')}
  });
  S.selectedAll=false;
  syncSelection();
  setTimeout(()=>{arrangeTile();toast(`Membuka semua ${ids.length} app`)},60);
  renderDek();
}
function syncSelection(){
  document.querySelectorAll('#startGrid .tile, #allList .tr, #bgTiles .tile').forEach(el=>{
    el.classList.toggle('all-sel',S.selectedAll);
  });
}
function focusWin(id){
  const w=S.wins[id];if(!w)return;
  Object.values(S.wins).forEach(x=>x.el.classList.remove('focused'));
  w.el.classList.add('focused');
  w.el.style.zIndex=++S.topZ;
  S.focused=id;
  renderDek();
}
function minWin(id){
  const w=S.wins[id];if(!w||w.min)return;
  w.min=true;w.el.classList.add('minimizing');w.el.classList.remove('focused');
  setTimeout(()=>{if(w.min)w.el.classList.add('hidden');w.el.classList.remove('minimizing')},190);
  if(S.focused===id){
    const next=Object.values(S.wins).filter(x=>!x.min).sort((a,b)=>(+b.el.style.zIndex||0)-(+a.el.style.zIndex||0))[0];
    S.focused=next?next.id:null;
    if(next)next.el.classList.add('focused');
  }
  renderDek();
}
function minAll(){
  Object.keys(S.wins).forEach(id=>minWin(id));
  renderDek();
}
function restoreAll(){
  Object.values(S.wins).forEach(w=>{
    w.min=false;w.el.classList.remove('hidden','minimizing','closing');
    w.el.classList.add('entering');
    setTimeout(()=>w.el.classList.remove('entering'),280);
  });
  const top=Object.values(S.wins).sort((a,b)=>(+b.el.style.zIndex||0)-(+a.el.style.zIndex||0))[0];
  if(top)focusWin(top.id);
  renderDek();
}
function toggleShowDesktop(){
  const vis=Object.values(S.wins).some(w=>!w.min);
  if(vis){minAll();toast('Desktop ditampilkan (Alt+D untuk pulihkan)')}
  else if(Object.keys(S.wins).length){restoreAll();toast('Semua jendela dipulihkan')}
}
function closeAll(){
  const ids=Object.keys(S.wins);
  if(!ids.length)return;
  ids.forEach((id,i)=>setTimeout(()=>closeWin(id),i*35));
  toast(`Menutup ${ids.length} app`);
}
function cycleFocus(dir){
  const vis=Object.values(S.wins).filter(w=>!w.min);
  if(vis.length<2)return;
  const idx=Math.max(0,vis.findIndex(w=>w.id===S.focused));
  const next=vis[(idx+dir+vis.length)%vis.length];
  focusWin(next.id);
  showGesture(dir>0?`→ ${APPS[next.id].title}`:`← ${APPS[next.id].title}`);
}
function closeWin(id){
  const w=S.wins[id];if(!w)return;
  w.el.classList.add('closing');
  setTimeout(()=>{
    w.ro.disconnect();w.el.remove();
    delete S.wins[id];
    S.order=S.order.filter(x=>x!==id);
    if(S.focused===id){
      const next=Object.values(S.wins).filter(x=>!x.min).sort((a,b)=>(+b.el.style.zIndex||0)-(+a.el.style.zIndex||0))[0];
      S.focused=next?next.id:null;
      if(next)next.el.classList.add('focused');
    }
    renderDek();
    if(S.overlay==='tv')renderTV();
  },170);
}
function toggleMax(id){
  const w=S.wins[id];if(!w)return;
  const el=w.el,r=wsEl.getBoundingClientRect();
  el.classList.add('anim');setTimeout(()=>el.classList.remove('anim'),260);
  if(!w.max){
    w.saved={x:el.offsetLeft,y:el.offsetTop,w:el.offsetWidth,h:el.offsetHeight};
    w.max=true;el.classList.add('maximized');
    el.style.left='0px';el.style.top='0px';el.style.width=r.width+'px';el.style.height=r.height+'px';
  }else{
    w.max=false;el.classList.remove('maximized');
    if(w.saved){el.style.left=w.saved.x+'px';el.style.top=w.saved.y+'px';el.style.width=w.saved.w+'px';el.style.height=w.saved.h+'px'}
  }
  focusWin(id);
}
function snapWin(id,side){
  const w=S.wins[id];if(!w)return;
  const el=w.el,r=wsEl.getBoundingClientRect(),g=8;
  w.max=false;el.classList.remove('maximized');
  el.classList.add('anim');setTimeout(()=>el.classList.remove('anim'),260);
  const hw=Math.floor((r.width-g)/2);
  el.style.left=(side==='left'?0:hw+g)+'px';
  el.style.top='0px';el.style.width=hw+'px';el.style.height=r.height+'px';
  focusWin(id);
}
function arrangeTile(){
  const vis=Object.values(S.wins).filter(w=>!w.min);if(!vis.length)return;
  const r=wsEl.getBoundingClientRect(),g=8,n=vis.length;
  const cols=Math.ceil(Math.sqrt(n)),rows=Math.ceil(n/cols);
  const cw=Math.floor((r.width-(cols-1)*g)/cols),ch=Math.floor((r.height-(rows-1)*g)/rows);
  vis.forEach((w,i)=>{
    w.max=false;w.el.classList.remove('maximized');w.el.classList.add('anim');
    setTimeout(()=>w.el.classList.remove('anim'),260);
    w.el.style.left=(i%cols)*(cw+g)+'px';
    w.el.style.top=Math.floor(i/cols)*(ch+g)+'px';
    w.el.style.width=cw+'px';w.el.style.height=ch+'px';
  });
  toast(`${n} jendela dirapikan`);
}
function arrangeCascade(){
  const vis=Object.values(S.wins).filter(w=>!w.min);if(!vis.length)return;
  const r=wsEl.getBoundingClientRect();
  vis.forEach((w,i)=>{
    const d=APPS[w.id].def;
    w.max=false;w.el.classList.remove('maximized');w.el.classList.add('anim');
    setTimeout(()=>w.el.classList.remove('anim'),260);
    w.el.style.left=cl(20+i*28,0,r.width-260)+'px';
    w.el.style.top=cl(16+i*26,0,r.height-200)+'px';
    w.el.style.width=Math.min(d.w,r.width-40)+'px';
    w.el.style.height=Math.min(d.h,r.height-40)+'px';
    w.el.style.zIndex=++S.topZ;
  });
  toast('Susunan bertingkat');
}
function tileDefaultLayout(){
  const r=wsEl.getBoundingClientRect(),g=8;
  const lw=Math.round((r.width-g)*0.56),rw=r.width-lw-g;
  const th=Math.round((r.height-g)*0.50),bh=r.height-th-g;
  createWin('files',{x:0,y:0,w:lw,h:r.height},0);
  createWin('memory',{x:lw+g,y:0,w:rw,h:th},55);
  createWin('tasks',{x:lw+g,y:th+g,w:rw,h:bh},110);
  focusWin('files');
}

