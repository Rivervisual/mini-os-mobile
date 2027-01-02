/* App — Files & File Viewer */
Object.assign(Phone.prototype, {
 /* ---- FILES: ketuk = buka, tekan lama = pilih, pindah/salin lewat "Paste here" ---- */
 files(){if(this.fp)return this.fp==='trash'?this.ftrash():this.fbig();
  const o=this.dir(),ms=this.ms.map(n=>o.c.find(x=>x.n===n)).filter(Boolean),sel=ms.length,cb=this.fcl;
  const L=[...o.c].sort([(a,b)=>b.s-a.s,(a,b)=>a.n.localeCompare(b.n),(a,b)=>a.i.localeCompare(b.i)||b.s-a.s][this.fsort]),mx=Math.max(1,...L.map(x=>x.s));
  const hd=sel?[`${sel} selected`,`${size(ms.reduce((a,x)=>a+x.s,0))}, tap to add more`]:cb?[`${cb.copy?'Copy':'Move'} ${cb.names.length>1?cb.names.length+' items':esc(cb.names[0])}`,'Open the folder you want, then paste']:[esc(o.n),size(o.s)+(this.path.length?` in ${o.c.length} items`:' used, 6.1 GB free')];
  const chip=(t,at,on)=>`<button data-a="${at}" style="flex:none;height:48px;padding:0 12px;display:flex;align-items:center;gap:6px;border-radius:var(--r-tombol);font-size:13px;white-space:nowrap;${on?tint(100):'background:var(--card)'}">${t}</button>`;
  const crumbs=this.path.length?['Storage',...this.path].map((n,i,a)=>[n,i,a]).slice(-3).map(([n,i,a])=>chip(esc(n),'fup:'+i,i===a.length-1)).join(`<span class="q" style="align-self:center">${ico('Right',16)}</span>`):chip(ico('File',16)+' Large files','fpg:big')+chip(`${ico('Trash',16)} Trash${TRASH.length?', '+TRASH.length:''}`,'fpg:trash');
  const at=c=>`data-a="dir:${c.n}" data-l="fsel:${c.n}"`,mark=on=>on?'background:var(--fg);color:var(--base)':'';
  const body=!o.c.length?'':this.list?L.map(c=>{const on=this.ms.includes(c.n);return track(`${ico(on?'Check':c.i)} ${esc(c.n)}<small>${size(c.s)}</small>`,on?100:c.s/mx*100,56,{n:on?100:34,at:at(c)})}).join(''):blocks(o,340,394).map(b=>{const s=b.w>84&&b.h>62,on=this.ms.includes(b.o.n),i=on?'Check':b.o.i;return`<button class="blk" ${at(b.o)} aria-label="${b.o.n}, ${size(b.o.s)}" aria-pressed="${on}" style="left:${b.x}px;top:${b.y}px;width:${b.w-4}px;height:${b.h-4}px;border-radius:var(--r-petak);${mark(on)||tint(13+b.o.t*72)}"><span style="position:absolute;left:${s?12:8}px;top:${s?12:8}px">${ico(i,s?24:20)}</span>${b.h>56?`<span style="position:absolute;left:${s?12:8}px;right:8px;bottom:${s?12:8}px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-size:${s?15:12}px">${esc(b.o.n)}<small style="display:block;font-size:12px;opacity:.75">${size(b.o.s)}</small></span>`:`<span style="position:absolute;left:36px;right:8px;top:12px;font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${esc(b.o.n)}</span>`}</button>`}).join('');
  const key=(i,a,l,c='')=>`<button class="k ${c}" data-a="${a}" aria-label="${l}" ${sel?'style="flex:1;min-width:0;padding:0"':''}>${ico(i)}</button>`;
  const bar=sel?key('Close','fx:none','Cancel selection')+[['Move','move','Move'],['Copy','copy','Copy'],['Share','share','Share'],['Trash','del','Move to Trash']].map(([i,a,l])=>key(i,'fx:'+a,l,'f1')).join('')+key('More','fx:more','More'):cb?`<button class="k" data-a="fx:cancel">Cancel</button><button class="k go f1" data-a="fx:paste">${ico(cb.copy?'Copy':'Move')} Paste here</button>${key('FolderPlus','fnew','New folder')}`:`${key(this.list?'LayoutGrid':'List','list:'+(this.list?0:1),this.list?'Show as blocks':'Show as list')}${key('Sort','fx:sort','Sort')}${key('FolderPlus','fnew','New folder')}<button class="k f1" data-a="open:search">${ico('Search')} Find</button>`;
  return`<div class="hd" style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis">${hd[0]}<small>${hd[1]}</small></div>${o.c.length?'':stateView('Folder','Empty folder',cb?'Tap Paste here to put your files in it.':'Make a folder, or move files here.')}<div class="row" style="top:84px;left:12px;right:12px;display:flex;gap:4px;overflow:hidden">${crumbs}</div><div class="row" data-body style="top:140px;left:12px;height:398px;width:336px;overflow:${this.list?'auto':'hidden'}">${body}</div>${deck(bar)}`},

 fbig(){const all=[],walk=(o,p)=>o.c.forEach(x=>x.c?walk(x,[...p,x.n]):all.push([x,p]));walk(DISK,[]);const top=all.sort((a,b)=>b[0].s-a[0].s).slice(0,7),mx=top[0]?.[0].s||1;
  return`<div class="hd">Large files<small>Tap one to open its folder or delete it</small></div><div class="row" style="top:96px;left:12px;right:12px">${top.map(([x,p])=>track(`${ico(x.i)}<span class="two">${esc(x.n)}<small>${esc(p.join(' / ')||'Storage')}</small></span><small>${size(x.s)}</small>`,x.s/mx*100,60,{n:34,at:`data-a="fbg:${[...p,x.n].join('/')}"`})).join('')}</div>`},

 ftrash(){const sum=TRASH.reduce((a,t)=>a+t.x.s,0);
  return`<div class="hd">Trash<small>${TRASH.length?size(sum)+', tap an item to restore it':'Deleted files wait here'}</small></div>${TRASH.length?'':stateView('Trash','Trash is empty','Files you delete can be restored from here.')}<div class="row" style="top:96px;left:12px;right:12px;height:442px;overflow:auto">${TRASH.map((t,i)=>track(`${ico(t.x.i)}<span class="two">${esc(t.x.n)}<small>from ${esc(t.p.join(' / ')||'Storage')}</small></span><small>${size(t.x.s)}</small>`,100,60,{n:34,at:`data-a="ftr:${i}"`})).join('')}</div>${TRASH.length?deck(`<button class="k f1" data-a="fempty">${ico('Trash')} Empty Trash</button>`):''}`},

 /* ---- FILE ---- */
 nodes(){return this.path.reduce((a,n)=>[...a,a.at(-1).c.find(x=>x.n===n)],[DISK])},
 at_(p){return p.reduce((a,n)=>{const x=a&&a.at(-1).c.find(x=>x.n===n&&x.c);return x?[...a,x]:null},[DISK])||[DISK]},
 bump(N,d){N.forEach(y=>y.s+=d)},
 free_(o,n){const m=n.match(/^(.*?)(\.\w+)?$/);let k=2,r=n;while(o.c.some(y=>y.n===r))r=`${m[1]} (${k++})${m[2]||''}`;return r},
 trash_(p,names){const N=this.at_(p),o=N.at(-1),done=names.map(n=>o.c.find(x=>x.n===n)).filter(Boolean).map(x=>{const i=o.c.indexOf(x),t={x,p:[...p]};o.c.splice(i,1);this.bump(N,-x.s);TRASH.unshift(t);return[t,i]});this.ms=[];if(!done.length)return;
  this.undo_(done.length>1?done.length+' items in Trash':esc(done[0][0].x.n)+' in Trash',()=>[...done].reverse().forEach(([t,i])=>{const k=TRASH.indexOf(t);if(k<0)return;TRASH.splice(k,1);o.c.splice(i,0,t.x);this.bump(N,t.x.s)}))},
 do_fsel(n){if(this.fcl)return;if(!this.ms.includes(n))this.ms.push(n);this.draw()},
 do_fup(i){this.path=this.path.slice(0,+i);this.ms=[];this.draw()},
 do_fpg(v){this.fp=v;this.ms=[];this.draw()},
 do_fnew(){const o=this.dir(),n=this.free_(o,'New folder');this.edit_({title:'New folder',sub:'Inside '+o.n,fields:[['name','Name',n]],done:'Create',save:f=>{const name=this.free_(o,f.name);o.c.push(D(name,'Folder'));this.draw();this.toast(esc(name)+' created','OK')}})},
 do_fx(v){const N=this.nodes(),o=N.at(-1),ms=this.ms.map(n=>o.c.find(x=>x.n===n)).filter(Boolean),x=ms[0],cb=this.fcl;
  if(v==='none'){this.ms=[];return this.draw()}
  if(v==='cancel'){this.fcl=null;return this.draw()}
  if(v==='sort')return this.ask({title:'Sort by',items:[['File','Size'],['Edit','Name'],['Folder','Type']].map(([i,l],k)=>[k===this.fsort?'Check':i,l,()=>{this.fsort=k;this.list=1;this.draw()}])});
  if(v==='paste'){const from=this.at_(cb.from),src=from.at(-1),here=this.path.join('/'),L=cb.names.map(n=>src.c.find(y=>y.n===n)).filter(Boolean);
   if(!cb.copy&&from.length&&src===o)return this.toast('Already in this folder','OK');
   if(L.some(y=>y.c&&(here+'/').startsWith([...cb.from,y.n].join('/')+'/')))return this.toast('A folder cannot go inside itself','OK');
   const added=L.map(y=>{if(!cb.copy){src.c.splice(src.c.indexOf(y),1);this.bump(from,-y.s)}const z=cb.copy?structuredClone(y):y,old=z.n;z.n=this.free_(o,z.n);o.c.push(z);this.bump(N,z.s);return[z,y,old]});this.fcl=null;
   return this.undo_(`${added.length>1?added.length+' items':esc(added[0]?.[0].n||'')} ${cb.copy?'copied':'moved'}`,()=>added.forEach(([z,y,old])=>{o.c.splice(o.c.indexOf(z),1);this.bump(N,-z.s);if(!cb.copy){z.n=old;src.c.push(z);this.bump(from,z.s)}}))}
  if(!x)return;
  if(v==='move'||v==='copy'){this.fcl={copy:v==='copy',from:[...this.path],names:ms.map(y=>y.n)};this.ms=[];return this.draw()}
  if(v==='share'){if(ms.some(y=>y.c))return this.toast('Compress folders to share them','OK');return this.go('share',{op:1})}
  if(v==='del')return this.trash_(this.path,this.ms);
  if(v==='more')return this.ask({title:ms.length>1?ms.length+' selected':esc(x.n),items:[['Check','Select all',()=>{this.ms=o.c.map(y=>y.n);this.draw()}],...(ms.length>1?[]:[['Edit','Rename',()=>this.do_fx('rename')]]),['Folder','Compress to zip',()=>this.do_fx('zip')],['Info','Details',()=>this.do_fx('info')]]});
  if(v==='rename')return this.edit_({title:'Rename',sub:x.c?'Folder':'File',fields:[['name','Name',x.n]],save:f=>{if(o.c.some(y=>y!==x&&y.n===f.name))return this.toast('That name is taken','OK');x.n=f.name;this.ms=[];this.draw()}});
  if(v==='zip'){const s=Math.max(1,Math.round(ms.reduce((a,y)=>a+y.s,0)*.8)),n=this.free_(o,(ms.length>1?'Archive':x.n.replace(/\.\w+$/,''))+'.zip');o.c.push(F(n,'FileZip',s));this.bump(N,s);this.ms=[];this.draw();return this.toast(esc(n)+' created','OK')}
  if(v==='info'){const count=y=>y.c?y.c.reduce((a,z)=>a+count(z),0):1,n=ms.reduce((a,y)=>a+count(y),0);return this.ask({title:ms.length>1?ms.length+' items':esc(x.n),msg:`${size(ms.reduce((a,y)=>a+y.s,0))}, ${n} file${n===1?'':'s'}<br>In ${esc(['Storage',...this.path].join(' / '))}`,items:[]})}},
 do_fbg(v){const p=v.split('/'),n=p.pop(),x=this.at_(p).at(-1).c.find(y=>y.n===n);if(!x)return;this.ask({title:esc(n),msg:size(x.s)+' in '+esc(p.join(' / ')||'Storage'),items:[['ExternalLink','Open',()=>this.go('view',{doc:x,vp:0,vplay:0})],['Folder','Show in folder',()=>{this.fp='';this.path=p;this.ms=[n];this.draw()}],['Trash','Move to Trash',()=>this.trash_(p,[n])]]})},
 do_ftr(i){const t=TRASH[+i];if(!t)return;const gone=()=>TRASH.splice(TRASH.indexOf(t),1);this.ask({title:esc(t.x.n),msg:size(t.x.s),items:[['Sync','Restore',()=>{const N=this.at_(t.p),o=N.at(-1);gone();t.x.n=this.free_(o,t.x.n);o.c.push(t.x);this.bump(N,t.x.s);this.draw();this.toast('Restored to '+esc(o.n),'OK')}]],hold:['Delete forever',()=>{gone();this.draw()}]})},
 do_fempty(){this.ask({title:'Empty Trash?',msg:'These files cannot be restored after this.',items:[],hold:['Empty Trash',()=>{TRASH.length=0;this.draw()}]})},

 /* ---- PENAMPIL FILE: satu kerangka, isi mengikuti jenis ---- */
 view(){const x=this.doc||(this.doc={n:'Skripsi.pdf',i:'FilePdf',s:38}),i=x.i,name=esc(x.n);let body='',main=`<button class="k f1" data-a="vw">${ico('ExternalLink')} Open with…</button>`;
  const panel=(h,inner,st='')=>`<div style="position:absolute;left:12px;right:12px;top:96px;height:${h}px;border-radius:var(--r-petak);background:var(--card);overflow:hidden;${st}">${inner}</div>`;
  if(i==='FilePdf'){const n=12,k=this.vp||0;body=panel(372,`<div style="padding:24px"><div style="font-size:20px">${k?'Chapter '+Math.ceil(k/3):'Title page'}</div>${[92,100,86,96,70,100,90,94,60,98,88,40].map((w,j)=>`<i style="display:block;height:6px;width:${w-(k*7+j*3)%9}%;margin-top:${j?14:22}px;background:var(--ter);opacity:.45"></i>`).join('')}</div>`)+`<div style="position:absolute;left:12px;right:12px;top:478px">${track(`Page ${k+1} of ${n}<small>Drag to turn</small>`,(k+1)/n*100,48,{at:'data-d="vp"'})}</div>`}
  else if(i==='FileText')body=`<div class="lay" data-d="sc"><div class="sc" data-h="430" style="top:96px;left:24px;right:24px;font-size:15px;line-height:1.7">${['Nota belanja, contoh isi file.','Beras 5 kg','Minyak goreng 2 liter','Telur 1 papan','Kopi bubuk','Sabun cuci','Gas 3 kg','Total dibayar tunai.'].map(t=>`<p style="margin:0 0 10px">${t}</p>`).join('')}</div></div>`;
  else if(i==='FileImage')body=panel(430,`<div style="position:absolute;inset:0;background:linear-gradient(160deg,${mix(70)},${mix(14)} 60%,${mix(40)})"></div><div style="position:absolute;left:16px;bottom:14px;font-size:13px">Sample picture</div>`);
  else if(i==='FileVideo'||i==='FileAudio'){const on=this.vplay;main=`<button class="k go f1" data-a="vpl">${ico(on?'Pause':'Play',24)} ${on?'Pause':'Play'}</button>`;
   body=panel(372,`<div style="display:grid;place-items:center;height:100%;color:${on?'var(--acc)':'var(--ter)'}">${ico(i,96)}</div>`)+`<div style="position:absolute;left:12px;right:12px;top:478px">${track(`${on?'Playing':'Paused'}<small>Sample playback</small>`,on?36:0,48)}</div>`}
  else if(i==='FileZip'){main=`<button class="k go f1" data-a="vx">${ico('Folder',24)} Extract here</button>`;
   body=`<div class="row" style="top:96px;left:12px;right:12px">${cap('Inside, 3 items')}${[['FileImage','Foto KTP.jpg',6],['FilePdf','Ijazah.pdf',44],['FileText','Catatan.txt',34]].map(([k,n,z])=>track(`${ico(k)} ${n}<small>${size(z)}</small>`,z/x.s*100,56,{n:34})).join('')}</div>`}
  else body=stateView('File','No viewer for this file','Choose an app with Open with.');
  return`<div class="hd" style="padding-right:24px">${name}<small>${size(x.s)}</small></div>${body}${deck(`${main}${main.includes('"vw"')?'':`<button class="k" data-a="vw" aria-label="Open with">${ico('ExternalLink')}</button>`}<button class="k" data-a="vs" aria-label="Share">${ico('Share')}</button><button class="k" data-a="vd" aria-label="Delete">${ico('Trash')}</button>`)}`},
 do_vw(){this.go('openw',{op:1})},do_vs(){this.go('share',{op:1})},
 do_vpl(){this.vplay^=1;this.draw()},
 do_vd(){const n=this.doc.n;this.back();if(this.scr!=='files')return;this.trash_(this.path,[n])},
 do_vx(){const N=this.nodes(),o=N.at(-1),x=this.doc,name=x.n.replace(/\.zip$/i,'');if(o.c.some(y=>y.n===name))return this.toast('Already extracted here','OK');
  o.c.push(D(name,'Folder',F('Foto KTP.jpg','FileImage',6),F('Ijazah.pdf','FilePdf',44),F('Catatan.txt','FileText',34)));N.forEach(y=>y.s+=84);this.back();this.draw();this.toast('Extracted to '+esc(name),'OK')},
});
