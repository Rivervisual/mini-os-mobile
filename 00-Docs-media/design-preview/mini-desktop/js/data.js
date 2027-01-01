/* Data contoh (dari kadar.src.html) */
const D=(n,i,...c)=>({n,i,c,s:c.reduce((a,x)=>a+x.s,0)}),F=(n,i,s)=>({n,i,s});
const DISK=D('Storage','Drive',
  D('Android','Android',
    D('Brave','Globe',F('Cache','File',410),F('App','File',290)),
    D('Aurora Store','Store',F('Downloads','FileZip',240),F('App','File',60)),
    F('System image','File',980)
  ),
  D('Photos','Photos',
    D('Camera','Camera',F('IMG_0412.jpg','FileImage',9),F('IMG_0411.jpg','FileImage',7),F('IMG_0398.jpg','FileImage',6),F('Older','Folder',260)),
    F('Wallpapers','FileImage',48),
    F('Screenshots','FileImage',96)
  ),
  D('Videos','Video',F('Pantai.mp4','FileVideo',380),F('Ulang tahun.mp4','FileVideo',210)),
  D('Music','Media',F('Rekaman.ogg','FileAudio',90),F('Lagu.mp3','FileAudio',12)),
  D('Documents','FileText',F('Skripsi.pdf','FilePdf',38),F('Nota.txt','FileText',4),F('Backup.zip','FileZip',84))
);
const MEM=[['Android','Android apps',62],['Layers','System',17],['LayoutGrid','Mini OS',2],['Sync','Cache',19],['Memory','Free',28]];
const TEMP=[24,24,23,23,23,24,25,27,29,30,31,32,33,33,32,31,30,28,27,26,26,25,25,24];
const RAIN=[0,0,0,0,0,0,0,0,0,0,0,0,0,20,55,80,70,30,10,0,0,0,0,0];
const SKY=h=>RAIN[h]>50?['Rain','Hujan']:RAIN[h]>5?['Drizzle','Gerimis']:h<6||h>18?['MoonStars','Cerah malam']:h<10?['CloudSun','Cerah berawan']:['Sun','Cerah'];
const SONGS=[['Pagi di Ulee Lheue','Kamar Belakang',214],['Hujan Jam Tiga','Kamar Belakang',187],['Lampu Dermaga','Teras Utara',256],['Pulang','Teras Utara',142]];
const wav=(n,k=1)=>[...Array(n)].map((_,i)=>.16+.84*Math.abs(Math.sin(i*.9*k+1)*Math.sin(i*.23+k)*Math.cos(i*.061*k)));

const ACCENTS=[
  ['blue','#60cdff','#0078d4'],
  ['teal','#4cc2b7','#038387'],
  ['orchid','#c29df1','#8764b8'],
  ['rust','#f78a4f','#ca5010'],
  ['forest','#6ccb5f','#107c10'],
];
const CONNS=[
  ['usb','USB RNDIS','192.168.7.2 · 2 ms','Drive'],
  ['wifi','Wi-Fi','192.168.1.42 · 9 ms','Wifi'],
  ['webrtc','WebRTC','Relay UDP · 28 ms','Globe'],
];
const APPS={
  files:{id:'files',title:'Files',sub:'Petak',ico:'Files',def:{w:640,h:410},use:18},
  memory:{id:'memory',title:'Memory',sub:'Sel',ico:'Memory',def:{w:430,h:300},use:12},
  tasks:{id:'tasks',title:'Tasks',sub:'Lintasan',ico:'Tasks',def:{w:430,h:300},use:14},
  weather:{id:'weather',title:'Weather',sub:'Lengkung',ico:'Weather',def:{w:520,h:330},use:9},
  music:{id:'music',title:'Music',sub:'Sisir',ico:'Media',def:{w:440,h:340},use:21},
  notes:{id:'notes',title:'Notes',sub:'Catatan',ico:'Notes',def:{w:560,h:370},use:16},
  terminal:{id:'terminal',title:'Terminal',sub:'root@land',ico:'Cpu',def:{w:560,h:330},use:25},
  calc:{id:'calc',title:'Calculator',sub:'Pita',ico:'Calculator',def:{w:300,h:380},use:6},
  droid:{id:'droid',title:'DockDroid',sub:'Android 64-bit',ico:'Android',def:{w:390,h:460},use:31},
  settings:{id:'settings',title:'Settings',sub:'Mini OS Desktop',ico:'Settings',def:{w:500,h:400},use:8},
};
const PINNED=['files','memory','tasks','terminal','droid','settings'];

const tree=(a,x,y,w,h)=>{
  if(a.length<2)return a.length?[{o:a[0],x,y,w,h}]:[];
  const t=a.reduce((s,o)=>s+o.v,0);let i=0,s=0;
  do s+=a[i++].v;while(i<a.length-1&&s+a[i].v/2<t/2);
  const r=s/t,A=a.slice(0,i),B=a.slice(i);
  return w>h?[...tree(A,x,y,w*r,h),...tree(B,x+w*r,y,w-w*r,h)]:[...tree(A,x,y,w,h*r),...tree(B,x,y+h*r,w,h-h*r)];
};
const makeBlocks=(o,w,h,min=.05)=>{
  const m=Math.max(1,...o.c.map(c=>c.s));
  return tree(o.c.map(c=>({...c,v:Math.max(c.s,o.s*min,1),t:c.s/m})).sort((a,b)=>b.v-a.v),0,0,w,h);
};
const curvePath=(w,h,top)=>{
  const X=i=>i*w/23,Y=t=>h-(t-20)/14*(h-top);
  const V=i=>Y(TEMP[cl(i,0,23)]);
  let d=`M0 ${Y(TEMP[0])}`;
  for(let i=1;i<24;i++)d+=`C${X(i-1)+w/69} ${V(i-1)+(V(i)-V(i-2))/6} ${X(i)-w/69} ${V(i)-(V(i+1)-V(i-1))/6} ${X(i)} ${V(i)}`;
  return{d:d+`V${h}H0Z`,line:d,X,Y};
};
const evalCalc=e=>{
  const t=e.match(/\d*\.?\d+|[-+×÷]/g)||[];if(!t.length)return null;let i=0;
  const num=()=>{let s=1;while(t[i]==='-'){s=-s;i++}return s*parseFloat(t[i++])};
  const term=()=>{let v=num();while(t[i]==='×'||t[i]==='÷')v=t[i++]==='×'?v*num():v/num();return v};
  let v=term();while(t[i]==='+'||t[i]==='-')v=t[i++]==='+'?v+term():v-term();
  return Number.isFinite(v)?String(+v.toFixed(8)):null;
};

