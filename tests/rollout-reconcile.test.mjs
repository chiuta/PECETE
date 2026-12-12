import { buildPlan, Rollout, executeTick, reconcile, localDay } from '../rollout.mjs';
import { rmSync } from 'node:fs'; import assert from 'node:assert';
rmSync('/tmp/pecete-test-pecete-test-rt5',{recursive:true,force:true});
const apps=Array.from({length:4},(_,i)=>({repo:`chiuta/r${i}`,kind:'rust',ready:true}));
const R=new Rollout('/tmp/pecete-test-pecete-test-rt5/r.json','/tmp/pecete-test-pecete-test-rt5/HALT'); R.s.kinds=Object.fromEntries(apps.map(a=>[a.repo,'rust'])); R.setPlan(buildPlan(apps,'2026-12-14'));
const mon=Date.parse('2026-12-14T09:00:00Z'); const evs=[]; R.onEvent=e=>evs.push(e.type);
await executeTick(R,{auto:{winget:['winget.yml']},runWorkflow:async()=>({ok:true}),execute:true,now:mon});
const sub=Object.values(R.s.items).filter(i=>i.status==='submitted'); console.log('trimise:',sub.length); assert.ok(sub.length);
const first=sub[0].repo;
const getRuns=async(repo)=>repo===first?[{status:'completed',conclusion:'failure',createdAt:new Date(mon+1000).toISOString()}]:[{status:'completed',conclusion:'success',createdAt:new Date(mon+1000).toISOString()}];
const out=await reconcile(R,{getRuns,workflowsOf:s=>s==='winget'?['winget.yml']:[],now:mon+36e5});
console.log(out); assert.equal(out.failed,1); assert.equal(R.s.items[first+'|winget']?.status ?? Object.values(R.s.items).find(i=>i.repo===first&&i.store==='winget').status,'failed');
assert.ok(evs.includes('dispatch_failed'));
// zi locala: 23:30 UTC la București (UTC+2) e deja ziua urmatoare
assert.equal(localDay(Date.parse('2026-12-14T23:30:00Z'),'Europe/Bucharest'),'2026-12-15'); console.log('reconcile+tz: OK');
