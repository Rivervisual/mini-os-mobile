/* App — Tasks */
Object.assign(Phone.prototype, {
 /* ---- TASKS: geser baris sejauh pekerjaan selesai ---- */
 tasks_(){const L=this.tasks,n=L.filter(t=>t[1]<100).length,av=L.reduce((a,t)=>a+t[1],0)/L.length;return`${hero(n,'left today',L.length?Math.round(av)+'% done. Hold a task to edit':'Nothing to do')}<div class="row" style="top:152px;left:12px;right:12px">${L.map(([t,p],i)=>track(`<span style="white-space:nowrap;overflow:hidden;text-overflow:ellipsis;${p===100?'text-decoration:line-through;opacity:.7':''}">${t}</span><small>${p===100?ico('Check',24):p?p+'%':''}</small>`,p,56,{n:p===100?34:100,at:`data-d="tk${i}" data-a="tk:${i}" data-l="hold:task.${i}" aria-label="${t}, ${p}%"`})).join('')}</div><div class="deck"><button class="k go f1" data-a="task+">${ico('Plus')} Add a task</button>${L.some(t=>t[1]===100)?`<button class="k" data-a="tkclear" aria-label="Remove done tasks">${ico('Trash')}</button>`:''}</div>`},

 /* ---- TUGAS ---- */
 'do_task+'(){if(this.tasks.length>=6)return this.toast('Finish or remove a task first','OK');this.edit_({title:'New task',fields:[['name','Task']],done:'Add',save:f=>{this.tasks.push([f.name,0]);this.draw()}})},
 do_tkclear(){const old=this.tasks;this.tasks=old.filter(t=>t[1]<100);this.undo_(old.length-this.tasks.length+' done tasks removed',()=>this.tasks=old)},
});
