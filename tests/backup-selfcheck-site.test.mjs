import { makeBackup, restoreBackup, listState } from '../backup.mjs'; import { writeManifest, selfCheck } from '../selfcheck.mjs'; import { buildSite } from '../site.mjs';
import { mkdirSync, writeFileSync, rmSync, readFileSync, appendFileSync } from 'node:fs'; import assert from 'node:assert'; import { generateKeyPairSync } from 'node:crypto';
rmSync('/tmp/pecete-test-bk',{recursive:true,force:true}); mkdirSync('/tmp/pecete-test-bk/h/audits',{recursive:true}); writeFileSync('/tmp/pecete-test-bk/h/rollout.json','{"a":1}'); writeFileSync('/tmp/pecete-test-bk/h/pecete.key','KEY'); writeFileSync('/tmp/pecete-test-bk/h/audits/x.json','{}'); writeFileSync('/tmp/pecete-test-bk/h/HALT','x');
console.log(listState('/tmp/pecete-test-bk/h')); const b=makeBackup('/tmp/pecete-test-bk/h','parola-lunga-123'); assert.equal(b.count,3);
assert.throws(()=>restoreBackup('/tmp/pecete-test-bk/n',b.json,'gresita-gresita-1'));
mkdirSync('/tmp/pecete-test-bk/n'); writeFileSync('/tmp/pecete-test-bk/n/rollout.json','{"a":2}');
let r=restoreBackup('/tmp/pecete-test-bk/n',b.json,'parola-lunga-123',{apply:true}); console.log(r.plan.map(p=>p.rel+':'+p.action).join(' ')); assert.ok(r.plan.find(p=>p.rel==='rollout.json').action==='conflict'); assert.equal(readFileSync('/tmp/pecete-test-bk/n/rollout.json','utf8'),'{"a":2}'); assert.equal(readFileSync('/tmp/pecete-test-bk/n/pecete.key','utf8'),'KEY');
r=restoreBackup('/tmp/pecete-test-bk/n',b.json,'parola-lunga-123',{apply:true,overwrite:true}); assert.equal(readFileSync('/tmp/pecete-test-bk/n/rollout.json','utf8'),'{"a":1}');
// selfcheck
const {publicKey,privateKey}=generateKeyPairSync('ed25519'); mkdirSync('/tmp/pecete-test-bk/kit',{recursive:true}); writeFileSync('/tmp/pecete-test-bk/kit/a.mjs','1'); writeFileSync('/tmp/pecete-test-bk/kit/b.mjs','2');
writeManifest('/tmp/pecete-test-bk/kit',privateKey.export({type:'pkcs8',format:'pem'})); const pub=publicKey.export({type:'spki',format:'pem'});
let s=selfCheck('/tmp/pecete-test-bk/kit',pub); assert.ok(s.ok&&s.signature==='valid'); appendFileSync('/tmp/pecete-test-bk/kit/a.mjs','x'); s=selfCheck('/tmp/pecete-test-bk/kit',pub); assert.ok(!s.ok&&s.changed[0]==='a.mjs'); console.log('selfcheck:',s.changed);
const h=buildSite([{repo:'chiuta/BRAZDA',tag:'v1',keyId:'abcd1234',assets:[{name:'brazda-win.exe',url:'https://x/y'},{name:'brazda.apk',url:'https://x/z'},{name:'SHA256SUMS',url:'https://x/s'}]}],{revoked:[{keyId:'dead',repo:'chiuta/x',at:'2026-12-01',reason:'<script>'}]});
assert.ok(h.includes('Windows')&&h.includes('Android')&&!h.includes('<script>alert')&&h.includes('&lt;script&gt;')); console.log('backup+selfcheck+site: OK');
