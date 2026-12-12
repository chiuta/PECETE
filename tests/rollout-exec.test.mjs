import { buildPlan, Rollout, executeTick } from '../rollout.mjs';
import { rmSync } from 'node:fs'; import assert from 'node:assert';
rmSync('/tmp/pecete-test-rt2',{recursive:true,force:true});
const apps=Array.from({length:12},(_,i)=>({repo:`chiuta/r${i}`,kind:'rust',ready:true}));
const R=new Rollout('/tmp/pecete-test-rt2/r.json','/tmp/pecete-test-rt2/HALT'); R.s.kinds=Object.fromEntries(apps.map(a=>[a.repo,'rust'])); R.setPlan(buildPlan(apps,'2026-12-14'));
const mon=Date.parse('2026-12-14T09:00:00Z'); const calls=[];
const ok=async(r,t)=>{calls.push(r+t);return{ok:true}};
let t=await executeTick(R,{auto:{winget:['winget.yml'],snap:['snap.yml']},runWorkflow:ok,execute:true,now:mon});
console.log(t.actions.map(a=>a.action+':'+a.store+':'+a.repo).join(' '));
assert.ok(calls.length>0); assert.ok(t.actions.every(a=>a.action!=='dispatch'));
// dry-run nu porneste nimic
const n=calls.length; await executeTick(R,{auto:{winget:['w']},runWorkflow:ok,execute:false,now:mon+864e5}); assert.equal(calls.length,n);
// 3 esecuri consecutive -> pauza magazin
const bad=async()=>({ok:false,msg:'403'});
for(let d=2;d<=4;d++) await executeTick(R,{auto:{winget:['winget.yml'],snap:['snap.yml']},runWorkflow:bad,execute:true,now:mon+d*864e5-0});
const h=R.health(mon+4*864e5+36e5); console.log(Object.entries(h.stores).map(([k,v])=>k+':'+(v.paused?'PAUZA '+v.reason:'ok')).join(' | '));
console.log('OK');
