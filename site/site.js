'use strict';
const $=id=>document.getElementById(id);
const buttons=selector=>Array.from(document.querySelectorAll(selector));
const initial=[
 {port:3000,name:'node.exe',project:'Storefront',pid:4216,ram:128,runtime:'Next.js'},
 {port:5173,name:'node.exe',project:'Dashboard',pid:8024,ram:84,runtime:'Vite'},
 {port:8000,name:'python.exe',project:'Catalog API',pid:6212,ram:62,runtime:'FastAPI'},
 {port:4321,name:'node.exe',project:'Docs',pid:7280,ram:46,runtime:'Astro'}
];
let servers,events,view,pausedOnly,checked;
const modal=$('modal');
function reset(){
 servers=initial.map(s=>({...s,paused:false}));
 events=['Detected four sample servers.'];
 checked=3000;
 $('port').value=checked;
 navigate('Ports');
}
function navigate(name){
 view=name;
 pausedOnly=false;
 $('query').value='';
 render();
}
function result(){
 if(checked===null){$('result').textContent='Enter a port from 1 to 65535 and select Check TCP.';return}
 const s=servers.find(s=>s.port===checked);
 let alt=checked;
 while(alt<=65535&&servers.some(x=>x.port===alt))alt++;
 $('result').textContent=s
  ?'Port '+checked+' · '+s.project+' is '+(s.paused?'paused but still holds this port':'running')+(alt<=65535?' · Try '+alt:'')
  :'Port '+checked+' is available in this demo.';
}
function show(html,big=false){
 modal.classList.toggle('large',big);
 $('body').innerHTML=html;
 modal.showModal();
}
function inspect(s){
 show('<h2>'+s.project+'</h2><p>'+s.name+' · PID '+s.pid+' · '+s.runtime+'</p><p>127.0.0.1:'+s.port+' · TCP · '+s.ram+' MB</p><p>'+(s.paused?'Paused · This process still holds its port.':'Running · Listening on localhost.')+'</p><small>Sample process in this browser demo.</small>');
}
function toggle(s){
 s.paused=!s.paused;
 events.unshift((s.paused?'Paused ':'Resumed ')+s.project+' on port '+s.port+'.');
 render();
 document.querySelector('[data-toggle="'+s.port+'"]')?.focus({preventScroll:true});
}
function end(s){
 show('<h2>End '+s.project+'?</h2><p>This removes the sample process on port '+s.port+' and frees the port in this demo. Your computer is unaffected.</p><div class="actions"><button id="cancel">Cancel</button><button id="confirm" class="stop">End sample</button></div>');
 $('cancel').onclick=()=>modal.close();
 $('confirm').onclick=()=>{
  servers=servers.filter(x=>x!==s);
  events.unshift('Ended '+s.project+' and released port '+s.port+'.');
  modal.close();render();
 };
}
function render(){
 $('page').textContent=view;
 $('sub').textContent={Ports:'Check ports and manage their processes.',Overview:'Review the sample workspace.',Projects:'Explore the projects behind each port.',History:'Changes made in this demo session.',Processes:'Select a port to inspect its process.'}[view];
 buttons('[data-page]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.page===view));
 $('ports').textContent=servers.length;
 $('procs').textContent=servers.length;
 $('paused').textContent=servers.filter(s=>s.paused).length;
 $('ram').textContent=servers.reduce((n,s)=>n+s.ram,0)+' MB';
 $('checker').hidden=view!=='Ports';
 $('filter').hidden=view==='History';
 $('filter').setAttribute('aria-pressed',pausedOnly);
 $('tabletitle').textContent={Ports:'Port details',Overview:'Workspace',Projects:'Projects',History:'Activity log',Processes:'Processes'}[view];
 result();
 const q=$('query').value.toLowerCase().trim();
 const history=view==='History';
 const list=history?events.filter(e=>e.toLowerCase().includes(q)):servers.filter(s=>(!pausedOnly||s.paused)&&[s.name,s.project,s.pid,s.port,s.runtime].join(' ').toLowerCase().includes(q));
 $('count').textContent=list.length+' '+(list.length===1?'result':'results');
 const project=view==='Projects'||view==='Overview';
 const labels='<div class="row labels"><span>Port</span><span>'+(project?'Project':'Process')+'</span><span>'+(project?'Runtime':'PID')+'</span><span>Memory</span><span>Status</span><span style="text-align:right">Actions</span></div>';
 $('rows').innerHTML=!list.length?'<div class="log">'+(!servers.length&&!history?'All demo servers ended. Select Reset to restore them.':'No matching entries. Try a different search or filter.')+'</div>':history?list.map(e=>'<div class="log">'+e+'</div>').join(''):labels+list.map(s=>
  '<div class="row"><button class="number" data-info="'+s.port+'" title="Inspect '+s.project+'">'+s.port+'</button><span class="name">'+(project?s.project:s.name)+'</span><span>'+(project?s.runtime:s.pid)+'</span><span>'+s.ram+' MB</span><span class="'+(s.paused?'held':'status')+'">'+(s.paused?'Paused':'Running')+'</span><div class="actions"><button data-toggle="'+s.port+'">'+(s.paused?'Continue':'Pause')+'</button><button class="stop" data-end="'+s.port+'">End</button></div></div>').join('');
}
$('rows').onclick=e=>{
 const b=e.target.closest('button');if(!b)return;
 const s=servers.find(x=>x.port===Number(b.dataset.info||b.dataset.toggle||b.dataset.end));
 if(!s)return;
 if(b.dataset.info)inspect(s);else if(b.dataset.toggle)toggle(s);else end(s);
};
$('reset').onclick=reset;
$('query').oninput=render;
$('port').oninput=()=>{checked=null;result()};
$('filter').onclick=()=>{pausedOnly=!pausedOnly;render()};
$('check').onsubmit=e=>{e.preventDefault();checked=Number($('port').value);result()};
buttons('[data-page]').forEach(b=>b.onclick=()=>navigate(b.dataset.page));
document.addEventListener('keydown',e=>{
 if((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()==='k'&&!modal.open){e.preventDefault();$('query').focus();$('query').select()}
 if(e.key==='Escape')menu(false);
});
function menu(open){$('nav').classList.toggle('open',open);$('menu').setAttribute('aria-expanded',open)}
$('menu').onclick=()=>menu(!$('nav').classList.contains('open'));
document.querySelector('nav').addEventListener('click',e=>{if(e.target.closest('a'))menu(false)});
const shot=$('zoom').querySelector('img');
buttons('[data-img]').forEach(b=>b.onclick=()=>{
 buttons('[data-img]').forEach(t=>t.setAttribute('aria-pressed',t===b));
 shot.src=b.dataset.img+'.png';shot.alt='OpenPort desktop '+b.dataset.img+' view';
});
$('zoom').onclick=()=>{show('',true);const img=shot.cloneNode();img.loading='eager';$('body').append(img)};
modal.onclick=e=>{if(e.target===modal)modal.close()};
const copyText=$('copy').innerHTML;
let timer;
buttons('[data-cmd]').forEach((b,i)=>b.onclick=()=>{
 buttons('[data-cmd]').forEach(t=>t.setAttribute('aria-pressed',t===b));
 $('cmd').textContent='openport-cli '+b.dataset.cmd;
 $('tip').textContent=['Show processes using port 3000.','Suggest a TCP port without reserving it.','List detected project directories.','Start the local MCP server over stdio.'][i];
 $('copy').innerHTML=copyText;
});
$('copy').onclick=async()=>{
 clearTimeout(timer);
 try{await navigator.clipboard.writeText($('cmd').textContent);$('copy').textContent='Copied'}
 catch{const r=document.createRange();r.selectNodeContents($('cmd'));getSelection().removeAllRanges();getSelection().addRange(r);$('copy').textContent='Press Ctrl+C'}
 timer=setTimeout(()=>$('copy').innerHTML=copyText,2000);
};
reset();
