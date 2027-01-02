/* Shell — Global Search Everything */
Object.assign(Phone.prototype, {
 /* ---- CARI SEMUA: satu kolom untuk semua yang ada di ponsel ---- */
 items(){const files=[];const walk=o=>o.c?o.c.forEach(walk):files.push(o);walk(DISK);return[...APPS.map(a=>['App',a[1],a[0],'Open','open:'+a[2]]),...PEOPLE.map((p,i)=>['Contact','Phone',p[0],p[1],'sr:p'+i]),...this.notes.map((x,i)=>['Note','Notes',x.split('\n')[0],'Note','sr:n'+i]),...files.map(f=>['File',f.i,f.n,size(f.s),'open:files']),...SETS.map(([i,n,a])=>['Setting',i,n,'Settings',a.startsWith('set:')?'sr:s'+a.slice(4):a])]},
 /* sebelum mengetik: yang paling mungkin dicari */

 searchHome(){const h=t=>`<div class="q" style="padding:8px 12px 6px">${t}</div>`,row=x=>`<div style="display:grid;grid-template-columns:repeat(4,1fr);gap:6px">${x}</div>`,
  cell=(a,label,top)=>`<button data-a="${a}" aria-label="${esc(label)}" style="height:64px;border-radius:var(--r-petak);background:var(--card);display:grid;place-items:center;align-content:center;gap:4px;font-size:12px;overflow:hidden">${top}<span style="max-width:72px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${esc(label)}</span></button>`;
  const apps=this.rec.slice(0,4),who=PEOPLE.slice(0,4);
  return(apps.length?h('Recent apps')+row(apps.map(([k,n,i])=>cell('open:'+k,n,ico(i,24))).join('')):'')+(who.length?h('People')+row(who.map((p,i)=>cell('card:'+i,p[0].split(' ')[0],`<span style="font-size:22px;line-height:24px;color:var(--acc)">${esc(p[0][0])}</span>`)).join('')):'')
   +(this.hist.length?h('Searched before')+this.hist.map((t,i)=>`<button data-a="sqr:${i}" style="display:flex;width:100%;height:48px;align-items:center;gap:12px;padding:0 12px;margin-bottom:4px;border-radius:var(--r-petak);background:var(--card);font-size:14px">${ico('Clock',20)}${esc(t)}</button>`).join(''):'')},

 do_sqr(i){this.sq=this.hist[+i];this.cr=this.sq.length;this.sy=0;this.draw()},

 search(){const q=this.sq.trim().toLowerCase(),m=q?this.items().filter(x=>x[2].toLowerCase().includes(q)):[],sum=/\d\s*[-+*x×÷/]\s*\d/.test(q)?calc(q.replace(/[*x]/g,'×').replace(/\//g,'÷').replace(/\s/g,'')):null;
  const rows=(sum!==null?track(`${ico('Calculator')}<span class="two">= ${sum}<small>${esc(q)}</small></span>`,100,64,{at:'data-a="open:calc"'}):'')+['App','Contact','Note','File','Setting'].map(g=>{const L=m.filter(x=>x[0]===g);return L.length?`<div class="q" style="padding:8px 12px">${g}s, ${L.length}</div>`+L.slice(0,4).map(([,i,n,sub,a])=>track(`${ico(i)}<span class="two">${esc(n)}</span><small>${esc(sub)}</small>`,q.length/n.length*100,48,{n:34,at:`data-a="${a}"`})).join(''):''}).join('');
  return`<div class="lay" data-d="sc"><div class="sc" data-h="${this.kb?194:446}" style="top:96px;left:12px;right:12px">${q?rows||'<div class="q" style="padding:12px;font-size:14px">Nothing on this phone matches.</div>':this.searchHome()}</div></div><div style="position:absolute;inset:0 0 auto;height:96px;background:var(--base)"><div class="hd">Search<small>The bar is how much of the name you typed</small></div></div><div class="foot" style="height:${this.kb?350:98}px"></div><div class="deck" style="${this.kb?'bottom:288px;height:50px':''}"><button class="k f1" data-a="kb" aria-label="Search everything" style="justify-content:start;padding:0 16px;height:100%;font-size:16px">${ico('Search',20)}<span style="${this.sq||this.kb?'':'color:var(--ter)'}">${this.kb||this.sq?this.text():'Search everything'}</span></button></div>${this.kbd()}`},
});
