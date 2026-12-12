import { buildPlan, Rollout, DEFAULT_SETTINGS, storesFor } from '../rollout.mjs';
import { rmSync, writeFileSync, existsSync, unlinkSync } from 'node:fs';
import assert from 'node:assert';
// 196 aplicatii: 150 html, 20 rust, 18 android, 5 extensii, 3 ios
const apps=[]; const mk=(n,k,c)=>{for(let i=0;i<c;i++)apps.push({repo:`chiuta/${k}-${i}`,kind:k,ready:i%5!==0})};
mk(0,'html',150);mk(0,'rust',20);mk(0,'android',18);mk(0,'extension',5);mk(0,'ios',3);
assert.equal(apps.length,196);
const plan=buildPlan(apps,'2026-12-14');
// html NU ajunge pe play/appstore implicit
assert.ok(!plan.items.some(i=>i.repo.includes('html')&&['play','appstore'].includes(i.store)));
assert.deepEqual(storesFor('html',true).sort(),['appstore','itch','msstore','play']);
// plafoane respectate
const S=DEFAULT_SETTINGS; const byDay={}; const byStoreDay={};
for(const i of plan.items){byDay[i.date]=(byDay[i.date]||0)+1;const k=i.store+i.date;byStoreDay[k]=(byStoreDay[k]||0)+1;
  const d=new Date(i.date+'T00:00:00Z').getUTCDay(); assert.ok(S.workdays.includes(d),'zi nepermisa '+i.date);}
assert.ok(Math.max(...Object.values(byDay))<=S.globalPerDay,'global/zi');
for(const [k,v] of Object.entries(byStoreDay)){const st=k.replace(/\d{4}-\d\d-\d\d$/,''); assert.ok(v<=S.limits[st].perDay,'perDay '+k)}
// prima unda canar = 3 pe magazin
for(const st of Object.keys(plan.summary)){const w1=plan.items.filter(i=>i.store===st&&i.wave===1).length;assert.ok(w1<=3,'canar '+st+' '+w1)}
// grup: max 3 / saptamana / magazin
const wk=(s)=>{const d=new Date(s+'T00:00:00Z');return new Date(d-((d.getUTCDay()+6)%7)*864e5).toISOString().slice(0,10)};
const gw={};for(const i of plan.items){const k=i.store+wk(i.date)+i.repo.split('/')[1].split('-')[0];gw[k]=(gw[k]||0)+1;assert.ok(gw[k]<=3,'grup '+k)}
console.log('programate:',plan.items.length,'pana la',plan.endDay);
for(const [s,m] of Object.entries(plan.summary))console.log(s.padEnd(11),String(m.count).padStart(4),m.first,'->',m.last,'valuri',m.waves);
// ---- stare, tick, intrerupatoare ----
const P='/tmp/pecete-test-rt/r.json',H='/tmp/pecete-test-rt/HALT'; rmSync('/tmp/pecete-test-rt',{recursive:true,force:true});
const R=new Rollout(P,H); R.s.kinds=Object.fromEntries(apps.map(a=>[a.repo,a.kind])); R.setPlan(plan);
const t0=Date.parse('2026-12-14T09:00:00Z'); // luni
let t=R.tick(t0,{onlyAuto:new Set(['itch','winget','snap'])});
console.log('tick luni:',t.actions.filter(a=>a.action!=='wait').length,'actiuni;',t.actions.filter(a=>a.action==='wait').length,'asteptari');
assert.ok(t.actions.filter(a=>a.action!=='wait').length<=S.globalPerDay);
for(const a of t.actions.filter(a=>a.action!=='wait'))R.markSubmitted(a.repo,a.store,t0);
// aceeasi zi, a doua rulare: nu mai trimite peste plafon
const t2=R.tick(t0+36e5,{onlyAuto:new Set(['itch'])}); assert.equal(t2.actions.filter(a=>a.action!=='wait').length,0,'plafon zilnic global');
// vineri nu se trimite
const fri=Date.parse('2026-12-18T09:00:00Z'); const tf=R.tick(fri,{}); assert.equal(tf.actions.filter(a=>a.action!=='wait').length,0);
// respingeri -> pauza magazin
const subs=Object.values(R.s.items).filter(i=>i.status==='submitted').slice(0,3);
const store=subs[0].store; const same=Object.values(R.s.items).filter(i=>i.store===store&&i.status==='submitted');
for(const i of same.slice(0,2))R.record(i.repo,i.store,'rejected','4.3 spam',t0+864e5);
const h=R.health(t0+2*864e5); console.log('store',store,'pauza:',h.stores[store].paused,h.stores[store].reason);
assert.ok(h.stores[store].paused||same.length<2);
// avertisment de cont -> oprire globala
const any=Object.values(R.s.items).find(i=>i.status==='queued'); R.record(any.repo,any.store,'warning','email Google',t0+2*864e5);
assert.ok(R.health(t0+3*864e5).global.halted); assert.equal(R.tick(t0+3*864e5,{}).actions.length,0);
R.halt(false,'ok',t0); R.s.items[any.repo+'|'+any.store].status='skipped'; R.s.items[any.repo+'|'+any.store].decidedAt=undefined;
// fisierul HALT = intrerupator de urgenta
writeFileSync(H,''); assert.ok(R.health(t0+4*864e5).global.halted); unlinkSync(H);
// persistenta
const R2=new Rollout(P,H); assert.equal(Object.keys(R2.s.items).length,Object.keys(R.s.items).length);
console.log('rollout: toate testele trec');
