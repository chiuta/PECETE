import { buildPlan, Rollout, executeTick } from '../rollout.mjs';
import { rmSync, writeFileSync } from 'node:fs';
const sec=(t,bad)=>console.log((bad?'PROBLEMĂ ':'ok       ')+t);
const mon=Date.parse('2026-12-14T09:00:00Z');
const mk=(n=9,set={globalPerDay:50})=>{rmSync('/tmp/pecete-test-adv',{recursive:true,force:true});const apps=Array.from({length:n},(_,i)=>({repo:`chiuta/r${i}`,kind:'rust',ready:true}));const R=new Rollout('/tmp/pecete-test-adv/r.json','/tmp/pecete-test-adv/HALT');R.s.kinds=Object.fromEntries(apps.map(a=>[a.repo,'rust']));R.setPlan(buildPlan(apps,'2026-12-14',set));return[R,apps]};
{const[R]=mk();let n=0;const slow=async()=>{await new Promise(r=>setTimeout(r,40));n++;return{ok:true}};
 await Promise.all([1,2,3].map(()=>executeTick(R,{auto:{winget:['w']},runWorkflow:slow,execute:true,now:mon})));
 sec(`A. 3 tick-uri concurente: ${n} pornite pe winget (plafon 3/zi)`, n>3);}
const late=Date.parse('2027-03-01T09:00:00Z'), W=(R,st,w)=>Object.values(R.s.items).filter(i=>i.store===st&&i.wave===w);
const sent=(t,st,w,R)=>t.actions.filter(a=>a.store===st&&a.action!=='wait'&&W(R,st,w).some(x=>x.repo===a.repo)).length;
{const[R]=mk();for(const i of W(R,'winget',1)){R.markSubmitted(i.repo,'winget',mon);R.record(i.repo,'winget','rejected','4.3',mon+864e5)}
 sec('B1. val 2 NU pornește după val 1 respins',sent(R.tick(late,{onlyAuto:new Set(['winget'])}),'winget',2,R)>0);
 R.ack('winget');R.s.items['chiuta/r0|winget'].decidedAt=undefined;
 sec('B2. după „Continuă” val 2 poate porni',sent(R.tick(late,{onlyAuto:new Set(['winget'])}),'winget',2,R)===0);}
{const[R]=mk();for(const i of W(R,'winget',1))R.markSubmitted(i.repo,'winget',mon);
 sec('B3. val 2 nu pornește în perioada de observare',sent(R.tick(mon+864e5,{onlyAuto:new Set(['winget'])}),'winget',2,R)>0);
 sec('B4. val 2 pornește după observare, fără respingeri',sent(R.tick(Date.parse('2026-12-21T09:00:00Z'),{onlyAuto:new Set(['winget'])}),'winget',2,R)===0);}
{const[R]=mk();const apps2=[{repo:'chiuta/r0',kind:'rust',ready:true}];R.setPlan(buildPlan(apps2,'2026-12-14'));
 const t=R.tick(mon,{onlyAuto:new Set(['winget'])});sec('C. aplicații scoase din plan nu mai pornesc',t.actions.some(a=>a.action!=='wait'&&a.repo!=='chiuta/r0'));}
{const[R]=mk();writeFileSync('/tmp/pecete-test-adv/HALT','');R.halt(false,'reia');sec('D. „Reia" șterge fișierul HALT',R.killSwitch());}
