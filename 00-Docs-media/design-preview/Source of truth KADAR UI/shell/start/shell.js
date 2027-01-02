/* Shell — Start Screen, Live Tiles & Edit Mode */
Object.assign(Phone.prototype, {
 /* ---- START: tile = alatnya, versi kecil ---- */
 /* ---- TILE: satu gambar untuk Start dan mode edit, isinya mengikuti ukuran ---- */
 tile(k,name,icon,z){const[w,h]=SIZE[z],W=[0,80,165,0,336][w],H=h>1?166:80;
  const label=(t,st='')=>`<span class="n"${st}>${t}</span>`,pad=w<2?8:12,cut='min-width:0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis',
  big=(t,fs,top=8,unit='')=>`<span style="position:absolute;left:${pad}px;top:${top}px;font-size:${fs}px;letter-spacing:-.04em;line-height:1.1;white-space:nowrap">${t}${unit?`<small style="font-size:13px;letter-spacing:0"> ${unit}</small>`:''}</span>`,
  line=(t,top,fs=13,st='')=>`<span style="position:absolute;left:12px;right:12px;top:${top}px;font-size:${fs}px;${cut};${st}">${t}</span>`,
  /* baris bernama: isian = jumlah */
  bars=(L,top,hh)=>`<div style="position:absolute;left:8px;right:8px;top:${top}px;display:grid;grid-template-columns:minmax(0,1fr);gap:3px">${L.map(([t,v,p])=>`<div style="height:${hh}px;display:flex;justify-content:space-between;align-items:center;gap:8px;padding:0 4px;border-radius:var(--r-sel);font-size:12px;background:linear-gradient(to right,${mix(34)} ${p}%,${mix(10)} 0)"><span style="${cut}">${t}</span><span style="flex:none;opacity:.8">${v}</span></div>`).join('')}</div>`,
  t=this.now(),mm=`${p2(t/60)}:${p2(t%60)}`,open=this.tasks.filter(x=>x[1]<100),ev=EV[24]||[],next=ev.find(e=>e[0]>=13)||ev[0],missed=CALLS.filter(c=>c[1]==='PhoneMissed'),song=SONGS[this.song];
  if(k==='health')return[level(`${big(`${this.cup}<small style="font-size:13px">/${this.goal}</small>`,h>1?54:26)}${w>1&&h>1?line(`${this.goal-this.cup} cups to go`,76):''}${label(w>1?'Water, cups today':'Water')}`,this.cup/this.goal*100),''];
  /* memori: satu kotak = 16 MB, sama dengan app Memory */
  const cells=(x,y,c,g)=>`<div style="position:absolute;left:${x}px;top:${y}px">${memCells(c,g)}</div>`;
  if(k==='system'&&w<2)return[cells(8,12,3.25,.8)+label('1.6 GB'),''];
  /* cuaca: tirai hujan per jam, reda jadi matahari · telepon: gelembung sebesar lama bicara
     kontak: sarang lebah, makin terang makin sering · foto: galeri hidup */
  const at=(x,y,W_,H_,st,inner='')=>`<i style="position:absolute;left:${x}px;top:${y}px;width:${W_}px;height:${H_}px;font-style:normal;${st}">${inner}</i>`,
  rain=(x,y,width,from,n,hh,hours)=>[...Array(n)].map((_,i)=>{const hr=(from+i)%24,d=Math.ceil(RAIN[hr]/20),cx=x+i*(width/n)+width/n/2,step=hh/4;
    return(d?[...Array(d)].map((_,j)=>`<i class="drop" style="position:absolute;left:${cx-2+(j%2)*3-1}px;top:${y+j*step+(i%2)*3}px;width:3px;height:${Math.min(10,step-2)}px;border-radius:2px;background:var(--acc);rotate:16deg;animation-delay:-${((i*7+j*5)%14)/10}s"></i>`).join(''):at(cx-4,y+hh/2-4,8,8,`border-radius:var(--r-bulat);background:${mix(hr<19?80:32)}`))+(hours&&!(i%2)?at(cx-9,y+hh+2,18,12,'font-size:10px;line-height:12px;text-align:center;opacity:.6',p2(hr)):'')}).join(''),
  bub=(x,y,d,name,sub,q,miss)=>at(x,y,d,d,`box-sizing:border-box;border-radius:var(--r-bulat);display:grid;place-content:center;text-align:center;line-height:1.15;font-size:${d>70?16:d>44?13:12}px;${miss?'border:2px dashed var(--acc)':tint(q)}`,`${name}${sub&&d>48?`<small style="display:block;font-size:11px;opacity:.8">${sub}</small>`:''}`),
  ppl=[...PEOPLE].sort((a,b)=>(b[3]||0)-(a[3]||0)||b[2]-a[2]),
  /* mosaik orang: kotak, makin terang makin sering; beberapa berbalik memperlihatkan nama panggilan */
  mosaic=(count,cols,rows,hh,full)=>`<div style="position:absolute;left:8px;right:8px;top:8px;height:${hh}px;display:grid;grid-template-columns:repeat(${cols},1fr);grid-template-rows:repeat(${rows},1fr);gap:3px">${[...Array(cols*rows)].map((_,i)=>{const c=i<count&&ppl[i];return c?`<i class="${full&&i%3===1?'flip':''}" style="min-height:0;min-width:0;border-radius:var(--r-sel);display:grid;place-content:center;text-align:center;font-style:normal;line-height:1.1;animation-delay:${i*1.3}s;${tint(12+c[2]*9.5)}"><b style="font-weight:400;font-size:${full?20:13}px">${esc(c[0][0])}</b>${full?`<span style="font-size:10px">${esc(c[0].split(' ')[0])}</span>`:''}</i>`:`<i style="display:grid;place-items:center;border-radius:var(--r-sel);background:${mix(12)}">${ico('Users',20)}</i>`}).join('')}</div>`;
  if(w<2){
   if(k==='weather')return[big('28°',26,8)+rain(50,12,24,14,2,32)+label('Weather'),''];
   if(k==='phone'&&missed.length)return[bub(8,8,46,missed.length,'',0,1)+label('Missed'),''];
   if(k==='contacts'&&ppl.length)return[mosaic(4,2,2,44)+label('People'),''];
  }
  if(k==='weather'){const tmp=big('28°',h>1?44:30,6),dry='Dry from 19:00';
   if(h<2)return[tmp+rain(W-82,8,74,14,6,36)+label(dry),''];
   if(w<3)return[tmp+line('Showers',56)+rain(8,80,149,13,7,40,1)+label(dry),''];
   return[tmp+line(`${this.city}, showers`,56)+`<span style="position:absolute;right:12px;top:14px;font-size:13px;text-align:right">31° at 15:00<br><span class="q">80% rain</span></span>`+rain(8,80,320,12,12,40,1)+label(dry),'']}
  if(k==='phone'&&CALLS.length){const who=n=>n.split(' ')[0],sum={};CALLS.forEach(c=>sum[c[0]]=(sum[c[0]]||0)+c[3]);
   const L=Object.entries(sum).sort((a,b)=>b[1]-a[1]),miss=missed[0]?.[0],talk=L.filter(x=>x[0]!==miss),cap_=missed.length?`${missed.length} missed call`:'Recent calls';
   if(h<2)return[bub(10,8,44,miss?who(miss)[0]:who(L[0][0])[0],'',60,!!miss)+`<span style="position:absolute;left:64px;right:8px;top:12px;font-size:14px;${cut}">${who(miss||L[0][0])}</span><span style="position:absolute;left:64px;right:8px;top:32px;font-size:12px;opacity:.7;${cut}">${miss?'16:40':L[0][1]+' min'}</span>`+label(cap_),''];
   const spots=w>2?[[14,12,116],[136,10,76],[206,62,70],[140,92,44]]:[[8,8,88],[100,12,56],[84,74,60],[30,100,36]],
   all=[talk[0],miss&&[miss],talk[1],talk[2]];
   return[all.map((x,i)=>x?bub(spots[i][0],spots[i][1],spots[i][2],who(x[0]),x[1]===undefined?'missed':x[1]+' min',[82,0,34,20][i],i===1):'').join('')+(w>2&&miss?`<span style="position:absolute;right:12px;top:14px;font-size:13px;text-align:right">${who(miss)}<br><span class="q">16:40</span></span>`:'')+label(cap_),'']}
  if(k==='contacts'&&ppl.length){
   if(h<2)return[mosaic(4,4,1,44,1)+label('Favourites first'),''];
   return[(w>2?mosaic(8,4,2,128,1):mosaic(8,3,3,128,1))+label('Favourites first'),'']}
  /* foto: galeri hidup ala Windows Phone, penuh sampai tepi, bergantian dari bawah */
  if(k==='photos')return[`<div class="c slides">${[9,5,1,12].map((n,i)=>`<i style="animation-delay:${i*4-17}s">${scene(n)}</i>`).join('')}</div>${w>1?`<i style="position:absolute;left:0;right:0;bottom:0;height:36px;background:linear-gradient(transparent,rgba(0,0,0,.7))"></i>`:''}${label('Photos',' style="color:#fff;text-shadow:0 1px 3px rgba(0,0,0,.8)"')}`,''];
  if(w<2){const v={clock:[mm,20],weather:['28°',26],calendar:[24,26],tasks:[open.length,26],system:['1.6<small style="font-size:12px">GB</small>',24],phone:missed.length?[missed.length,26]:0}[k];
   return[`${v?big(v[0],v[1]):`<span style="position:absolute;left:8px;top:8px">${ico(icon,24)}</span>`}${label(k==='phone'&&missed.length?'Missed':k==='clock'?'Timer':k==='system'?'In use':name)}`,'']}
  if(k==='clock'&&h<2)return[`${big(mm,30,8)}<div style="position:absolute;left:12px;right:12px;top:44px;height:4px;border-radius:2px;background:linear-gradient(to right,var(--acc) ${t/this.dur*100}%,${mix(20)} 0)"></div>${label(this.run?'Timer running':`Timer paused, ${Math.round(this.dur/60)} min`)}`,''];
  if(k==='clock')return[level(`${big(mm,h>1?52:30,h>1?44:8)}${label(this.run?'Timer running':`Timer paused, ${Math.round(this.dur/60)} min`)}`,t/this.dur*100),''];
  if(k==='files')return[blocks(DISK,W+2,H).map(b=>`<i class="blk" style="left:${b.x}px;top:${b.y}px;width:${b.w-2}px;height:${b.h-2}px;border-radius:3px;${tint(14+b.o.t*70)}">${b.w>56&&b.h>(h>1?44:56)?`<span style="position:absolute;left:${b.x<2?12:8}px;right:4px;top:${b.y<2?9:6}px;font-size:12px;font-style:normal;${cut}">${b.o.n}<span style="display:block;opacity:.75">${size(b.o.s)}</span></span>`:''}</i>`).join('')+label('6.1 GB free',' style="color:var(--t82)"'),'background:none'];
  if(k==='system'){if(h<2)return[big('448',30,8)+cells(W-12-79,14,4.2,.8)+label('MB free'),''];
   if(w<3)return[big('1.6',32,8,'of 2 GB')+cells(12,56,6.95,2)+label('448 MB free'),''];
   const key=[['Android',62,0],['System',17,1],['Cache',19,3],['Free',28,4]].map(([n,c,i])=>`<div style="display:flex;align-items:center;gap:6px;height:21px;font-size:12px"><i style="width:9px;height:9px;border-radius:2px;background:${mix([100,58,80,32,9][i])}"></i><span style="flex:1">${n}</span><span style="opacity:.75">${c*16} MB</span></div>`).join('');
   return[big('1.6',32,8,'of 2 GB')+cells(12,52,8.6,2)+`<div style="position:absolute;left:200px;right:12px;top:52px">${key}</div>`+label('Memory'),'']}
  if(k==='calendar'){if(h>1)return[`${big('24',34,6,'Thu')}<div style="position:absolute;left:12px;right:12px;top:52px">${ev.slice(0,3).map(e=>`<div style="display:flex;gap:8px;font-size:12px;line-height:28px"><span style="color:var(--acc)">${p2(e[0])}:00</span><span style="${cut}">${esc(e[2])}</span></div>`).join('')||'<div class="q" style="font-size:12px">A free day</div>'}</div>${label('Calendar')}`,''];
   return[`${line(next?`${p2(next[0])}:00`:'Free',6,20,'color:var(--acc)')}${line(next?esc(next[2]):'Nothing planned',34,13)}${label('Thu 24, next')}`,'']}
  if(k==='tasks')return[bars((open.length?open:[['All done',100]]).slice(0,h>1?4:2).map(x=>[esc(x[0]),x[1]+'%',x[1]]),8,h>1?29:19)+label(`${open.length} tasks left`),''];
  if(k==='music')return[`${line(song[0],h>1?12:14,w>2?18:14)}${h>1?line(song[1],w>2?38:32,12,'opacity:.7'):''}${h>1?`<div style="position:absolute;left:12px;right:12px;top:68px;height:56px;display:flex;align-items:center;gap:2px">${wav(w>2?60:28).map((v,i,a)=>`<i style="flex:1;height:${v*56}px;border-radius:2px;background:${i/a.length<this.pos/song[2]?'var(--acc)':mix(26)}"></i>`).join('')}</div>`:`<div style="position:absolute;left:12px;right:12px;top:44px;height:4px;border-radius:2px;background:linear-gradient(to right,var(--acc) ${this.pos/song[2]*100}%,${mix(20)} 0)"></div>`}${label(`${this.play?'Playing':'Paused'} ${p2(this.pos/60)}:${p2(this.pos%60)}`)}`,''];
  if(k==='settings')return[`<div class="c" style="background:linear-gradient(to right,${mix(34)} ${this.bat}%,transparent 0)"></div>${big(this.bat+'%',h>1?44:30,8,'battery')}${h>1?line(this.on.Wifi?`Wi-Fi ${this.net}`:'Wi-Fi off',68,14):''}${h>1?line(this.on.Bluetooth?'Bluetooth on':'Bluetooth off',92,14,'opacity:.75'):''}${label('Settings')}`,''];
  if(k==='notes'&&this.notes.length){const L=this.notes.slice(0,h>1?4:1);return[`<div style="position:absolute;left:12px;right:12px;top:${h>1?10:12}px">${L.map(x=>{const[a,...b]=x.split('\n');return`<div style="font-size:13px;line-height:${h>1?30:20}px;${cut};${h>1?`border-bottom:1px solid ${mix(20)}`:''}">${esc(a)}</div>${h>1?'':`<div class="q" style="font-size:12px;${cut}">${esc(b.join(' '))}</div>`}`}).join('')}</div>${label(`${this.notes.length} notes`)}`,'']}
  if(k==='calc'){const x=this.tape.at(-1);return[`${x?`<span class="q" style="position:absolute;right:12px;top:10px;font-size:13px">${x[0]} =</span><span style="position:absolute;right:12px;top:${h>1?36:28}px;font-size:${h>1?52:26}px;letter-spacing:-.03em">${x[1]}</span>`:''}${label('Calculator')}`,'']}
  if(k==='camera'){const vh=H-34,d=h>1?52:30,br=(v,z)=>`<i style="position:absolute;${v}:8px;${z}:8px;width:12px;height:12px;border-${v}:2px solid var(--fg);border-${z}:2px solid var(--fg);border-${v}-${z}-radius:4px;opacity:.55"></i>`;
   return[`<div style="position:absolute;left:0;right:0;top:0;height:${vh+8}px">${br('top','left')}${br('top','right')}${br('bottom','left')}${br('bottom','right')}<i style="position:absolute;left:50%;top:50%;width:${d}px;height:${d}px;translate:-50% -50%;box-sizing:border-box;border-radius:var(--r-bulat);border:2px solid var(--fg);padding:${h>1?5:3}px"><i style="display:block;height:100%;border-radius:var(--r-bulat);background:var(--acc)"></i></i></div>${label('Camera')}`,'']}
  return[`<span style="position:absolute;left:12px;top:12px">${ico(icon,h>1?40:24)}</span>${label(name)}`,'']},
 /* ---- TILE HIDUP: wajah kedua bergantian; TUMPUKAN: beberapa app di satu tempat ---- */

 back_(k){const s=SONGS[(this.song+1)%SONGS.length],n=this.notes[1],f=(EV[25]||[])[0];
  return{weather:['31°','Tomorrow, 24 to 33°',this.city],calendar:['Fri 25',f?`${p2(f[0])}:00 ${esc(f[2])}`:'A free day','Tomorrow'],notes:n&&[esc(n.split('\n')[0]),esc(n.split('\n').slice(1).join(' ')),'Note'],
   phone:['Ibu','Talked 12 min','Last call'],system:['992 MB','Used by Android apps','Memory'],music:[esc(s[0]),esc(s[1]),'Up next'],tasks:['17:30','Test gestures on the phone','Due today']}[k]},

 tileFace(x){const t=this.tiles[x],S=t[4],m=S?S[(t[5]||0)%S.length]:t,[k,n,i]=m,z=t[3],[w]=SIZE[z],B=w>1&&this.lf[x]&&this.back_(k);
  let[html,st]=this.tile(k,n,i,z);
  if(B){st='';html=k==='photos'?`<div class="c" style="position:absolute;inset:0">${scene(7)}</div><i style="position:absolute;left:0;right:0;bottom:0;height:40px;background:linear-gradient(transparent,rgba(0,0,0,.75))"></i><span class="n" style="color:#fff">${B[2]}</span>`
    :`<span style="position:absolute;left:12px;right:12px;top:8px;font-size:22px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${B[0]}</span><span class="q" style="position:absolute;left:12px;right:12px;top:38px;font-size:13px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${B[1]}</span><span class="n">${B[2]}</span>`}
  if(S)html+=`<i aria-hidden="true" style="position:absolute;right:3px;top:50%;transform:translateY(-50%);padding:4px 3px;border-radius:var(--r-petak);background:rgba(0,0,0,.35);display:flex;flex-direction:column;gap:3px;pointer-events:none">${S.map((_,j)=>`<i style="width:4px;height:${j===(t[5]||0)%S.length?10:4}px;border-radius:2px;background:var(--fg);opacity:${j===(t[5]||0)%S.length?.9:.4}"></i>`).join('')}</i>`;
  return{k,n,html,st}},
 /* satu tile bergerak tiap giliran, bergantian, supaya layar tidak gaduh */

 liveFlip(x,dir=1){const els=[...this.v.querySelectorAll('.tile')];
  if(x===undefined){const can=els.map((_,i)=>i).filter(i=>{const t=this.tiles[i];return t&&(t[4]||SIZE[t[3]][0]>1&&this.back_(t[0]))&&els[i].offsetTop<520});if(!can.length)return;x=can[(this.lfN=(this.lfN??-1)+1)%can.length]}
  const el=els[x],t=this.tiles[x];if(!el||!t)return;const S=t[4];if(S)t[5]=((t[5]||0)+dir+S.length)%S.length;else this.lf[x]=!this.lf[x];const swap=()=>{const F=this.tileFace(x);el.innerHTML=F.html;el.setAttribute('style',F.st);el.dataset.a='open:'+F.k;el.setAttribute('aria-label',F.n)};
  if(KEEP)return swap();this.flipT=performance.now()+600;
  const out=S?{transform:`translateY(${-24*dir}px)`,opacity:0}:{transform:'perspective(600px) rotateX(90deg)'},inn=S?{transform:`translateY(${24*dir}px)`,opacity:0}:{transform:'perspective(600px) rotateX(-90deg)'},flat=S?{transform:'none',opacity:1}:{transform:'none'};
  el.animate([flat,out],{duration:200,easing:'ease-in'}).onfinish=()=>{if(!el.isConnected)return;swap();el.animate([inn,flat],{duration:260,easing:WP})}},
 /* tinggi isi Start, menurut cara grid empat kolom menaruh tile */

 tilesH(){const used=[];let r=0,c=0,rows=0;for(const t of this.tiles){const[w,h]=SIZE[t[3]];for(;;){if(c+w>4){c=0;r++}let free=1;for(let y=r;y<r+h;y++)for(let x=c;x<c+w;x++)if(used[y*4+x])free=0;if(free)break;c++}for(let y=r;y<r+h;y++)for(let x=c;x<c+w;x++)used[y*4+x]=1;rows=Math.max(rows,r+h);c+=w}return rows*86},

 start(){const cls=z=>{const[w,h]=SIZE[z];return(w<2?'s1':'w'+w)+(h>1?' h2':'')};
  return`<div class="lay" data-d="sc"><div class="sc" data-h="640" style="height:${Math.max(640,this.tilesH()+110+84)}px"><div class="hd" style="font-size:34px;letter-spacing:-.03em">Thursday 24<small style="font-size:13px">Flash test at 13:00, dinner with Ibu at 19:00</small></div><div class="grid">${this.tiles.map((t,x)=>{const{k,n,html,st}=this.tileFace(x);return`<button class="tile ${cls(t[3])}" ${t[4]?`data-d="st${x}"`:''} data-l="te:${x}" data-a="open:${k}" aria-label="${n}" style="${st}">${html}</button>`}).join('')}</div><button data-a="open:apps" style="position:absolute;right:12px;bottom:32px;height:44px;display:flex;align-items:center;gap:8px;padding:0 12px;font-size:14px">All apps ${ico('Right',20)}</button></div></div><div style="position:absolute;inset:0 0 auto;height:24px;background:var(--base)"></div><div class="foot" style="height:24px"></div>`},

 /* ---- EDIT TILE DI START ---- */
 edit(){return`<div class="lay" data-d="sc"><div class="sc" data-h="446" style="top:96px;padding-bottom:12px"><div class="grid" style="position:static;margin:0 12px;padding-top:14px">${this.tiles.map(([k,n,i,z],x)=>{const[w,h,l]=SIZE[z],on=x===this.sel,{html,st}=this.tileFace(x),r=(on?`<button data-a="te:x" aria-label="Unpin ${n}" style="position:absolute;right:-8px;top:-8px;width:44px;height:44px;border-radius:var(--r-tombol);background:var(--fg);color:var(--base);display:grid;place-items:center;z-index:2">${ico('PinOff',20)}</button><button data-a="te:r" aria-label="Resize ${n}" style="position:absolute;right:-8px;bottom:-8px;width:44px;height:44px;border-radius:var(--r-tombol);background:var(--acc);color:var(--on);display:grid;place-items:center;z-index:2">${ico('Resize',20)}</button>${this.tiles[x][4]?`<button data-a="te:u" aria-label="Unstack" style="position:absolute;left:-8px;bottom:-8px;height:44px;padding:0 12px;border-radius:var(--r-tombol);background:var(--fg);color:var(--base);font-size:12px;z-index:2">Unstack ${this.tiles[x][4].length}</button>`:''}`:'');return`<div class="tile ${w<2?'s1':''}" data-d="mv${x}" data-a="te:s${x}" aria-label="${n}, ${l}" style="position:relative;grid-column:span ${w};grid-row:span ${h};cursor:grab;background:none;overflow:visible;${on?'box-shadow:0 0 0 2px var(--fg);z-index:1':''}"><div style="position:absolute;inset:0;overflow:hidden;border-radius:var(--r-petak);background:var(--card);pointer-events:none;${st}">${html}</div>${r}</div>`}).join('')}</div></div></div><div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base)"><div class="hd">Edit Start<small>Drop on another to stack. Sizes 1×1, 2×1, 2×2, 4×2</small></div></div><div class="foot"></div><div class="deck">${btn('Add tile',{i:'Plus',at:'data-a="open:apps"'})}${btn('Done',{k:'go',i:'Check',at:'data-a="home"'})}</div>`},
});
