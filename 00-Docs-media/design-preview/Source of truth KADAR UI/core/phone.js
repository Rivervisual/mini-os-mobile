/* KADAR Core — Native Phone Runtime Engine (Turnstile WP7, Gestures, Keyboard, HUD) */
class Phone{
 constructor(el,scr){Object.assign(this,{el,scr,lf:{},cq:'',cview:'list',qt:['Wifi','Bluetooth','Flashlight','Focus','RotateLock','Airplane','BatterySaver','Settings'],qx:0,qe:0,qs:0,hist:['wifi','ayu','12*8'],stack:[],pop:null,mo:0,al:null,evi:-1,fav:{},hidden:{},vid:0,vrec:0,shuf:0,rep:0,ri:-1,city:'Banda Aceh',cities:CITIES.slice(0,3),goal:8,bt_:0,known:new Set(['Rumah','Rumah 5G','Warkop Sebelah']),opt:{off:1,vib:1,ring:0,alarm:0,quiet:1,onlock:1,nPhone:1,nMsg:1,nTask:1,nBrave:0,pin:1,lockin:0,auto:1,dd:1},dur:900,left:612,run:0,tab:'timer',sw:47300,swRun:0,laps:[14200,31900],alarms:[[330,1],[1290,0]],num:'',pt:'dial',path:[],ms:[],fp:'',fcl:null,fsort:0,hr:15,cup:5,day:24,mem:-1,ex:'1250×3',tape:[['420+85','505'],['505×2','1010']],sy:0,q:'',sort:0,list:0,notes:[...NOTES],note:-1,tasks:TASKS.map(t=>[...t]),pd:23,pic:-1,song:0,pos:83,play:0,queue:0,bri:70,vol:55,sig:88,net:'Rumah',ev:0,zoom:1,face:0,shots:[8],set:'root',on:{Wifi:1,Bluetooth:0,Focus:0,RotateLock:1,Flashlight:0,Airplane:0,BatterySaver:0},bat:64,plug:0,call:null,mute:{},rec:RECENT.map(r=>[...r]),tv:0,bell:BELL(),grp:-1,nd:null,kb:0,pg:0,sh:0,cr:0,words:[...WORDS],mapp:'camera',tiles:TILES(),sel:0,reach:0,op:1,fn:'',fa:1,fb:0,fc:0,fm:[1,0,1],fv:60,tH:6,tM:30,pday:25,stab:0,pid:1,pe:0,pname:'',pnum:'',es:13,eh:2,evs:0,ow:0,alw:0,th:-1,draft:'',msgs:[['Ibu',2,[[0,'Jangan lupa makan'],[1,'Sudah Bu'],[0,'Nanti malam jadi makan di rumah?']]],['Budi Santoso',1,[[0,'Wifi kantor ganti, nanti saya kirim']]],['Ayu Lestari',0,[[1,'Besok call jam 10 ya'],[0,'Siap']]],['Dimas',0,[[0,'Kabelnya sudah saya beli']]]],ro:0,rst:0,recs:[['Rapat tim',754],['Ide lagu',96],['Catatan suara',38]],hdg:294,sq:'',lm:[['Brave','Globe',52,60],['Phone','Phone',41,120],['Music','Media',38,90],['Photos','Photos',23,45],['Notes','Notes',16,60]],mf:512,clips:[['ssh root@192.0.2.10',3,0],['Ferry leaves 08:00, book before Friday',14,0],['rivals.example/route/sabang',31,0],['555 0142',47,0],['Rice, eggs, chili, coffee',52,1]],cc:-1,ct:0,cb:100,bks:[['Photos','Photos',520,1],['Notes','Notes',2,1],['Settings','Settings',1,1],['Android apps','Android',2100,0]],bp:0,brun:0,ud:0,udr:0,rp:0,rs:'ring',tu:performance.now()-12000,pn:'',tries:5,po:0,rb:0,dead:'',stp:0,h12:0,tz:7,sp:''});el.tabIndex=-1;
  el.className='ph';el.innerHTML='<div class="bar"></div><div class="view"></div><button class="pill" data-a="home" aria-label="Start"></button>';this.v=el.children[1];
  el.addEventListener('pointerdown',e=>{if(this.settle)this.settle();cancelAnimationFrame(this.fr);const tl=this.scr==='start'&&e.target.closest('.tile');if(tl&&!KEEP)this.tilt(tl,e.clientX,e.clientY);const r=el.getBoundingClientRect(),y=e.clientY-r.top,edge=e.clientX-r.left<17?1:e.clientX-r.left>343?-1:0,top=y<30,d=!edge&&!top&&e.target.closest('[data-d]'),a=e.target.closest('[data-a]');this.p={x:e.clientX,y:e.clientY,a:a&&a.dataset.a,el:a,d:d&&d.dataset.d,m:0,edge,top};if(this.p.d){this.p.s=this.grab(this.p.d);this.p.sy=this.sy}if(this.p.a==='home'&&this.scr!=='lock')this.hold=setTimeout(()=>{if(this.p&&!this.p.m){this.p=null;this.tasksView()}},340);const l=!edge&&e.target.closest('[data-l]');if(l)this.hold=setTimeout(()=>{if(this.p&&!this.p.m){this.p=null;this.act(l.dataset.l,l)}},520);const h=e.target.closest('[data-hold]');if(h){const o=h.querySelector('.lay');this.hh=o.animate([{clipPath:'inset(0 100% 0 0)'},{clipPath:'inset(0 0% 0 0)'}],{duration:MO.hold.ms,fill:'forwards'});this.hh.onfinish=()=>this.act(h.dataset.hold,h)}el.setPointerCapture(e.pointerId)});
  el.addEventListener('pointermove',e=>{const p=this.p;if(!p)return;const dx=e.clientX-p.x,dy=e.clientY-p.y;if(Math.hypot(dx,dy)>6){p.m=1;this.untilt()}if(p.live)return p.live.to(p.live.prog(dx,dy));if(!p.g&&!KEEP&&Math.hypot(dx,dy)>12){p.g=1;const it=this.intent(p,dx,dy);if(it){clearTimeout(this.hold);if(p.live=this.grip(it))return p.live.to(p.live.prog(dx,dy))}}(p.pts??=[]).push([e.timeStamp,e.clientY]);const r=el.getBoundingClientRect();if(p.m&&p.d)this.drag(p.d,p.s,dx,dy,e.clientX-r.left)});
  el.addEventListener('pointerup',e=>{const p=this.p;this.p=null;clearTimeout(this.hold);this.unhold();this.untilt();if(!p)return;if(p.live)return p.live.end();const dx=e.clientX-p.x,dy=e.clientY-p.y,ky=p.a&&p.a.startsWith('k:');this.tp=[e.clientX,e.clientY];this.p0=this.tp;if(!p.m||ky&&!p.d&&Math.hypot(dx,dy)<26){if(p.a)this.act(p.a,p.el)}else if(p.a==='home')this.swipePill(dx,dy);else if(p.m&&p.d){const scr=this.scr;this.drop(p.d,p.s,dx,dy);const Q=(p.pts||[]).filter(q=>e.timeStamp-q[0]<100);if(this.scr===scr&&(p.d==='sc'||(p.d==='fv'||p.d.startsWith('nb'))&&!p.ax))this.fling(Q.length?(Q[0][1]-e.clientY)/Math.max(16,e.timeStamp-Q[0][0]):0)}else if(ky){if(dy>50){this.kb=0;this.draw()}}else if(p.a==='ban'){if(dy<-15)this.unring()}else if(p.top&&dy>30)this.quickOpen();else if(this.scr==='lock'&&dy<-70)this.slide('start');else if(this.scr==='quick'&&!p.d&&dy<-50)this.back();else if(p.edge&&dx*p.edge>27)this.back()});
  el.addEventListener('wheel',e=>{if(!this.max)return;e.preventDefault();this.scroll(this.sy+e.deltaY)},{passive:false});
  el.addEventListener('keydown',e=>{if(e.target!==el||!this.fld()||e.ctrlKey||e.metaKey)return;const k={Backspace:'bk',Enter:'en',ArrowLeft:'lt',ArrowRight:'rt',' ':'sp'}[e.key]||(e.key.length===1?e.key.codePointAt(0):0);if(k){e.preventDefault();this.kb=1;this.type(String(k))}});
  el.addEventListener('pointercancel',()=>{const p=this.p;this.p=null;clearTimeout(this.hold);this.unhold();this.untilt();if(p&&p.live)p.live.end(false)});
  el.addEventListener('keydown',e=>{const d={AudioVolumeUp:5,AudioVolumeDown:-5,PageUp:5,PageDown:-5}[e.key];if(d){e.preventDefault();this.hud(d)}});
  el.addEventListener('click',e=>{const h=!e.detail&&e.target.closest('[data-hold]');if(h)this.act(h.dataset.hold,h)});
  el.addEventListener('click',e=>{if(e.detail)return;const a=e.target.closest('[data-a]');if(a)this.act(a.dataset.a,a)});
  this.draw()}
 /* ---- GERAK: satu tempat untuk semua pindah layar ----
    draw() membandingkan rute lama dan baru, jadi tombol, geseran, dan timer tidak ada yang terlewat.
    Turnstile WP7, angka dari crates/os-ui/src/mini/turnstile.rs. */
 route(){const s=this.scr==='ctx'?'apps':this.scr,
  d={notes:()=>+(this.note>=0),photos:()=>+(this.pic>=0),settings:()=>+(this.set!=='root'),files:()=>this.path.length+(this.fp?1:0),person:()=>+!!this.pe,sms:()=>+(this.th>=0),music:()=>+!!this.queue,alarm:()=>+(this.rs!=='ring')}[s],
  t={clock:()=>['alarm','timer','stop'].indexOf(this.tab),phone:()=>['dial','who','log'].indexOf(this.pt),setup:()=>this.stp}[s];
  return{s,d:d?d():0,t:t?t():0,w:+(this.wait===s)}}
 /* asal → tujuan = nama gerak; '' berarti layarnya sama */
 kind(a,b){const s=a.s,n=b.s,sys=['alarm','timeup','ringing'],top=this.rec[0]&&this.rec[0][0];
  if(s===n&&a.w!==b.w)return a.w?'mode':'open';
  if(s===n&&n==='files'&&a.d!==b.d)return b.d>a.d?'into':'outof';
  if(s===n){if(a.d!==b.d)return n==='alarm'?(b.d?'lift':'rise'):b.d>a.d?'open':'back';
   return a.t===b.t?'':n==='setup'?(b.t>a.t?'next':'prev'):b.t>a.t?'tabNext':'tabPrev'}
  if(s==='gone'||n==='gone')return'dark';
  if(s==='editor')return'back';
  if(s==='boot')return'mode';
  if(sys.includes(n))return'rise';
  if(sys.includes(s))return'lift';
  if(n==='quick')return'panelIn';
  if(s==='quick'&&(n===this.from||n==='start'))return'panelOut';
  if(n==='recent')return s===top?'shrink':'tasks';
  if(s==='recent'&&n===top)return'expand';
  if(n==='search')return'pull';
  if(n==='edit')return'mode';
  if(n==='start')return s==='search'?'push':s==='apps'?'prev':s==='edit'?'mode':['lock','pinpad','setup'].includes(s)?'unlock':'back';
  if(s==='start'&&n==='apps')return'next';
  return s==='call'?'back':'open'}
 /* tempat kartu Task View, dalam ukuran layar 360×640 */
 card(i){const c=this.v.querySelector(`[data-cd="${i}"]`);if(!c)return;const o=this.el.getBoundingClientRect(),r=c.getBoundingClientRect(),k=o.width/360,s=r.width/k/360;
  return{at:`translate(${(r.left-o.left)/k}px,${(r.top-o.top)/k}px) scale(${s})`,rad:parseFloat(getComputedStyle(c).borderTopLeftRadius)/s+'px'}}
 ghost(top){this.el.querySelectorAll('.gh').forEach(g=>g.remove());const g=this.v.cloneNode(true);g.className='view gh';g.inert=true;this.el.insertBefore(g,top?this.v.nextSibling:this.v);return g}
 /* g = bayangan layar lama, v = layar baru */
 move(k,g,c){const v=this.v,P='perspective(1015px) rotateY(',turn=d=>({transform:`${P}${d}deg)`,opacity:0}),flat={transform:'none',opacity:1},front={transform:`${P}0deg)`,opacity:1},E=this.live?'linear':WP,
  show={opacity:1},hide={opacity:0},above={transform:'translateY(-100%)'},level0={transform:'translateY(0%)'},down={transform:'translateY(160px)',opacity:0},wipe={clipPath:'inset(0 0 100% 0)'},full={clipPath:'inset(0)'},
  inn=(kf,ms,delay=0)=>v.animate(kf,{duration:ms,delay,easing:E,fill:'backwards'}),
  out=(kf,ms,easing=E)=>g&&g.animate(kf,{duration:ms,easing,fill:'forwards'}),
  side=d=>({transform:`translateX(${d*100}%)`}),dir=/next|Next/.test(k)?1:-1,card={transformOrigin:'0 0'},whole={...card,transform:'translate(0px,0px) scale(1)',borderRadius:'0px'};
  if(k==='into'||k==='outof'){const b=v.querySelector('[data-body]'),h=v.querySelector('.hd'),z=this.zo;this.zo=null;if(!b)return;const ms=MO[k].ms,o={duration:ms,easing:WP};
   h&&h.animate([{opacity:0},{opacity:1}],o);
   return b.animate(k==='into'&&z?[{transformOrigin:'0 0',transform:`translate(${z.x}px,${z.y}px) scale(${z.w/b.offsetWidth},${z.h/b.offsetHeight})`,opacity:.2},{transformOrigin:'0 0',transform:'none',opacity:1}]:[{transform:`scale(${k==='into'?.94:1.08})`,opacity:0},{transform:'none',opacity:1}],o)}
  if(k==='open'){const i=this.hit;
   if(i>=0){const T=[...g.querySelectorAll('.tile')],m=x=>[x.offsetLeft+x.offsetWidth/2,x.offsetTop+x.offsetHeight/2],o=m(T[i]),D=T.map(x=>Math.hypot(m(x)[0]-o[0],m(x)[1]-o[1])),mx=Math.max(1,...D);
    T.forEach((x,n)=>x.animate([flat,{transform:'rotateY(-88deg)',opacity:0}],{duration:MO.tileOut.ms,delay:n===i?MO.tileOut.hit:D[n]/mx*MO.tileOut.spread,easing:E,fill:'both'}))}
   else out([front,turn(-88)],MO.page.ms);
   inn([turn(72),front],MO.appIn.ms,i>=0?MO.appIn.delay:MO.page.wait)}
  else if(k==='back'){out([front,turn(78)],MO.appOut.ms);
   if(this.scr==='start')v.querySelectorAll('.tile').forEach((x,i)=>x.animate([{transform:'rotateY(-78deg)',opacity:0},flat],{duration:MO.tileIn.ms,delay:MO.page.wait+i*MO.tileIn.step,easing:E,fill:'backwards'}));
   else inn([turn(-78),front],MO.appIn.ms,MO.page.wait)}
  else if(k==='next'||k==='prev'){out([side(0),side(-dir)],MO.pan.ms);inn([side(dir),side(0)],MO.pan.ms)}
  else if(k==='tabNext'||k==='tabPrev')inn([{transform:`translateX(${dir*40}px)`,opacity:0},flat],MO.tab.ms);
  else if(k==='pull'){out([show,show],MO.search.ms);inn([above,level0],MO.search.ms)}
  else if(k==='push')out([level0,above],MO.searchOut.ms);
  else if(k==='unlock'){out([level0,above],MO.lock.ms);inn([{transform:'scale(.94)'},{transform:'none'}],MO.lock.ms)}
  else if(k==='panelIn'){out([show,show],MO.quick.ms);inn([{transform:'translateY(-100%)'},{transform:'none'}],MO.quick.ms)}
  else if(k==='panelOut')out([{transform:'none'},{transform:'translateY(-100%)'}],MO.quickOut.ms);
  else if(k==='rise'){out([show,show],MO.rise.ms);inn([{transform:'translateY(100%)'},{transform:'none'}],MO.rise.ms)}
  else if(k==='lift')out([{transform:'none'},{transform:'translateY(-100%)'}],MO.lift.ms,'cubic-bezier(.4,0,1,1)');
  else if(k==='shrink'){const to=this.card(0);
   if(to){out([{...whole,translate:g.style.translate||'0px'},{...card,transform:to.at,borderRadius:to.rad,translate:'0px'}],MO.card.ms);inn([hide,show],MO.card.ms)}else out([show,hide],MO.card.ms)}
  else if(k==='expand'){out([show,hide],MO.card.ms);inn([{...card,transform:c.at,borderRadius:c.rad},whole],MO.card.ms)}
  else if(k==='tasks'){const o={transformOrigin:'50% 50%'};out([show,hide],MO.tasks.ms);inn([{...o,transform:'scale(1.12)',opacity:0},{...o,...flat}],MO.tasks.ms)}
  else if(k==='mode'){const o={transformOrigin:'50% 50%'};out([show,hide],MO.mode.ms);inn([{...o,transform:'scale(.96)',opacity:0},{...o,...flat}],MO.mode.ms)}
  else if(k==='dark')out([{filter:'brightness(1)',opacity:1},{filter:'brightness(0)',opacity:1,offset:.5},{filter:'brightness(0)',opacity:0}],MO.dark.ms,'linear');
  this.moving=[v,g].filter(Boolean).flatMap(e=>e.getAnimations({subtree:true})).filter(a=>a.constructor.name==='Animation');
  if(g)after(g)}
 /* ---- IKUT JARI: gerak yang sama, waktunya dipegang jari; dilepas sebelum jauh = batal ---- */
 intent(p,dx,dy){const s=this.scr,h=Math.abs(dx)>Math.abs(dy),quick=[()=>this.quickOpen(),(x,y)=>y/500],back=f=>[()=>this.back(),f],unlock=[()=>this.slide('start'),(x,y)=>-y/500],search=f=>[()=>this.act('open:search'),f];
  if(this.kb||this.pop||['alarm','timeup','gone','boot','setup','pinpad','ringing','editor'].includes(s))return;
  if(p.a==='home'){if(s==='lock')return!h&&dy<0?unlock:0;
   if(h)return dx<0?s!=='quick'&&[quick[0],x=>-x/300]:s!=='search'&&search(x=>x/300);
   return dy<0&&s!=='start'&&[()=>{this.reach=0;this.act('home')},(x,y)=>-y/240]}
  if(p.a==='ban'||p.a&&p.a.startsWith('k:'))return;
  if(p.edge)return h&&dx*p.edge>0&&!['lock','start'].includes(s)&&back(x=>x*p.edge/260);
  if(p.top)return!h&&dy>0&&!['lock','quick'].includes(s)&&quick;
  if(p.d&&p.d!=='sc')return;
  if(s==='lock')return!h&&dy<0&&unlock;
  if(s==='quick')return!h&&dy<0&&!this.qe&&(p.d!=='sc'||this.sy>=(this.max||0))&&back((x,y)=>-y/500);
  if(s==='start'){if(h&&dx<0)return[()=>this.act('open:apps'),x=>-x/360];return}
  if(s==='apps'&&h&&dx>0)return back(x=>x/360)}
 grip([run,prog]){const snap={...this,path:[...this.path],notes:[...this.notes],rec:[...this.rec]};delete snap.p;
  this.moving=null;this.live=1;run();this.live=0;const A=this.moving;if(!A||!A.length)return;
  A.forEach(a=>a.pause());const T=Math.max(...A.map(a=>a.effect.getComputedTiming().endTime)),g={n:0,v:0,t:performance.now(),prog};
  const seek=x=>{g.n=x;A.forEach(a=>a.currentTime=x*(T-1))};
  g.to=x=>{x=cl(x,0,1);const t=performance.now();g.v=(x-g.n)/Math.max(8,t-g.t);g.t=t;seek(x)};
  g.end=ok=>{if(performance.now()-g.t>80)g.v=0;if(ok===undefined)ok=g.v>.0015&&g.n>.08||g.n>.3&&g.v>-.0015;const from=g.n,d=+ok-from,ms=MO.settle.ms*Math.abs(d)+40;let t0,r;
   const done=()=>{cancelAnimationFrame(r);this.settle=null;if(ok)return A.forEach(a=>a.finish());
    A.forEach(a=>a.cancel());this.el.querySelectorAll('.gh').forEach(x=>x.remove());clearTimeout(this.wt);Object.assign(this,snap,{at:null,drawn:null,live:0,settle:(this._extFld?this._extFld():null)});this.draw()};
   const step=t=>{t0??=t;const k=Math.min(1,(t-t0)/ms);seek(from+d*(1-(1-k)**3));k<1?r=requestAnimationFrame(step):done()};
   this.settle=done;r=requestAnimationFrame(step)};
  seek(0);return g}
 /* ---- GULIR: meluncur setelah dilepas, melar di ujung lalu kembali ---- */
 rub(y){const m=this.max||0;this.ry=y<0?y*.35:y>m?m+(y-m)*.35:y;this.sy=cl(y,0,m);this.shift(this.ry)}
 shift(y){const e=this.v.querySelector('.sc');if(e)e.style.transform=`translateY(${-y}px)`}
 fling(v){cancelAnimationFrame(this.fr);if(KEEP)return this.scroll(this.sy);let y=this.ry??this.sy,last;const scr=this.scr;
  const step=t=>{if(this.scr!==scr)return;const dt=Math.min(32,t-(last??t-16));last=t;const m=this.max||0,o=y<0?y:y>m?y-m:0;
   if(o){v*=Math.exp(-dt/35);y+=v*dt-o*(1-Math.exp(-dt/90))}else{y+=v*dt;v*=Math.exp(-dt/325)}
   const done=Math.abs(v)<.02&&y>-.5&&y<m+.5;if(done)y=cl(y,0,m);this.ry=y;this.sy=cl(y,0,m);this.shift(y);if(!done)this.fr=requestAnimationFrame(step)};
  this.fr=requestAnimationFrame(step)}
 /* ---- ISI BERUBAH DI LAYAR YANG SAMA: baris merapat, bidang dan angka bergerak ---- */
 measure(){const o=this.el.getBoundingClientRect(),k=o.width/360||1,seen={},rows=new Map();
  for(const e of this.v.querySelectorAll('.tr,.lr,.tile,.sz')){if(e.closest('.sheet,.menu,.kbd'))continue;
   const l=e.getAttribute('aria-label'),w=document.createTreeWalker(e,4);let n;while(!l&&(n=w.nextNode())&&!n.data.trim());
   const name=(l?l.split(',')[0]:n?n.data:'').replace(/[\d:.%]+/g,'').trim(),id=name+'#'+(seen[name]=(seen[name]||0)+1),r=e.getBoundingClientRect();
   rows.set(id,{e,x:(r.left-o.left)/k,y:(r.top-o.top)/k,w:r.width/k,h:r.height/k})}
  return{rows,fill:[...this.v.querySelectorAll('[style*="clip-path"]')].map(e=>e.style.clipPath),big:[...this.v.querySelectorAll('.big')].map(e=>e.textContent)}}
 tween(a){const b=this.measure(),opt=ms=>({duration:ms,easing:WP});let moved=0;
  if([...b.rows.keys()].some(i=>a.rows.has(i))){
   b.rows.forEach((n,id)=>{const o=a.rows.get(id);if(!o){moved=1;return n.e.animate([{opacity:0,translate:'0px 12px'},{opacity:1,translate:'0px 0px'}],opt(MO.shift.ms))}
    const dx=o.x-n.x,dy=o.y-n.y;if(Math.abs(dx)<1&&Math.abs(dy)<1&&Math.abs(o.w-n.w)<1&&Math.abs(o.h-n.h)<1)return;moved=1;
    n.e.animate([{translate:`${dx}px ${dy}px`,scale:`${o.w/n.w} ${o.h/n.h}`,transformOrigin:'0 0'},{translate:'0px 0px',scale:'1 1',transformOrigin:'0 0'}],opt(MO.shift.ms))});
   a.rows.forEach((o,id)=>{if(this.kb||b.rows.has(id)||o.y>640||o.y+o.h<0)return;moved=1;const g=o.e.cloneNode(true);g.inert=true;g.removeAttribute('data-d');
    Object.assign(g.style,{position:'absolute',left:o.x+'px',top:o.y+'px',width:o.w+'px',height:o.h+'px',margin:0,zIndex:2,translate:'none'});this.el.append(g);
    g.animate([{opacity:1,translate:'0px 0px'},{opacity:0,translate:'-48px 0px'}],{duration:MO.gone.ms,fill:'forwards'}).onfinish=()=>g.remove()})}
  if(moved)return;
  const F=[...this.v.querySelectorAll('[style*="clip-path"]')];if(F.length===a.fill.length)F.forEach((e,i)=>{if(e.style.clipPath!==a.fill[i])e.animate([{clipPath:a.fill[i]},{clipPath:e.style.clipPath}],opt(MO.fill.ms))});
  const B=this.v.querySelectorAll('.big');if(this.acting&&B.length===a.big.length)B.forEach((e,i)=>{if(e.textContent!==a.big[i])e.animate([{opacity:.3,translate:'0px 10px'},{opacity:1,translate:'0px 0px'}],opt(MO.fill.ms))})}
 /* ---- TOMBOL VOLUME: kadar kecil di sisi tombol fisiknya ---- */
 hud(step,stay){const was=this.vh?this.vo:this.vol;this.vol=this.vo=cl(Math.round(this.vol+step),0,100);let e=this.vh;
  if(!e){e=this.vh=document.createElement('div');e.className='hud';e.dataset.d='hv';e.setAttribute('role','slider');e.setAttribute('aria-label','Volume');this.el.append(e);if(!KEEP)e.animate([{transform:'translateX(80px)'},{transform:'none'}],{duration:MO.hud.ms,easing:WP})}
  e.setAttribute('aria-valuenow',this.vol);e.innerHTML=level(`<span style="top:12px">${this.vol}</span><span style="bottom:12px">${ico('Volume',24)}</span>`,this.vol);
  if(!KEEP&&was!==this.vol)e.querySelector('.acc').animate([{clipPath:`inset(${100-was}% 0 0 0)`},{clipPath:`inset(${100-this.vol}% 0 0 0)`}],{duration:MO.fill.ms,easing:WP});
  clearTimeout(this.vt);if(!stay)this.vt=setTimeout(()=>{this.vh=null;if(KEEP)return e.remove();e.animate([{transform:'none'},{transform:'translateX(80px)'}],{duration:MO.hud.ms,easing:'ease-in',fill:'forwards'}).onfinish=()=>e.remove()},MO.hudShow.ms)}
 /* ---- TARIK TURUN DI START: ikon turun mengikuti jari, penuh berarti lepas untuk mencari ---- */
 puller(dy){let e=this.pl;if(dy<=0){if(e)e.remove();this.pl=null;return}
  if(!e){e=this.pl=document.createElement('div');e.className='puller';this.el.append(e)}
  const k=Math.min(1,dy/70);e.style.cssText=`position:absolute;z-index:6;left:152px;top:${-56+k*78+Math.max(0,dy-70)*.1}px;width:56px;height:56px;border-radius:var(--r-bulat);display:grid;place-items:center;pointer-events:none;opacity:${Math.min(1,k*1.6)};background:${k<1?`linear-gradient(to top,var(--acc) ${k*100}%,var(--card) 0)`:'var(--acc)'};color:${k>.55?'var(--on)':'var(--fg)'};transform:scale(${.7+k*.3})`;
  e.innerHTML=ico('Search',24)}
 /* ---- TILE miring ke arah jari ---- */
 tilt(t,x,y){const r=t.getBoundingClientRect();this.tl=t;t.style.transform=`perspective(600px) rotateX(${-((y-r.top)/r.height-.5)*12}deg) rotateY(${((x-r.left)/r.width-.5)*12}deg) scale(.97)`}
 untilt(){if(this.tl)this.tl.style.transform='';this.tl=null}
 grow(el){this.hit=el&&el.classList.contains('tile')?[...this.v.querySelectorAll('.tile')].indexOf(el):-1;this.draw()}
 toStart(){this.scr='start';this.kb=0;this.draw()}
 tasksView(){if(this.scr==='recent')return;this.scr='recent';this.tv=0;this.kb=0;this.draw()}
 scroll(y){this.sy=cl(y,0,this.max||0);const e=this.v.querySelector('.sc');if(e)e.style.transform=`translateY(${-this.sy}px)`}
 slide(to){this.scr=to;this.sy=0;this.draw()}
 quickOpen(){if(['quick','lock','alarm','timeup','pinpad','setup','gone','boot','ringing'].includes(this.scr))return;this.from=this.scr;this.kb=0;this.qx=0;this.qe=0;this.sy=0;this.scr='quick';this.draw()}
 back(){if(this.pop){this.pop=null;return this.draw()}if(this._extBack&&this._extBack())return;if(['lock','start','alarm','timeup','gone','boot','ringing'].includes(this.scr))return;if(this.scr==='setup'&&this.stp){this.stp--;return this.draw()}if(this.kb){this.kb=0;return this.draw()}if(this.scr==='editor'){this.scr=this.E?this.E.from:'start';this.bk=1}else if(this.scr==='quick')this.scr=this.from||'start';else if(this.scr==='call')this.scr=this.cfrom||'phone';else if(this.scr==='notes'&&this.note>=0){if(!this.notes[this.note].trim())this.notes.splice(this.note,1);this.note=-1}else if(this.scr==='photos'&&this.pic>=0)this.pic=-1;else if(this.scr==='settings'&&this.set!=='root')this.set='root';else if(this.scr==='files'&&(this.ms.length||this.fp||this.path.length)){if(this.ms.length)this.ms=[];else if(this.fp)this.fp='';else this.path.pop()}else if(this.scr==='person'&&this.pe)this.pe=0;else if(this.scr==='sms'&&this.th>=0){if(!this.msgs[this.th][2].length)this.msgs.splice(this.th,1);this.th=-1;if(this.thx){this.thx=0;this.scr=this.stack.pop()||'sms';this.bk=1}}else if(this.stack.length){this.scr=this.stack.pop();this.bk=1}else return this.toStart();this.draw()}
 grab(d){if(d==='sc')return this.sy;if(d==='ah')return this.tH;if(d==='am')return this.tM;if(d==='hv')return this.vol;if(d==='kc')return this.cr;if(d in this&&typeof this[d]==='number')return this[d];if(d.startsWith('tk'))return this.tasks[+d[2]][1];if(d.startsWith('lm'))return this.lm[+d[2]][3];return d==='timer'?this.now():d==='water'?this.cup:d.startsWith('al')?this.alarms[+d[2]][0]:0}
 drag(d,s,dx,dy,x){const p=this.p,ax=p.ax??(p.ax=Math.abs(dx)>Math.abs(dy));if(d.startsWith('st'))return;if(d==='sc'){if(this.scr==='start'&&s===0&&!ax)this.puller(dy);return this.rub(s-dy)}if(d==='vp'){this.vp=cl(Math.round(s+dx/12),0,11);return this.draw()}if(d==='hv'){this.vol=s;return this.hud(-dy/2)}
  if(d==='fv'){if(!ax)return this.rub(p.sy-dy);this.fv=cl(s+dx/3.4,0,100);return this.draw()}
  if(d==='ah'||d==='am'){const k=d==='ah'?'tH':'tM';this[k]=cl(Math.round(s+dx/(d==='ah'?12:5)),0,d==='ah'?23:59);return this.draw()}
  if(d==='tH'||d==='tM'){const m=d==='tH'?23:59;this[d]=cl(Math.round(s-dy/(d==='tH'?10:5)),0,m);return this.draw()}
  if(d==='es'){this.es=cl(Math.round(s+dy/25),7,22-this.eh);return this.draw()}if(d==='eh'){this.eh=cl(Math.round(s+dy/25),1,22-this.es);return this.draw()}
  if(d.startsWith('mv')||d.startsWith('qm')){const e=this.v.querySelector(`[data-d="${d}"]`);if(e){e.style.translate=`${dx}px ${dy}px`;e.style.zIndex=3}return}
  if(d==='tz'){this.tz=cl(Math.round(s+dx/14),-12,14);return this.draw()}
  if(d==='hdg'){this.hdg=s-dx/3;return this.draw()}
  if(d.startsWith('lm')){const k=+d[2];if(!ax)return;this.lm[k][3]=cl(Math.round((s+dx/340*180)/5)*5,15,180);return this.draw()}
  if(d==='mf'){this.mf=cl(Math.round((s-dy*3)/32)*32,128,1024);return this.draw()}
  if(d==='ct'){this.ct=cl(s+dy/4.2,0,this.cb-15);return this.draw()}if(d==='cb'){this.cb=cl(s+dy/4.2,this.ct+15,100);return this.draw()}
  if(d==='rp'){this.rp=cl(-dy/3.2,0,100);return this.draw()}if(d==='po'||d==='rb'){this[d]=cl(s+dx/3.2,0,100);return this.draw()}
  if(d.startsWith('nb')){if(!ax)return this.rub(p.sy-dy);this.nd=[d,cl(1+dx/160,0,1)];return this.draw()}
  if(d==='tv'){const t=this.v.querySelector('[data-tv]'),c=this.v.querySelector(`[data-cd="${this.tv}"]`);if(ax)t.style.transform=`translateX(${dx-this.tv*205}px)`;else if(c)c.style.transform=`translateY(${Math.min(dy,dy/6)}px)`;return}
  if(d==='tb'){const b=[...this.v.querySelectorAll('[data-sg]')].find(e=>{const r=e.getBoundingClientRect(),o=this.el.getBoundingClientRect().left;return x>=r.left-o-2&&x<=r.right-o+2});if(b&&b.dataset.sg>=0&&+b.dataset.sg!==this.tv)this.snap(+b.dataset.sg);return}
  if(d==='kc'){this.cr=cl(s+Math.round(dx/6),0,this.fldText().length);return this.draw()}
  if(d==='bri'||d==='vol')this[d]=cl(Math.round(s+(this.scr==='quick'?-dy/2.5:dx/1.68)),0,100);else if(d==='ev')this.ev=cl(Math.round((s-dy/70)*10)/10,-2,2);else if(d==='pos')this.pos=cl(s+dx/360*SONGS[this.song][2],0,SONGS[this.song][2]);else if(d==='pd'){this.pd=cl(Math.floor((x-12)/14),0,23);this.pic=-1}else if(d.startsWith('tk'))this.tasks[+d[2]][1]=cl(Math.round((s+dx/3.2)/10)*10,0,100);else
  if(d==='timer'){this.run=0;this.left=cl(Math.round((s-dy*6)/30)*30,0,3600);this.dur=Math.max(this.left,60)}
  else if(d==='water')this.cup=cl(Math.round(s-dy*this.goal/512),0,this.goal);else if(d==='hour')this.hr=cl(Math.round(x/360*23),0,23);else if(d.startsWith('al'))this.alarms[+d[2]]=[cl(Math.round((s+dx*4)/5)*5,0,1435),1,this.alarms[+d[2]][2]];this.draw()}
 drop(d,s,dx,dy){if(d.startsWith('st')){if(Math.abs(dy)>24&&Math.abs(dy)>Math.abs(dx))this.liveFlip(+d.slice(2),dy<0?1:-1);else if(dx<-43)this.act('open:apps');return}if(d==='sc'&&this.scr==='quick'&&s===0&&dy>55&&Math.abs(dy)>Math.abs(dx))return this.do_qx(1);if(d.startsWith('qm')){const i=+d.slice(2),x=this.p0[0],y=this.p0[1],j=[...this.v.querySelectorAll('[data-d^=qm]')].findIndex((e,k)=>{const r=e.getBoundingClientRect();return k!==i&&x>=r.left&&x<=r.right&&y>=r.top&&y<=r.bottom});if(j>=0){const[t]=this.qt.splice(i,1);this.qt.splice(j,0,t);this.qs=j}return this.draw()}if(d==='sc'&&this.scr==='start'){if(Math.abs(dx)>Math.abs(dy)){if(dx<-43)this.act('open:apps')}else{this.puller(0);if(dy>=70&&s===0)this.act('open:search')}return}
  if(d.startsWith('mv')){const i=+d.slice(2),o=this.el.getBoundingClientRect(),x=this.p0[0],y=this.p0[1],j=[...this.v.querySelectorAll('[data-d^=mv]')].findIndex((e,k)=>{const r=e.getBoundingClientRect();return k!==i&&x>=r.left&&x<=r.right&&y>=r.top&&y<=r.bottom});if(j>=0){const T=this.tiles[j],r=this.v.querySelectorAll('[data-d^=mv]')[j].getBoundingClientRect(),mid=Math.abs(x-r.left-r.width/2)<r.width*.2&&Math.abs(y-r.top-r.height/2)<r.height*.2;
   if(mid&&T[3]===this.tiles[i][3]){const m=this.tiles[i],list=t=>t[4]||[t.slice(0,3)];T[4]=[...list(T),...list(m)];T[5]=0;this.tiles.splice(i,1);this.sel=this.tiles.indexOf(T);this.lf={};this.draw();return this.toast('Stacked. Swipe it up or down','OK')}
   const[t]=this.tiles.splice(i,1);this.tiles.splice(j,0,t);this.sel=j;this.lf={}}return this.draw()}if(d==='rp'){if(this.rp>=95){if(this.scr==='ringing'){this.rp=0;return this.answer()}if(this.scr==='alarm')this.rs='stopped';else{this.left=this.dur;this.run=0;this.scr='clock';this.tab='timer'}}this.rp=0;return this.draw()}
  if(d==='po'||d==='rb'){if(this[d]>=95){this.dead=d;this.scr='gone'}this.po=this.rb=0;return this.draw()}if(d.startsWith('nb')&&this.nd){const gone=this.nd[1]<=.3;this.nd=null;if(gone){const[i,j]=d.slice(2).split('.');this.bell[i][2].splice(j,1);if(!this.bell[i][2].length){this.bell.splice(i,1);this.grp=-1}}this.draw()}
  if(d==='tv'){const ax=Math.abs(dx)>Math.abs(dy);if(!ax&&dy<-80)this.close([this.rec[this.tv]]);else this.snap(this.tv+(ax&&Math.abs(dx)>40?-Math.sign(dx)*Math.max(1,Math.round(Math.abs(dx)/205)):0),ax?dx:0)}}
 snap(n,dx=0){const from=dx-this.tv*205;this.tv=cl(n,0,Math.max(0,this.rec.length-1));this.draw();const t=this.v.querySelector('[data-tv]');if(t&&!KEEP)t.animate([{transform:`translateX(${from}px)`},{transform:`translateX(${-this.tv*205}px)`}],{duration:MO.snap.ms,easing:WP})}
 /* tutup app: kartunya terbang, ruasnya di bilah RAM mengempis */
 close(L){if(!L.length)return;const o=this.el.getBoundingClientRect(),old={},x0=-this.tv*205;this.v.querySelectorAll('[data-sk]').forEach(e=>old[e.dataset.sk]=e.style.flexGrow);
  const fly=KEEP?[]:[...this.v.querySelectorAll('[data-cd]')].filter(c=>L.includes(this.rec[c.dataset.cd])).map(c=>{const r=c.getBoundingClientRect(),g=c.cloneNode(true);g.removeAttribute('data-a');Object.assign(g.style,{left:r.left-o.left+'px',top:r.top-o.top+'px',transform:'none',zIndex:7});return g});
  this.rec=this.rec.filter(r=>!L.includes(r));this.tv=cl(this.tv,0,Math.max(0,this.rec.length-1));this.draw();if(KEEP)return;
  fly.forEach((g,i)=>{this.el.append(g);g.animate([{transform:'none',opacity:1},{transform:'translateY(-520px)',opacity:0}],{duration:MO.close.ms,delay:i*MO.close.step,easing:'cubic-bezier(.4,0,1,1)',fill:'both'}).onfinish=()=>g.remove()});
  const t=this.v.querySelector('[data-tv]');if(t&&this.rec.length)t.animate([{transform:`translateX(${x0+205}px)`},{transform:`translateX(${-this.tv*205}px)`}],{duration:MO.reflow.ms,easing:WP});
  this.v.querySelectorAll('[data-sk]').forEach(e=>{if(old[e.dataset.sk]!==undefined)e.animate([{flexGrow:old[e.dataset.sk]},{flexGrow:e.style.flexGrow}],{duration:MO.ram.ms,easing:WP})})}
 clear(){const g=KEEP?null:this.ghost(1);this.bell=[];this.grp=-1;this.quiet=1;this.draw();this.quiet=0;if(!g)return;g.querySelectorAll('.tr').forEach((r,i)=>{r.lastElementChild.animate([{},{clipPath:'inset(0 100% 0 0)'}],{duration:MO.clearRow.ms,delay:i*MO.clearRow.step,easing:WP,fill:'both'});r.animate([{opacity:1},{opacity:0}],{duration:MO.clearFade.ms,delay:MO.clearFade.delay+i*MO.clearRow.step,fill:'both'})});const n=MO.clearFade.delay+g.querySelectorAll('.tr').length*MO.clearRow.step;g.animate([{opacity:1},{opacity:0}],{duration:MO.clearAll.ms,delay:n,fill:'both'}).onfinish=()=>g.remove()}
 /* kartu melayang: isinya surut selama ia tampil */
 ring(i,t,b,to){this.unring(1);const e=document.createElement('div');e.className='ban';e.innerHTML=track(`${ico(i,24)}<span class="two">${t}<small>${b}</small></span>`,100,64,{at:`data-a="ban:${to}"`});this.el.append(e);this.ban=e;if(!KEEP){e.animate([{transform:'translateY(-110px)'},{transform:'none'}],{duration:MO.banIn.ms,easing:WP});e.querySelector('.lay').animate([{clipPath:'inset(0 0% 0 0)'},{clipPath:'inset(0 100% 0 0)'}],{duration:MO.banShow.ms,delay:MO.banIn.ms,fill:'both'})}this.bt=setTimeout(()=>this.unring(),MO.banIn.ms+MO.banShow.ms)}
 unring(now){const e=this.ban;if(!e)return;this.ban=null;clearTimeout(this.bt);this.lb=performance.now();if(KEEP||now)return e.remove();e.animate([{transform:'none'},{transform:'translateY(-110px)'}],{duration:MO.banOut.ms,easing:'ease-in',fill:'forwards'}).onfinish=()=>e.remove()}
 /* ketik */
 fld(){return this.scr==='editor'&&this.fk?{t:this.f[this.fk],max:40,put:x=>this.f[this.fk]=x}:this.scr==='notes'&&this.note>=0?{t:this.notes[this.note],max:500,put:x=>this.notes[this.note]=x}:this.scr==='apps'?{t:this.q,max:30,put:x=>{this.q=x;this.sy=0}}:this.scr==='search'?{t:this.sq,max:30,put:x=>{this.sq=x;this.sy=0}}:this.scr==='contacts'||this.scr==='phone'&&this.pt==='who'?{t:this.cq,max:30,put:x=>{this.cq=x;this.sy=0}}:this.scr==='settings'&&this.set==='find'?{t:this.stq,max:30,put:x=>{this.stq=x;this.sy=0}}:this.scr==='sms'&&this.th>=0?{t:this.draft,max:160,put:x=>this.draft=x}:this.scr==='form'?{t:this.fn,max:24,put:x=>{this.fn=x;this.sy=0}}:this.scr==='person'&&this.pe?{t:this.pname,max:30,put:x=>this.pname=x}:(this._extFld?this._extFld():null)}
 fldText(){return(this.fld()||{t:''}).t}
 kbOn(){const was=this.kb;this.kb=1;this.draw();this.el.focus({preventScroll:true});const k=this.v.querySelector('.kbd');if(k&&!was&&!KEEP)k.animate([{transform:'translateY(282px)'},{transform:'none'}],{duration:MO.kb.ms,easing:WP})}
 pre(){return this.fldText().slice(0,this.cr).match(/[\p{L}']*$/u)[0]}
 // Peluang huruf berikutnya dan tiga kata teratas, dari daftar kata yang cocok dengan awalan.
 pred(){const p=this.pre().toLowerCase(),L=(this.scr==='apps'?APPS.map(a=>[a[0],a[3]]):this.scr==='search'?this.items().map(x=>[x[2].split(' ')[0],1]).filter((x,i,a)=>a.findIndex(y=>y[0]===x[0])===i):this.words.map((w,i)=>[w,1/(i+6)])).filter(([w])=>w.toLowerCase().startsWith(p)&&w.length>p.length).sort((a,b)=>b[1]-a[1]),n={};for(const[w,v]of L){const c=w[p.length].toLowerCase();n[c]=(n[c]||0)+v}return{p,n,m:Math.max(...Object.values(n),1e-9),top:L.slice(0,3)}}
 type(k){const f=this.fld();if(!f)return;let t=f.t,c=cl(this.cr,0,t.length);const ins=x=>{if(t.length+x.length>f.max)return;t=t.slice(0,c)+x+t.slice(c);c+=x.length};
  if(k==='sh')this.sh=(this.sh+1)%3;else if(k==='pg')this.pg=this.pg?0:1;else if(k==='mo')this.pg=this.pg===1?2:1;else if(k==='lt')c=Math.max(0,c-1);else if(k==='rt')c=Math.min(t.length,c+1);
  else if(k==='bk'){if(c){t=t.slice(0,c-1)+t.slice(c);c--}}else if(k==='sp')ins(' ');else if(k==='en'){if(this._extEnter&&this._extEnter())return;if(this.scr==='apps'||this.scr==='search'){const a=this.v.querySelector('.sc [data-a]');this.kb=0;return a?this.act(a.dataset.a,a):this.draw()}if(this.scr==='sms')return this.act('sm:send');if(['form','person','editor'].includes(this.scr)){this.kb=0;return this.draw()}ins('\n')}
  else if(k[0]==='w'){const w=this.pred().top[+k[1]];if(w){const n=this.pre().length;t=t.slice(0,c-n)+t.slice(c);c-=n;ins(w[0]+' ')}}
  else if(k==='+'){this.words.unshift(this.pre());ins(' ')}
  else{const x=String.fromCodePoint(+k);ins(x);if(this.sh===1)this.sh=0}
  f.put(t);this.cr=c;if(this.sh<2&&!['sh','lt','rt'].includes(k)&&this.scr==='notes')this.sh=/(^|\n|[.!?] )$/.test(t.slice(0,c))?1:0;this.draw();this.el.focus({preventScroll:true})}
 kbd(){if(!this.kb||!this.fld())return'';const P=this.pred(),L=this.fldText().length,U=30.5,G=5,cap=this.sh&&!this.pg,B=(a,x,y,w,l,o={})=>`<button class="ky ${o.c||''}" data-a="k:${a}" ${o.d||''} aria-label="${o.n||esc(l)}" style="left:${x}px;top:${y}px;width:${w}px;--tn:${mix(34)};${o.s||''}">${o.h?`<i style="height:${o.h}%"></i>`:''}${o.x||''}<span>${l}</span></button>`;let o='',y=48;
  ROWS[this.pg].forEach((r,i)=>{const n=r.length,W=n*U+(n-1)*G;let x=(360-W)/2;const side=Math.max(x-G*2,U);for(const c of r){const q=cap?c.toUpperCase():c;o+=B(q.codePointAt(0),x,y,U,esc(q),{c:'ch',h:this.pg?0:(P.n[c]||0)/P.m*100});x+=U+G}
   if(i===2)o+=(this.pg?B('mo',G,y,side,this.pg===1?'~[<':'123',{n:'More symbols',s:'font-size:14px'}):B('sh',G,y,side,ico('Shift',24),{n:'Shift',h:this.sh*50,s:this.sh?'':''}))+B('bk',360-G-side,y,side,ico('Backspace',24),{n:'Delete'});y+=49});
  const w=U*2,sp=360-G*6-w*2-U*2;let x=G;for(const[k,W,l,z]of[['pg',w,this.pg?'abc':'?123',{n:'Numbers and symbols',s:'font-size:14px'}],[44,U,',',{c:'ch'}],['sp',sp,'',{n:'Space. Drag to move the cursor',d:'data-d="kc"',x:`<i style="right:auto;height:4px;width:${L?this.cr/L*100:0}%;background:var(--acc)"></i>`}],[46,U,'.',{c:'ch'}],['en',w,ico(this.scr==='apps'?'Right':'Enter',24),{n:'Enter',s:'background:var(--acc);color:var(--on)'}]]){o+=B(k,x,y,W,l,z);x+=W+G}
  const T=P.top;return`<div class="kbd"><div style="position:absolute;left:5px;right:5px;top:5px;height:38px;display:flex;gap:4px">${T.map(([w,v],i)=>`<button data-a="k:w${i}" style="flex:${v*1e3} 1 0;min-width:72px;border-radius:var(--r-petak);text-align:center;font-size:16px;overflow:hidden;${tint([82,34,20][i])}">${esc(cap&&!P.p?w[0].toUpperCase()+w.slice(1):w)}</button>`).join('')||(P.p&&this.scr==='notes'?`<button data-a="k:+" style="flex:1;border-radius:var(--r-petak);background:var(--card);padding:0 14px;font-size:14px;display:flex;align-items:center;gap:8px">${ico('Plus',20)} Remember “${esc(this.pre())}”</button>`:`<span class="q" style="flex:1;padding:10px 8px;font-size:14px">${this.scr==='apps'?'No app starts with that':''}</span>`)}<button data-a="kh" aria-label="Hide keyboard" style="width:44px;display:grid;place-items:center;color:var(--sec)">${ico('Down',24)}</button></div>${o}</div>`}
 text(){const t=esc,x=this.fldText();return this.kb?`${t(x.slice(0,this.cr))}<b class="cr">\u2060</b>${t(x.slice(this.cr))}`:t(x)}
 now(){return this.run?Math.max(0,this.left-(performance.now()-this.run)/1000):this.left}
 swNow(){return this.sw+(this.swRun?performance.now()-this.swRun:0)}
 act(a,el){const[c,v]=a.split(':'),t=performance.now();this.acting=1;
  if(this.ban&&c!=='k')this.unring();
  if(this['do_'+c])return this['do_'+c](v,el);
  if(c==='ui'){if(v==='undo'){const u=this.undo;this.untoast(1);this.undo=null;if(u)u();return this.draw()}this.op=v==='open'?1:0;this.draw();if(this.op)this.rise();return}
  if(c==='st'){this.stab=+v;return this.draw()}
  if(c==='menu'){this.mapp=v;this.scr='ctx';this.op=1;this.draw();return this.rise()}
  if(c==='te'&&v==='u'){const t=this.tiles[this.sel];if(t&&t[4]){const L=t[4].map(m=>[...m,t[3]]).filter(m=>!this.tiles.some((o,j)=>j!==this.sel&&!o[4]&&o[0]===m[0]));this.tiles.splice(this.sel,1,...(L.length?L:[[...t[4][0],t[3]]]));this.lf={}}return this.draw()}
  if(c==='te'){if(v[0]==='s')this.sel=+v.slice(1);else if(v==='r'){const t=this.tiles[this.sel];t[3]={1:2,2:4,4:8,8:1}[t[3]]}else if(v==='x'){const i=this.sel,[t]=this.tiles.splice(i,1);this.sel=Math.max(0,i-1);this.draw();return this.toast(t[1]+' removed from Start','Undo',()=>{this.tiles.splice(i,0,t);this.sel=i})}else{this.sel=+v;this.scr='edit'}return this.draw()}
  if(c==='fm'){const n=+v.slice(1);if(v==='a')this.fa^=1;else if(v==='b')this.fb^=1;else if(v[0]==='c')this.fc=n;else if(v[0]==='m')this.fm[n]^=1;else if(v[0]==='o')this.ow=n;else if(v==='w')this.alw^=1;else if(v[0]==='d')this.pday=n;else if(v==='save'){this.kb=0;this.toStart();return this.toast('Alarm saved','OK')}return this.draw()}
  if(c==='pr'){const P=PEOPLE[this.pid];if(v==='edit'){this.pe=1;this.pname=P[0];this.pnum=P[1];this.cr=this.pname.length}else if(v==='save'){P[0]=this.pname.trim();this.pe=0;this.kb=0}else if(v==='del'){this.pe=0;this.kb=0;this.draw();return this.toast(P[0]+' deleted','Undo',()=>{})}else{this.num=P[1].replace(' ','');return this.act('call')}return this.draw()}
  if(c==='evt'){this.toStart();return this.toast('Added at '+p2(this.es)+':00','OK')}
  if(c==='tk'&&this.scr==='tst'){const i=+v,[t]=this.tasks.splice(i,1);this.draw();return this.toast('Task deleted','Undo',()=>this.tasks.splice(i,0,t))}
  if(c==='sm'){this.thx=0;if(v==='send'){if(this.draft.trim()){this.msgs[this.th][2].push([1,this.draft.trim()]);this.draft='';this.cr=0}return this.draw()}this.th=+v.slice(1);this.msgs[this.th][1]=0;this.draft='';this.cr=0;return this.grow(el)}
  if(c==='rc'){if(this.ro){this.recs.unshift(['Recording '+(this.recs.length+1),Math.max(1,Math.round((t-this.rst)/1000))]);this.ro=0}else{this.ro=1;this.rst=t}return this.draw()}
  if(c==='sr'){const x=v.slice(1);if(v[0]==='p'){this.num=PEOPLE[x][1].replace(' ','');this.pt='dial';return this.act('open:phone',el)}if(v[0]==='n'){this.scr='notes';this.kb=0;return this.act('note:'+x,el)}this.set=x;this.scr='settings';this.kb=0;return this.grow(el)}
  if(c==='rs'){const n=this.mf;let f=2048-594-this.rec.reduce((a,r)=>a+r[3],0);[...this.rec].reverse().forEach(r=>{if(r[3]&&!r[4]&&f<n){f+=r[3];this.rec.splice(this.rec.indexOf(r),1)}});return this.draw()}
  if(c==='cl'){const i=+v.slice(1);if(v==='x')this.clips=this.clips.filter(x=>x[2]);else if(v[0]==='p')this.clips[i][2]^=1;else this.cc=i;if(v[0]!=='c')this.cc=-1;return this.draw()}
  if(c==='sn'){this.ct=0;this.cb=100;if(this.pedit){this.pedit=0;this.scr=this.stack.pop()||'photos';this.bk=1;this.draw();return this.toast(v==='save'?'Saved a copy':'Ready to share','OK')}this.toStart();return this.ring('Scan',v==='save'?'Screenshot saved':'Ready to share','In Photos','photos')}
  if(c==='bk'){if(v==='go'){this.brun=1;this.bp=0}else if(v==='done'){this.brun=0;this.bp=0}else this.bks[v][3]^=1;return this.draw()}
  if(c==='ud'){if(v==='go'&&!this.ud){this.udr=1;this.ud=1}else if(v==='boot'){this.ud=0;this.dead='rb';this.scr='gone'}else if(v==='undo'){this.dead='rb';this.scr='gone'}return this.draw()}
  if(c==='rg'){this.rp=0;if(v==='snooze')this.rs='snoozed';else if(v==='stop')this.rs='stopped';else if(v==='again')this.rs='ring';else{this.left=v==='more'?60:this.dur;if(v==='more')this.dur=60;this.run=t;this.scr='clock';this.tab='timer'}return this.draw()}
  if(c==='pn'){this.pn=v==='x'?this.pn.slice(0,-1):(this.pn+v).slice(0,6);if(this.pn.length===6){if(this.pn==='123456'){this.pn='';this.tries=5;return this.toStart()}this.pn='';this.tries=Math.max(0,this.tries-1);this.draw();if(!KEEP)this.v.animate([{transform:'translateX(-12px)'},{transform:'translateX(12px)'},{transform:'translateX(-8px)'},{transform:'none'}],{duration:MO.pin.ms});return}return this.draw()}
  if(c==='pw'){this.po=this.rb=0;this.scr='boot';this.draw();clearTimeout(this.bo);this.bo=setTimeout(()=>{if(this.scr==='boot'){this.scr='lock';this.draw()}},MO.boot.ms);return}
  if(c==='sp'){this.sp=v==='x'?this.sp.slice(0,-1):(this.sp+v).slice(0,6);return this.draw()}
  if(c==='su'){if(v[0]==='l')this.h12=+v[1];else{if(+v>0&&this.stp===4){this.stp=0;this.sp='';return this.toStart()}if(+v>0&&this.stp===3&&this.sp.length<6)this.sp='';this.stp=cl(this.stp+ +v,0,4)}return this.draw()}
  if(c==='ban')return this.act('open:'+v,el);
  if(this.scr==='search'&&this.sq.trim()&&(c==='open'||c==='sr'||c==='card')){const t=this.sq.trim();this.hist=[t,...this.hist.filter(x=>x!==t)].slice(0,3)}
  if(c==='open'&&(v==='contacts'||v==='phone'))this.cq='';
  if(c==='open'&&v==='search'){this.sq='';this.cr=0;this.sy=0}
  if(c==='open'){if(HOME_SCR.includes(this.scr))this.stack=[];else if(this.scr!==v)this.stack.push(this.scr);const A=APPS.find(x=>x[2]===v),r=this.rec.findIndex(x=>x[0]===v),D=ANDROID[v];if(r>=0)this.rec.unshift(...this.rec.splice(r,1));else if(D){this.rec.unshift([v,...D]);this.wait=v;clearTimeout(this.wt);this.wt=setTimeout(()=>{this.wait=null;if(this.scr===v)this.draw()},MO.splash.ms)}else if(A)this.rec.unshift([v,A[0],A[1],0]);this.scr=v;this.sy=0;this.kb=v==='search'&&!this.off?1:0;this.grow(el);if(this.kb)this.el.focus({preventScroll:true});return}
  if(c==='k')return this.type(v);if(c==='kb'){this.cr=this.fldText().length;return this.kbOn()}if(c==='kh')this.kb=0;
  if(c==='ed'){const r=document.caretRangeFromPoint&&document.caretRangeFromPoint(...this.tp),e=this.v.querySelector('[data-ed]');if(r&&e.contains(r.startContainer)){const q=document.createRange();q.setStart(e,0);q.setEnd(r.startContainer,r.startOffset);this.cr=q.toString().replace(/\u2060/g,'').length}else this.cr=this.fldText().length;return this.kbOn()}
  if(c==='tv'){if(+v===this.tv)return this.act('open:'+this.rec[v][0],el);return this.snap(+v)}
  if(c==='pin')this.rec[this.tv][4]^=1;if(c==='tvall')return this.close(this.rec.filter(r=>!r[4]));
  if(c==='grp')this.grp=this.grp===+v?-1:+v;if(c==='clr')return this.clear();
  if(c==='home'){if(this.scr==='boot'||this.scr==='gone')return;this.stack=[];this.pop=null;if(this.scr==='lock')return this.slide('start');if(this.note>=0&&!this.notes[this.note].trim())this.notes.splice(this.note,1);this.note=-1;Object.assign(this,{path:[],ms:[],fp:'',fcl:null,pic:-1,set:'root',sy:0,th:-1,ro:0,pe:0});this.untoast(1);return this.toStart()}
  if(c==='back')return this.back();
  if(c==='sort'){this.sort^=1;this.sy=0}if(c==='list')this.list=+v;if(c==='plug')this.plug^=1;
  if(c==='alarm+'&&this.alarms.length<3)this.alarms.push([720,1]);
  if(c==='on')this.on[v]^=1;if(c==='note'){this.note=+v;this.cr=this.notes[v].length;return this.grow(el)}if(c==='note+'){this.notes.push('');this.note=this.notes.length-1;this.cr=0;this.sh=1;this.pg=0;return this.kbOn()}if(c==='note-'){this.notes.splice(this.note,1);this.note=-1}
  if(c==='tk')this.tasks[v][1]=this.tasks[v][1]===100?0:100;if(c==='task+'&&this.tasks.length<6)this.tasks.push(['New task',0]);
  if(c==='pic'){this.pic=+v;return this.grow(el)}
  if(c==='mp')this.play^=1;if(c==='song'){this.song=(+v+4)%4;this.pos=0;this.queue=0}if(c==='queue')this.queue^=1;
  if(c==='zoom')this.zoom=+v;if(c==='face')this.face^=1;if(c==='shoot'){this.shots.push(this.shots.length*3+11);this.draw();const o=this.v.querySelector('[data-fl]');if(!KEEP)o.animate([{opacity:1},{opacity:0}],{duration:MO.shutter.ms});return}
  if(c==='set'){if(this.scr!=='settings'){this.stack=[];this.scr='settings'}this.set=v;this.sy=0;return this.grow(el)}if(c==='net'){this.net=v;this.sig=NET.find(n=>n[0]===v)[1]}
  if(c==='acc'){root.dataset.accent=v;paint()}if(c==='theme'){root.dataset.theme=root.dataset.theme==='dark'?'light':'dark';paint()}
  if(c==='call'){if(!this.num)this.num='5550101';this.cfrom=this.scr==='call'?'phone':this.scr;this.call=t;this.mute={};this.scr='call';return this.grow(el)}if(c==='end'){const P=PEOPLE.find(p=>num(p[1])===this.num),m=Math.max(1,Math.round((t-this.call)/60000));CALLS.unshift([P?P[0]:this.num,'PhoneOutgoing',m+' min',m]);this.num='';this.scr=this.cfrom||'phone';if(this.scr==='phone')this.pt='log';this.bk=1}if(c==='mt')this.mute[v]^=1;
  if(c==='tab')this.tab=v;
  if(c==='play'){if(this.run){this.left=this.now();this.run=0}else if(this.left>0)this.run=t}
  if(c==='add'){this.left=Math.min(3600,this.now()+60);this.dur=Math.max(this.dur,this.left);if(this.run)this.run=t}
  if(c==='reset'){this.run=0;this.left=this.dur}
  if(c==='swp'){if(this.swRun){this.sw=this.swNow();this.swRun=0}else this.swRun=t}
  if(c==='lap'){if(this.swRun)this.laps.push(this.swNow());else{this.sw=0;this.laps=[]}}
  if(c==='al')this.alarms[v][1]^=1;
  if(c==='pt')this.pt=v;if(c==='d'&&this.num.length<12)this.num+=v;if(c==='del')this.num=this.num.slice(0,-1);
  if(c==='who'){this.num=PEOPLE[v][1].replace(' ','');this.pt='dial'}
  if(c==='dir'){const o=this.dir().c.find(x=>x.n===v);if(this.ms.length){const i=this.ms.indexOf(v);i<0?this.ms.push(v):this.ms.splice(i,1)}else if(o.c){if(this.fcl&&!this.fcl.copy&&this.fcl.from.join('/')===this.path.join('/')&&this.fcl.names.includes(v))return this.toast('A folder cannot go inside itself','OK');this.path.push(v);this.zo=el&&{x:el.offsetLeft,y:el.offsetTop,w:el.offsetWidth,h:el.offsetHeight};return this.grow(el)}else if(this.fcl)return this.toast('Finish or cancel pasting first','OK');else return this.go('view',{doc:o,vp:0,vplay:0})}
  if(c==='up')return this.back();
  if(c==='cup')this.cup=cl(this.cup+ +v,0,this.goal);if(c==='day')this.day=+v;if(c==='mem')this.mem=this.mem===+v?-1:+v;
  if(c==='c'){const op=/[-+×÷]$/;if(v==='C')this.ex='';else if(v==='⌫')this.ex=this.ex.slice(0,-1);else if(v==='='){const r=calc(this.ex.replace(op,''));if(r!==null){this.tape.push([this.ex.replace(op,''),r]);this.ex=r}}else if('+-×÷'.includes(v))this.ex=this.ex.replace(op,'')+(this.ex?v:'');else if(v!=='.'||!/\.\d*$/.test(this.ex))this.ex+=v}
  if(c==='use')this.ex=this.tape[v][1];
  this.draw()}
 dir(){return this.path.reduce((o,n)=>o.c.find(x=>x.n===n),DISK)}
 /* bayangan keyboard atau lembar yang baru ditutup; kelasnya diganti supaya tidak terhitung masih terbuka */
 leave(old){this.el.querySelectorAll('.out').forEach(e=>e.remove());const w=document.createElement('div');w.className='view gh out';w.inert=true;w.style.cssText='background:none;z-index:11;pointer-events:none';
  old.forEach(([e,kf,ms])=>{w.append(e);e.animate(kf,{duration:ms,easing:'ease-in',fill:'forwards'})});this.el.append(w);after(w)}
 /* ---- PANAH KEMBALI: di semua layar dalam app, tidak di Start, kunci, atau layar momen ---- */
 backBtn(){const exit=[...this.v.querySelectorAll('.deck [data-a="back"]')].some(e=>/Done|Cancel/.test(e.textContent));
  const on=!NOBACK.includes(this.scr)&&this.wait!==this.scr&&!exit&&!(this.scr==='photos'&&this.pic>=0)&&(SUB.includes(this.scr)||this.route().d>0||this.stack.length>0);this.v.classList.toggle('hasback',on);
  if(on)this.v.insertAdjacentHTML('beforeend',`<button class="bk" data-a="nav" aria-label="Back">${ico('Left',24)}</button>`)}
 do_nav(){this.kb=0;this.back()}
 draw(){const to=this.route();let k=this.at&&!KEEP&&!this.diam?this.kind(this.at,to):'',g=null,c=null;this.at=to;if(k&&this.bk)k='back';this.bk=0;if(this.popAt!==this.scr)this.pop=null;
  if(k){this.v.getAnimations().forEach(a=>a.cancel());if(k==='expand'&&!(c=this.card(this.tv)))k='open';if(!/^(tab|into|outof)/.test(k))g=this.ghost(['back','push','panelOut','lift','shrink','dark','unlock'].includes(k))}
  const same=!KEEP&&!k&&this.drawn===this.scr,was=same&&!this.quiet&&!(this.p&&this.p.d)&&!this.v.getAnimations().length?this.measure():null;
  const gone=same?['.kbd','.dim','.sheet','.menu'].map(q=>[q,this.v.querySelector(q)]).filter(x=>x[1]):[];this.drawn=this.scr;this.v.innerHTML=this.wait===this.scr?this.splash():this[FN[this.scr]||this.scr]()+(this.pop?this.popHtml():'');this.backBtn();const on='var(--on)',mf=this.scr==='music'&&!this.queue?this.pos/SONGS[this.song][2]:0,pic=(this._extBarColor&&this._extBarColor())||(this.scr==='camera'?(this.face?'#16171b':'#fff'):this.scr==='photos'&&this.pic>=0?'#fff':this.scr==='brave'?'#16171b':''),c1=this.scr==='gone'?'#000':this.scr==='call'||mf>.12?on:pic,c2=this.scr==='gone'?'#000':this.scr==='call'||mf>.95?on:pic;this.el.children[0].innerHTML=`<b style="font-weight:400;color:${c1}">17:24</b><span style="color:${c2}">${ico('Wifi',16)}${ico(this.plug?'BatteryCharging':'Battery',16)}</span>`;this.el.style.filter=`brightness(${.5+this.bri/140})`;const m=this.v.querySelector('.sc');this.max=m?Math.max(0,m.offsetHeight-+m.dataset.h):0;this.scroll(this.sy);this.wave();this.v.style.translate=this.reach?'0 180px':'';const ed=this.v.querySelector('[data-ed]');if(ed){const c=ed.querySelector('.cr'),H=+ed.dataset.ed;this.et=c?Math.max(0,Math.min(this.et||0,c.offsetTop),c.offsetTop+29-H):0;ed.style.transform=`translateY(${-this.et}px)`}
  const old=gone.filter(([q])=>!this.v.querySelector(q)).map(([q,e])=>[e,q==='.dim'?[{opacity:1},{opacity:0}]:q==='.menu'?[{opacity:1,transform:'none'},{opacity:0,transform:'scale(.92)'}]:[{transform:'none'},{transform:'translateY(100%)'}],q==='.kbd'?MO.kbOut.ms:q==='.menu'?MO.menuOut.ms:MO.sheetOut.ms]);if(old.length)this.leave(old);
  if(was)this.tween(was);if(k)this.move(k,g,c);this.hit=-1;this.acting=0}
 wave(t=0){const l=this.v.querySelector('[data-w]');if(!l)return;const n=+l.dataset.w,b=100-n;let s='polygon(0 100%';for(let i=0;i<=24;i++)s+=`,${i/24*100}% ${b+(n?Math.sin(i/3.4+t/620)*1.1+Math.sin(i/2+t/900)*.6:0)}%`;l.style.clipPath=s+',100% 100%)'}
 tick(t){if(this.off)return;if(this._extTick)this._extTick(t);if(this.scr==='start'&&!KEEP&&!this.p&&!this.pop&&t-(this.lfT??=t)>2800){this.lfT=t;this.liveFlip()}if(!this.p&&!this.pop&&(this.vrec&&this.scr==='camera'||this.ri>=0&&this.scr==='recorder')&&t-(this.ld2||0)>250){this.ld2=t;if(this.ri>=0&&(t-this.rt0)/1000>Math.min(12,this.recs[this.ri]?.[1]||0))this.ri=-1;this.draw()}this.acting=0;if(this.demo==='volume'&&!this.vh)this.hud(0,true);if(this.scr==='health'||this.scr==='lock')this.wave(t);if(this.run&&this.now()<=0){this.run=0;this.left=0;if(this.scr==='clock'&&this.tab==='timer'){this.scr='timeup';this.tu=t;this.rp=0;this.draw()}}
  if(this.demo==='banner'&&!KEEP&&!this.ban&&this.scr==='calendar'&&t-(this.lb??-9e9)>3000)this.ring('BellRing','Dinner with Ibu','In 30 minutes, at 19:00','calendar');
  if(!KEEP&&!this.p&&(this.scr==='timeup'||this.scr==='alarm'&&this.rs==='ring')&&t-(this.ld||0)>1000){this.ld=t;this.draw()}
  if(!this.p&&(this.brun&&this.bp<100||this.udr&&this.ud<100)){const k=Math.min(.1,(t-(this.pt2||t))/1000);if(this.brun)this.bp=Math.min(100,this.bp+k*14);if(this.udr)this.ud=Math.min(100,this.ud+k*11);if(this.scr==='backup'||this.scr==='update')this.draw()}this.pt2=t;
  if(!KEEP&&!this.p&&this.ro&&this.scr==='recorder'&&t-(this.ld||0)>90){this.ld=t;this.draw()}
  const dt=Math.min(1,(t-(this.lt||t))/1000);this.lt=t;if(this.play){this.pos+=dt;if(this.pos>=SONGS[this.song][2]){this.song=(this.song+1)%4;this.pos=0}}
  if(this.p&&(this.p.a||this.p.d))return;const slow=t-(this.ld||0)>240;
  if((this.scr==='start'&&(this.run||this.play)&&slow&&!(t<this.flipT))||(this.scr==='clock'&&(this.tab==='timer'&&this.run||this.tab==='stop'&&this.swRun))||(this.scr==='music'&&this.play&&!this.queue)||this.scr==='call'){this.ld=t;this.draw()}}
}

/* KADAR Core — Shared Phone Prototype Helpers (ask, editor, hold, toast, gestures) */
Object.assign(Phone.prototype, {
 unhold(){const h=this.hh;this.hh=null;if(h&&h.playState!=='finished')h.cancel()},

 swipePill(dx,dy){if(this.scr==='lock'){if(dy<-20)this.slide('start');return}if(Math.abs(dx)>Math.abs(dy)&&Math.abs(dx)>21){if(dx<0)this.quickOpen();else this.act('open:search')}else if(dy>12){this.reach^=1;this.draw()}else if(dy<-18){this.reach=0;this.toStart()}},

 toast(text,label,undo){this.untoast(1);const e=document.createElement('div');e.className='snk';e.innerHTML=track(`<span class="two">${text}</span><small style="font-size:14px">${label}</small>`,100,48,{at:'data-a="ui:undo"'});this.el.append(e);this.snk=e;this.undo=undo;if(!KEEP){e.animate([{transform:'translateY(30px)',opacity:0},{transform:'none',opacity:1}],{duration:MO.toastIn.ms,easing:WP});e.querySelector('.lay').animate([{clipPath:'inset(0 0% 0 0)'},{clipPath:'inset(0 100% 0 0)'}],{duration:MO.toastShow.ms,fill:'both'})}this.st=setTimeout(()=>this.untoast(),MO.toastShow.ms)},

 untoast(now){const e=this.snk;if(!e)return;this.snk=null;clearTimeout(this.st);if(KEEP||now)return e.remove();e.animate([{opacity:1},{opacity:0}],{duration:MO.toastOut.ms,fill:'forwards'}).onfinish=()=>e.remove()},

 rise(){const e=this.v.querySelector('.sheet,.menu');if(e&&!KEEP)e.animate([{transform:'translateY(60px)',opacity:0},{transform:'none',opacity:1}],{duration:MO.sheet.ms,easing:WP})},

 /* ---- lembar pilihan: {title,msg,items:[[ikon,label,aksi,nilai]],hold:[label,aksi]} ---- */
 ask(o){this.untoast(1);this.pop=o;this.popAt=this.scr;this.draw();this.rise()},
 popHtml(){const p=this.pop;return sheet(esc(p.title),p.msg||'',p.items.map(([i,l,,v],n)=>plain(i,esc(l),'',v||'',`data-a="pk:${n}"`)).join(''),p.hold?btn('Cancel',{at:'data-a="pop:x"'})+holdBtn(p.hold[0],'Trash','pk:hold'):'','pop:x')},
 do_pop(){this.pop=null;this.draw()},
 do_pk(v){const p=this.pop,f=v==='hold'?p.hold[1]:p.items[+v][2];this.pop=null;this.draw();if(f)f()},
 /* ---- layar isian: {title,sub,fields:[[kunci,label,nilai,jenis]],done,save(f),del} ---- */
 edit_(o){this.E={...o,from:this.scr};this.f=Object.fromEntries(o.fields.map(([k,,v])=>[k,v||'']));this.fk=null;this.kb=0;this.scr='editor';this.draw()},
 editor(){const E=this.E||(this.E={title:'New contact',from:'phone',fields:[['name','Name'],['num','Number','','num']],save:()=>{}}),f=this.f||(this.f={name:'',num:''}),first=(f[E.fields[0][0]]||'').trim();
  const av=E.avatar&&!this.kb,from=this.kb?Math.max(0,E.fields.findIndex(x=>x[0]===this.fk)-2):0;
  return`<div class="hd">${E.title}<small>${E.sub||'Tap a field to type'}</small></div>${av?`<div aria-hidden="true" style="position:absolute;left:144px;top:96px;width:72px;height:72px;border-radius:var(--r-tombol);display:grid;place-items:center;font-size:36px;${tint(34)}">${first?esc(first[0].toUpperCase()):ico('User',32)}</div>`:''}<div class="row" style="top:${av?180:96}px;left:12px;right:12px">${E.fields.slice(from).map(([k,l,,t])=>{const x=f[k]||'',on=this.kb&&this.fk===k,dots='•'.repeat(x.length);return field(l,on?(t==='pw'?dots+'<b class="cr">\u2060</b>':this.text()):esc(t==='pw'?dots:x),Math.min(100,x.length/30*100),`data-a="fk:${k}" style="margin-bottom:6px"`)}).join('')}</div><div class="deck" style="${this.kb?'display:none':''}">${E.del?holdBtn('Delete','Trash','del_:x'):btn('Cancel',{i:'Close',at:'data-a="back"'})}${btn(E.done||'Save',{k:'go',i:'Check',at:'data-a="save"',dis:!first})}</div>${this.kbd()}`},
 do_fk(k){this.fk=k;this.cr=this.f[k].length;this.pg=this.E.fields.find(x=>x[0]===k)[3]==='num'?1:0;this.kbOn()},
 do_save(){const E=this.E,f={};for(const k in this.f)f[k]=this.f[k].trim();if(!f[E.fields[0][0]])return;this.kb=0;this.scr=E.from;this.bk=1;this.draw();E.save(f)},
 do_del_(){const E=this.E;this.kb=0;this.scr=E.from;this.bk=1;this.draw();E.del()},
 undo_(text,undo){this.draw();this.toast(text,'Undo',undo)},
 go(scr,o={}){this.stack.push(this.scr);Object.assign(this,o,{scr,sy:0,kb:0});this.draw()},

 /* ---- TAHAN LAMA ---- */
 do_hold(v){const[k,a]=v.split('.'),i=+a;
  if(k==='log'){const[n]=CALLS[i];return this.ask({title:n,items:[['Phone','Call',()=>this.dial(n)],['Messages','Message',()=>this.thread(n)],['Trash','Remove from recents',()=>{const[x]=CALLS.splice(i,1);this.undo_('Call removed',()=>CALLS.splice(i,0,x))}]]})}
  if(k==='who'){const P=PEOPLE[i];return this.ask({title:P[0],msg:P[1],items:[['Phone','Call',()=>this.dial(P[0])],['Messages','Message',()=>this.thread(P[0])],['Heart',P[3]?'Remove from favourites':'Add to favourites',()=>{P[3]=P[3]?0:1;this.draw()}],['Trash','Delete',()=>{PEOPLE.splice(i,1);this.undo_(esc(P[0])+' deleted',()=>PEOPLE.splice(i,0,P))}]]})}
  if(k==='sms'){const n=this.msgs[i][0];return this.ask({title:n,items:[['Phone','Call',()=>this.dial(n)],['Trash','Delete conversation',()=>{const[x]=this.msgs.splice(i,1);this.undo_('Conversation deleted',()=>this.msgs.splice(i,0,x))}]]})}
  if(k==='bub'){const M=this.msgs[this.th][2];return this.ask({title:'Message',msg:esc(M[i][1]),items:[['Copy','Copy',()=>{this.clips.unshift([M[i][1],0,0]);this.toast('Copied','OK')}],['Trash','Delete',()=>{const[x]=M.splice(i,1);this.undo_('Message deleted',()=>M.splice(i,0,x))}]]})}
  if(k==='task'){const t=this.tasks[i];return this.ask({title:t[0],items:[['Edit','Rename',()=>this.edit_({title:'Rename task',fields:[['name','Task',t[0]]],save:f=>{t[0]=f.name;this.draw()}})],['Trash','Delete',()=>{this.tasks.splice(i,1);this.undo_('Task deleted',()=>this.tasks.splice(i,0,t))}]]})}
  if(k==='note'){const x=this.notes[i];return this.ask({title:x.split('\n')[0]||'Note',items:[['Share','Share',()=>this.go('share',{op:1})],['Copy','Copy text',()=>{this.clips.unshift([x,0,0]);this.toast('Copied','OK')}],['Trash','Delete',()=>{this.notes.splice(i,1);this.undo_('Note deleted',()=>this.notes.splice(i,0,x))}]]})}
  if(k==='al')return this.alarm_(i);
  if(k==='ev'){const E=EV[this.ekey()],x=E[i];return this.ask({title:x[2],msg:`${p2(x[0])}:00 to ${p2(x[0]+x[1])}:00`,items:[['Clock','Change time',()=>this.go('event',{evi:i,es:x[0],eh:x[1]})],['Edit','Rename',()=>this.edit_({title:'Rename event',fields:[['name','Title',x[2]]],save:f=>{x[2]=f.name;this.draw()}})],['Trash','Delete',()=>{E.splice(i,1);this.undo_('Event deleted',()=>E.splice(i,0,x))}]]})}
  if(k==='rec'){const x=this.recs[i];return this.ask({title:x[0],items:[['Share','Share',()=>this.go('share',{op:1})],['Edit','Rename',()=>this.edit_({title:'Rename recording',fields:[['name','Name',x[0]]],save:f=>{x[0]=f.name;this.draw()}})],['Trash','Delete',()=>{this.ri=-1;this.recs.splice(i,1);this.undo_('Recording deleted',()=>this.recs.splice(i,0,x))}]]})}
  if(k==='song')return this.ask({title:SONGS[i][0],msg:SONGS[i][1],items:[['Play','Play now',()=>this.act('song:'+i)],['Playlist','Play next',()=>this.toast('Plays after this song','OK')],['Share','Share',()=>this.go('share',{op:1})]]})},
});
