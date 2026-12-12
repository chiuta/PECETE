import { Vault, totp, generatePassword } from '../vault.mjs';
import { rmSync, readFileSync } from 'node:fs';
import assert from 'node:assert';
// vector RFC 6238 (SHA-1, T=59, 8 cifre = 94287082)
assert.equal(totp('GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ', 59000, 8), '94287082');
assert.equal(totp('GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ', 1111111109000, 8), '07081804');
const p='/tmp/pecete-test-vt/vault.enc'; rmSync('/tmp/pecete-test-vt',{recursive:true,force:true});
const v=new Vault(p);
assert.throws(()=>v.init('scurta'));
v.init('o parola principala lunga');
const id=v.put({store:'itch',name:'itch.io',url:'https://itch.io/login',username:'alexio@gmail.com',password:'S3cret!pw',totp:'GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ',notes:'cod recuperare: abc'});
assert.equal(v.get(id,'password'),'S3cret!pw');
assert.ok(!JSON.stringify(v.list()).includes('S3cret'));
assert.ok(!JSON.stringify(v.list()).includes('abc'));
const raw=readFileSync(p,'utf8'); assert.ok(!raw.includes('S3cret')&&!raw.includes('itch.io')&&!raw.includes('alexio'));
v.lock(); assert.throws(()=>v.list());
const w=new Vault(p); assert.throws(()=>w.unlock('parola gresita'),/greșită/);
w.unlock('o parola principala lunga'); assert.equal(w.get(id,'username'),'alexio@gmail.com'); assert.equal(w.code(id).code.length,6);
// editare fara a goli parola
w.put({id,store:'itch',name:'itch.io',url:'u',username:'nou',password:''}); assert.equal(w.get(id,'password'),'S3cret!pw'); assert.equal(w.get(id,'username'),'nou');
// schimbare parola
w.changePassphrase('o parola principala lunga','alta parola principala lunga'); w.lock();
const z=new Vault(p); assert.throws(()=>z.unlock('o parola principala lunga')); z.unlock('alta parola principala lunga'); assert.equal(z.get(id,'password'),'S3cret!pw');
// tamper
const j=JSON.parse(readFileSync(p,'utf8')); j.ct=Buffer.from('x'+Buffer.from(j.ct,'base64').toString('latin1').slice(1),'latin1').toString('base64'); 
import { writeFileSync } from 'node:fs'; writeFileSync(p,JSON.stringify(j)); assert.throws(()=>new Vault(p).unlock('alta parola principala lunga'));
const g=generatePassword(24); assert.equal(g.length,24); assert.ok(/[a-z]/.test(g)&&/[A-Z]/.test(g)&&/\d/.test(g)&&/\W|_/.test(g));
console.log('vault: toate testele trec');
