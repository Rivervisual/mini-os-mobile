/* Shell — Quick Panel & Notifications */
Object.assign(Phone.prototype, {
 /* ---- PANEL CEPAT ---- */
 /* ---- PANEL: tombol cepat dan notifikasi dalam satu halaman ----
    tarik sekali: empat tombol + notifikasi. tarik lagi: semua tombol. Atur: seperti Edit Start. */
 qbtn(k,h,extra=''){const[icon,name,act]=QS[k],on=act.startsWith('on:')&&!!this.on[k],label=k==='Wifi'?(this.on.Wifi?this.net:'Wi-Fi off'):name;
  return`<button class="sz" data-a="${act}" data-l="qed" aria-label="${name}" aria-pressed="${on}" style="height:${h}px;min-width:0;overflow:hidden;border-radius:var(--r-tombol);display:grid;place-items:center;align-content:center;gap:6px;padding:0 4px;font-size:12px;${on?tint(100):'background:var(--card)'};${extra}">${ico(k==='Wifi'&&!on?'WifiOff':icon,24)}<span style="max-width:100%;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${label}</span></button>`},

 quick(){if(this.qe)return this.qedit();
  const G=this.bell,n=G.reduce((a,g)=>a+g[2].length,0),grid=(L,h)=>`<div style="display:grid;grid-template-columns:repeat(4,1fr);gap:6px">${L.map(k=>this.qbtn(k,h)).join('')}</div>`;
  const hd=`<div class="hd">${this.qx?'All controls':n?`${n} waiting`:'Nothing waiting'}<small>${this.bat}% battery, ${this.on.Wifi?'on '+this.net:'Wi-Fi off'}</small></div>`;
  if(this.qx){const V=(d,i,t)=>`<div data-d="${d}" style="position:relative;overflow:hidden;border-radius:var(--r-tombol);background:var(--card);cursor:ns-resize">${level(`<span style="position:absolute;left:12px;top:12px;font-size:34px;letter-spacing:-.04em">${this[d]}</span><span style="position:absolute;left:12px;bottom:12px">${ico(i,24)}</span><span style="position:absolute;right:12px;bottom:16px;font-size:12px">${t}</span>`,this[d])}</div>`;
   return`${hd}<div class="row" style="top:96px;left:12px;right:12px;height:168px;display:grid;grid-template-columns:1fr 1fr;gap:6px">${V('bri','Sun','Light')}${V('vol','Volume','Sound')}</div><div class="row" style="top:270px;left:12px;right:12px">${grid(this.qt,78)}</div><div class="deck"><button class="k f1" data-a="qx:0">${ico('Collapse',20)} Notifications</button><button class="k" data-a="qed" style="padding:0 20px;gap:8px">${ico('Edit',20)} Edit</button></div>`}
  const rows=G.map((g,i)=>g[2].length>1&&this.grp!==i?this.nrow(g,i,0,56,'grp:'+i):(g[2].length>1?`<button data-a="grp:${i}" style="width:100%;height:36px;padding:0 12px;display:flex;align-items:center;gap:8px;font-size:12px;color:var(--sec)">${g[0]}, ${g[2].length} notifications<span style="margin-left:auto">${ico('Collapse',20)}</span></button>`:'')+g[2].map((x,j)=>this.nrow(g,i,j,56,x[3])).join('')).join('');
  return`<div class="lay" data-d="sc"><div class="sc" data-h="542"><div style="position:relative;height:96px">${hd}</div><div style="padding:0 12px">${grid(this.qt.slice(0,4),64)}<button data-a="qx:1" aria-label="All controls" style="width:100%;height:48px;display:flex;justify-content:center;align-items:center;gap:8px;font-size:12px;color:var(--sec)">${ico('Down',20)} All controls</button>${rows||'<div class="q" style="padding:24px 12px;font-size:14px;text-align:center">Nothing is waiting.</div>'}</div></div></div><div style="position:absolute;inset:0 0 auto;height:24px;background:var(--base)"></div><div class="foot"></div><div class="deck">${n?`<button class="k go f1" data-a="clr">${ico('Check')} Clear all</button>`:''}<button class="k ${n?'':'f1'} ${this.on.Focus?'on':''}" data-a="on:Focus" aria-label="Focus">${ico(this.on.Focus?'BellOff':'Bell')}${n?'':this.on.Focus?' Focus is on':' Turn on Focus'}</button></div>`},

 notif(){return this.quick()},

 qedit(){const off=Object.keys(QS).filter(k=>!this.qt.includes(k)),s=Math.min(this.qs||0,this.qt.length-1);
  return`<div class="hd">Edit controls<small>Drag to move. The first four show on top</small></div><div class="row" style="top:104px;left:12px;right:12px;display:grid;grid-template-columns:repeat(4,1fr);gap:6px">${this.qt.map((k,i)=>`<div data-d="qm${i}" data-a="qs:${i}" aria-label="${QS[k][1]}" style="position:relative;height:72px;border-radius:var(--r-tombol);background:${i<4?mix(34):'var(--card)'};display:grid;place-items:center;align-content:center;gap:6px;font-size:12px;cursor:grab;${i===s?'box-shadow:0 0 0 2px var(--fg);z-index:1':''}">${ico(QS[k][0],24)}<span style="white-space:nowrap">${QS[k][1]}</span>${i===s?`<button data-a="qrm:${i}" aria-label="Remove ${QS[k][1]}" style="position:absolute;right:-8px;top:-8px;width:36px;height:36px;border-radius:var(--r-tombol);background:var(--fg);color:var(--base);display:grid;place-items:center">${ico('PinOff',20)}</button>`:''}</div>`).join('')}</div><div class="row" style="top:352px;left:12px;right:12px">${off.length?`<div class="q" style="padding:0 0 8px 12px">Add</div><div style="display:flex;flex-wrap:wrap;gap:6px">${off.map(k=>`<button data-a="qadd:${k}" style="height:44px;padding:0 12px;border-radius:var(--r-tombol);background:var(--card);display:flex;gap:8px;align-items:center;font-size:13px">${ico('Plus',20)}${QS[k][1]}</button>`).join('')}</div>`:''}</div><div class="deck"><button class="k go f1" data-a="qd">${ico('Check')} Done</button></div>`},
 /* buka semua / kembali ke notifikasi: tombol yang sama bergeser (tanpa diskalakan), sisanya menyusul */

 do_qx(v){const k=this.el.getBoundingClientRect().width/360||1,pos=()=>new Map([...this.v.querySelectorAll('.sz')].map(e=>[e.getAttribute('aria-label'),[e,e.getBoundingClientRect()]])),was=pos();
  this.qx=+v;this.sy=0;this.quiet=1;this.draw();this.quiet=0;if(KEEP)return;
  const o={duration:MO.quick.ms,easing:WP,fill:'backwards'},rise=(e,i,y=16)=>e.animate([{opacity:0,translate:`0px ${y}px`},{opacity:1,translate:'0px 0px'}],{...o,delay:60+i*30});
  let n=0;pos().forEach(([e,r],l)=>{const a=was.get(l);if(a)e.animate([{translate:`${(a[1].left-r.left)/k}px ${(a[1].top-r.top)/k}px`},{translate:'0px 0px'}],o);else rise(e,n++,-12)});
  if(this.qx)this.v.querySelectorAll('[data-d=bri],[data-d=vol]').forEach(e=>e.animate([{clipPath:'inset(0 0 100% 0 round 14px)'},{clipPath:'inset(0 0 0% 0 round 14px)'}],o));
  else this.v.querySelectorAll('.sc .tr').forEach((e,i)=>rise(e,i))},

 do_qed(){this.qe=1;this.qx=1;this.qs=0;this.draw()},

 do_qd(){this.qe=0;this.draw()},

 do_qs(v){this.qs=+v;this.draw()},

 do_qrm(v){if(this.qt.length<=4)return this.toast('Keep at least four','OK');const i=+v,[k]=this.qt.splice(i,1);this.qs=Math.max(0,i-1);this.draw();this.toast(QS[k][1]+' removed','Undo',()=>this.qt.splice(i,0,k))},

 do_qadd(k){if(this.qt.length>=12)return this.toast('Twelve controls at most','OK');this.qt.push(k);this.qs=this.qt.length-1;this.draw()},
 /* ---- NOTIFIKASI: isi baris = seberapa baru, surut dalam 12 jam ---- */

 nrow(g,i,j,h,at,n=100){const[t,b,a]=g[2][j],k=`nb${i}.${j}`,m=this.nd&&this.nd[0]===k?this.nd[1]:1,more=g[2].length-1;return track(`${ico(g[1])}<span class="two">${t}<small>${b}</small></span><small style="text-align:right">${a<60?a+' min':Math.floor(a/60)+' h'}${more&&this.grp!==i?`<br>+${more} more`:''}</small>`,cl(100-a/7.2,0,100)*m,h,{n:34,at:`data-a="${at}" ${n===100?`data-d="${k}"`:''}`,st:m<1?`opacity:${.35+m*.65}`:''})},
});
