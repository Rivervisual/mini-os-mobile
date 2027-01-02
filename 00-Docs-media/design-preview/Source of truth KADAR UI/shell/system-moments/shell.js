/* Shell — System Moments (Volume, Alarm, Timeup, Power, Incoming Call) */
Object.assign(Phone.prototype, {
 volume(){return this.start()},

 /* ---- MOMEN SISTEM: geser naik sampai penuh untuk mematikan ---- */
 beat(){return`<div class="beat">${[...Array(28)].map((_,i)=>`<i style="animation-delay:${-((i*7)%11)/11}s;height:${30+70*Math.abs(Math.sin(i*.55))}%"></i>`).join('')}</div>`},

 stopper(h,k,verb='stop'){return`<div class="lay" data-d="rp">${level(h+`<div style="position:absolute;left:0;right:0;bottom:118px;display:grid;justify-items:center;gap:4px;font-size:14px">${ico('Up',24)}${this.rp>=95?'Release to '+verb:'Drag up to '+verb}</div>`,this.rp)}</div><div class="deck">${k}</div>`},

 alarm(){if(this.rs==='stopped')return`<div class="big" style="position:absolute;left:24px;top:120px;font-size:120px">05:30</div><div style="position:absolute;left:24px;top:250px;font-size:20px">Stopped<small class="q" style="display:block;margin-top:4px;font-size:13px">Rings again tomorrow</small></div><div class="deck"><button class="k f1" data-a="rg:again">${ico('Refresh')} Ring again</button></div>`;
  if(this.rs==='snoozed')return level(`<div class="hd">Snoozed<small>Fills back up until it rings</small></div><div class="big" style="position:absolute;left:24px;top:220px;font-size:128px">09:00</div>`,8)+`<div class="deck"><button class="k go f1" data-a="rg:stop">${ico('Check')} Stop now</button></div>`;
  return this.stopper(`<div class="hd">Alarm<small>Thursday, December 24</small></div><div class="big" style="position:absolute;left:24px;top:96px;font-size:172px;line-height:.84">05<br>30</div><div style="position:absolute;left:24px;right:24px;top:404px;height:56px;transform:scaleY(.62)">${this.beat()}</div>`,`<button class="k f1" data-a="rg:snooze">${ico('Sleep')} Snooze 9 minutes</button>`)},

 timeup(){const o=(performance.now()-this.tu)/1000;return this.stopper(`<div class="hd">Time is up<small>${Math.round(this.dur/60)} minute timer</small></div><div class="big" style="position:absolute;left:24px;top:130px;font-size:96px">+${p2(o/60)}:${p2(o%60)}</div><div class="q" style="position:absolute;left:24px;top:250px;font-size:14px">over time</div><div style="position:absolute;left:24px;right:24px;top:360px">${this.beat()}</div>`,`<button class="k f1" data-a="rg:more">${ico('Plus')} 1 minute</button><button class="k f1" data-a="rg:redo">${ico('Undo')} Restart</button>`)},

 /* ---- MENU DAYA: tarik barisnya sampai penuh ---- */
 power(){const G=(k,i,n,sub)=>`<button class="tr" data-d="${k}" aria-label="${n}" style="height:96px;margin-top:6px;border-radius:var(--r-tombol);background:var(--card)"><span class="t">${ico(i,32)}<span class="two">${n}<small>${sub}</small></span>${ico('Right',20)}</span><i class="lay" aria-hidden="true" style="font-style:normal;clip-path:inset(0 ${100-this[k]}% 0 0);${tint(100)}"><span class="t">${ico(i,32)}<span class="two">${n}<small>${this[k]>=95?'Release now':sub}</small></span></span></i></button>`;
  return`<div class="hd">Power<small>${this.bat}% battery, on for 3 h 12 min</small></div><div class="row" style="bottom:160px;left:12px;right:12px">${G('po','Power','Power off','Drag right until full')}${G('rb','Restart','Restart','Drag right until full')}</div><div class="deck" style="bottom:92px"><button class="k f1" data-a="open:lock">${ico('Lock')} Lock</button><button class="k f1" data-a="open:crop">${ico('Scan')} Screenshot</button></div><div class="deck"><button class="k f1" data-a="back">${ico('Close')} Cancel</button></div>`},

 gone(){return`<button data-a="pw:on" aria-label="Turn on" style="position:absolute;inset:0;background:#000;color:#8a8f99;text-align:center;font-size:14px">${this.dead==='rb'?'Restarting…':'Phone is off'}<br>Tap to turn on</button>`},

 incoming(){this.rfrom=this.scr==='ringing'?'lock':this.scr;this.rp=0;this.scr='ringing';this.draw()},
 ringing(){const[n,m]=PEOPLE[1]||['Unknown number','555 0000'];return this.stopper(`<div class="hd">Incoming call<small>Sample call, no modem yet</small></div><div class="big" style="position:absolute;left:24px;top:110px;font-size:88px;line-height:.95">${n.split(' ').join('<br>')}</div><div class="q" style="position:absolute;left:24px;top:300px;font-size:16px">${m}</div>`,`<button class="k f1" data-a="ans:no">${ico('PhoneOff')} Decline</button><button class="k" data-a="ans:msg" aria-label="Reply with a message" style="width:76px">${ico('Messages')}</button>`,'answer')},
 answer(){this.num=num((PEOPLE[1]||['','555 0000'])[1]);this.call=performance.now();this.mute={};this.cfrom=this.rfrom||'start';this.scr='call';this.draw()},
 do_ans(v){const n=(PEOPLE[1]||['Unknown number'])[0];if(v==='msg')return this.ask({title:'Decline and reply',items:['I will call you back','On my way','In a meeting'].map(x=>['Messages',x,()=>{this.do_ans('no');this.msgs.find(m=>m[0]===n)?.[2].push([1,x]);this.toast('Sent to '+n,'OK')}])});
  CALLS.unshift([n,'PhoneMissed','Declined',0]);this.scr=this.rfrom||'lock';this.draw()},
});
