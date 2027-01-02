/* KADAR Core — Shared UI Components (Source of Truth) */
/* ---- bentuk bersama ---- */
// Tombol: k = go (utama), on (terpilih), kosong (biasa).
const btn=(l,{k='',i,at='',dis,f1=1,st=''}={})=>`<button class="k ${k} ${f1?'f1':''}" ${at} ${dis?'disabled':''} style="${st}">${i?ico(i):''}${l?' '+l:''}</button>`;
// Aksi yang menghapus: tahan sampai tombolnya penuh.
const holdBtn=(l,i,at)=>`<button class="k f1 hold" data-hold="${at}" aria-label="Hold to ${l.toLowerCase()}" style="color:var(--bad)">${ico(i)} ${l}<span class="lay" aria-hidden="true" style="clip-path:inset(0 100% 0 0);background:var(--bad);color:var(--base)">${ico(i)} ${l}</span></button>`;
const toggle=(l,sub,on,at)=>track(`<span class="two">${l}${sub?`<small>${sub}</small>`:''}</span><small>${on?'On':'Off'}</small>`,on?100:0,56,{st:'background:var(--card)',at:`${at} role="switch" aria-checked="${!!on}"`});
const single=(l,on,at)=>track(`<span class="two">${l}</span><small>${on?ico('Check',24):''}</small>`,on?100:0,56,{st:'background:var(--card)',at:`${at} role="radio" aria-checked="${!!on}"`});
const multi=(l,on,at)=>`<button class="lr" ${at} role="checkbox" aria-checked="${!!on}">${l}<span class="sq ${on?'on':''}"></span></button>`;
const slider=(i,l,v,at)=>track(`${ico(i,24)} ${l}<small>${Math.round(v)}%</small>`,v,56,{at,st:'cursor:ew-resize;background:var(--card)'});
const field=(l,html,fill,at='',err='')=>`<button class="fl ${err?'bad':''}" ${at}><small>${err||l}</small><span>${html}</span><em style="width:${fill}%"></em></button>`;
const plain=(i,l,sub,trail,at='')=>`<button class="lr" ${at}>${i?ico(i):''}<span>${l}${sub?`<small>${sub}</small>`:''}</span><i>${trail||''}</i></button>`;
const sheet=(title,msg,body,acts='',close='ui:close',i='')=>`<div class="dim" data-a="${close}"></div><div class="sheet" role="dialog" aria-label="${title}">${i?`<div style="color:var(--acc);margin:0 8px 12px">${ico(i,40)}</div>`:''}<h3>${title}</h3>${msg?`<p>${msg}</p>`:''}${body}${acts?`<div class="acts">${acts}</div>`:''}</div>`;
// Keadaan layar: kosong, memuat, gagal, ditolak.
const hero=(n,t,sub,fs=104)=>`<div class="hero" style="position:absolute;left:24px;right:24px;top:36px;display:flex;align-items:center;gap:12px"><span class="big" style="font-size:${fs}px">${n}</span><div style="font-size:20px">${t}<small class="q" style="display:block;margin-top:4px;font-size:13px">${sub}</small></div></div>`;
const stateView=(i,title,sub,load)=>`<div class="state" style="position:absolute;left:24px;right:24px;top:180px;text-align:center">${load?`<div class="load">${[...Array(15)].map((_,k)=>`<i style="animation-delay:${(k%5+(k/5|0))*.09}s"></i>`).join('')}</div>`:`<span style="display:flex;justify-content:center;color:var(--ter)">${ico(i,96)}</span>`}<div style="font-size:20px;margin-top:22px">${title}</div><div class="q" style="margin-top:6px;font-size:13px;line-height:1.5">${sub}</div></div>`;
const TILES=()=>[['clock','Clock','Clock',4],['files','Files','Files',4],['weather','Weather','Weather',8,[['weather','Weather','Weather'],['calendar','Calendar','Calendar'],['photos','Photos','Photos']]],['phone','Phone','Phone',2],['system','Memory','Memory',2],['calendar','Calendar','Calendar',2],['health','Water','Water',1],['calc','Calculator','Calculator',1],['photos','Photos','Photos',4],['tasks','Tasks','Tasks',2],['notes','Notes','Notes',1],['camera','Camera','Camera',1],['music','Music','Media',2],['settings','Settings','Settings',2],['contacts','Contacts','Users',2]];
const SIZE={1:[1,1,'1×1'],2:[2,1,'2×1'],4:[2,2,'2×2'],8:[4,2,'4×2']};
// Peta blok: luas = ukuran.
const tree=(a,x,y,w,h)=>{if(a.length<2)return a.length?[{o:a[0],x,y,w,h}]:[];const t=a.reduce((s,o)=>s+o.v,0);let i=0,s=0;do s+=a[i++].v;while(i<a.length-1&&s+a[i].v/2<t/2);const r=s/t,A=a.slice(0,i),B=a.slice(i);return w>h?[...tree(A,x,y,w*r,h),...tree(B,x+w*r,y,w-w*r,h)]:[...tree(A,x,y,w,h*r),...tree(B,x,y+h*r,w,h-h*r)]};
// Blok kecil dibesarkan sedikit agar tetap bisa disentuh.
const blocks=(o,w,h,min=.045)=>{const m=Math.max(1,...o.c.map(c=>c.s));return tree(o.c.map(c=>({...c,v:Math.max(c.s,o.s*min,1),t:c.s/m})).sort((a,b)=>b.v-a.v),0,0,w,h)};
// Isi terbalik warna: teks yang sama, dua lapis, dipotong setinggi kadar.
const level=(html,p,w)=>`<div class="lay">${html}</div><div class="lay acc" ${w?`data-w="${p}"`:''} style="clip-path:inset(${100-p}% 0 0 0)" aria-hidden="true">${html}</div>`;
const track=(t,p,h,{n=100,at='',st=''}={})=>`<button class="tr" ${at} style="height:${h}px;${st}"><span class="t">${t}</span><i class="lay" aria-hidden="true" style="font-style:normal;clip-path:inset(0 ${100-p}% 0 0);${tint(n)}"><span class="t">${t}</span></i></button>`;
const curve=(w,h,top)=>{const X=i=>i*w/23,Y=t=>h-(t-20)/14*(h-top);let d=`M0 ${Y(TEMP[0])}`;const V=i=>Y(TEMP[cl(i,0,23)]);for(let i=1;i<24;i++)d+=`C${X(i-1)+w/69} ${V(i-1)+(V(i)-V(i-2))/6} ${X(i)-w/69} ${V(i)-(V(i+1)-V(i-1))/6} ${X(i)} ${V(i)}`;return{d:d+`V${h}H0Z`,X,Y}};
const calc=e=>{const t=e.match(/\d*\.?\d+|[-+×÷]/g)||[];if(!t.length)return null;let i=0;const num=()=>{let s=1;while(t[i]==='-'){s=-s;i++}return s*parseFloat(t[i++])},term=()=>{let v=num();while(t[i]==='×'||t[i]==='÷')v=t[i++]==='×'?v*num():v/num();return v};let v=term();while(t[i]==='+'||t[i]==='-')v=t[i++]==='+'?v+term():v-term();return Number.isFinite(v)?String(+v.toFixed(8)):null};
const memCells=(s,g,only=-1,n=16)=>{let o='',i=0;MEM.forEach((m,k)=>{for(let j=0;j<m[2];j++,i++)o+=`<i style="position:absolute;left:${(i%n)*(s+g)}px;top:${(i/n|0)*(s+g)}px;width:${s}px;height:${s}px;border-radius:${s/5}px;background:${mix([100,58,80,32,9][k])};opacity:${only<0||only===k?1:.22}"></i>`});return o};


const head=(i,label,at,right=12,top=34)=>`<button data-a="${at}" aria-label="${label}" style="position:absolute;right:${right}px;top:${top}px;width:48px;height:48px;display:grid;place-items:center;z-index:2;border-radius:var(--r-tombol);background:var(--card);color:var(--fg)">${ico(i,24)}</button>`;
const cap=t=>`<div class="q" style="padding:8px 12px">${t}</div>`;
