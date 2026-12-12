import { createServer } from 'node:http'; import assert from 'node:assert'; import { generateKeyPairSync, createVerify, createPublicKey } from 'node:crypto';
import { checkAll, applyToRollout, APPLE_STATE } from '../status.mjs'; import { Rollout, buildPlan } from '../rollout.mjs'; import { rmSync } from 'node:fs';
const ec = generateKeyPairSync('ec', { namedCurve: 'P-256' }), rsa = generateKeyPairSync('rsa', { modulusLength: 2048 });
const ecPem = ec.privateKey.export({ type: 'pkcs8', format: 'pem' }), rsaPem = rsa.privateKey.export({ type: 'pkcs8', format: 'pem' });
const seen = []; let appleState = 'REJECTED';
const srv = createServer((req, res) => { let b = ''; req.on('data', (d) => (b += d)); req.on('end', () => {
  seen.push(req.method + ' ' + req.url); const send = (c, o) => { res.writeHead(c, { 'content-type': 'application/json' }); res.end(typeof o === 'string' ? o : JSON.stringify(o)); };
  const u = req.url;
  if (u.startsWith('/lookup')) return send(200, { resultCount: u.includes('com.x.live') ? 1 : 0, results: [{ version: '1.2' }] });
  if (u.startsWith('/store/apps/details')) return send(u.includes('exists') ? 200 : 404, 'x');
  if (u.startsWith('/api/v1/packages/')) return send(u.includes('com.fd.yes') ? 200 : 404, { packageName: 'com.fd.yes', suggestedVersionName: '3.0' });
  if (u.startsWith('/v1/apps?')) { const [, tok] = /Bearer (.+)/.exec(req.headers.authorization) || []; const [h, p, s] = tok.split('.'); assert.equal(JSON.parse(Buffer.from(h, 'base64url')).alg, 'ES256'); const ok = require_verify(h + '.' + p, s, ec.publicKey); assert.ok(ok, 'semnatura ES256'); return send(200, { data: [{ id: '77' }] }); }
  if (u.startsWith('/v1/apps/77/appStoreVersions')) return send(200, { data: [{ attributes: { appVersionState: appleState, versionString: '2.0' } }] });
  if (u === '/token') { const a = new URLSearchParams(b).get('assertion'); const [h, p, s] = a.split('.'); assert.ok(require_verify(h + '.' + p, s, rsa.publicKey, 'rsa')); return send(200, { access_token: 'gtok' }); }
  if (u.endsWith('/edits') && req.method === 'POST') return send(200, { id: 'E1' });
  if (u.includes('/edits/E1/tracks/production')) return send(200, { releases: [{ status: 'completed' }] });
  if (u.includes('/edits/E1') && req.method === 'DELETE') { seen.push('EDIT-DELETED'); return send(204, ''); }
  if (u.includes('/oauth2/token')) return send(200, { access_token: 'mtok' });
  if (u.match(/\/v1.0\/my\/applications\/[^/]+$/)) return send(200, { pendingApplicationSubmission: { id: 'S9' } });
  if (u.endsWith('/submissions/S9/status')) return send(200, { status: 'CertificationFailed', statusDetails: { errors: [{ details: 'Politica 10.1' }] } });
  if (u === '/api/oauth2/v1/token') return send(200, { access_token: 'htok' });
  if (u.startsWith('/api/publish/v2/app-info')) return send(200, { appInfo: { releaseState: 3 } });
  send(404, {});
}); });
import { createVerify as cv } from 'node:crypto';
function require_verify(data, sig, pub, kind) { const v = cv(kind === 'rsa' ? 'RSA-SHA256' : 'SHA256').update(data); return kind === 'rsa' ? v.verify(pub, Buffer.from(sig, 'base64url')) : v.verify({ key: pub, dsaEncoding: 'ieee-p1363' }, Buffer.from(sig, 'base64url')); }
await new Promise((r) => srv.listen(0, '127.0.0.1', r)); const base = 'http://127.0.0.1:' + srv.address().port;
const bases = { apple: base, play: base, fdroid: base, izzy: base, snap: base, amo: base, msstore: base, asc: base, googleToken: base + '/token', playApi: base, msLogin: base, msApi: base, huawei: base };
// public
let r = await checkAll({ appstore: 'com.x.live', play: 'exists.pkg', fdroid: 'com.fd.yes', izzy: 'com.no' }, { mode: 'public', bases });
assert.equal(r.appstore.state, 'live'); assert.equal(r.play.state, 'live'); assert.equal(r.fdroid.state, 'live'); assert.equal(r.izzy.state, 'unknown');
// private
const env = { ASC_KEY_ID: 'K1', ASC_ISSUER_ID: 'I1', ASC_KEY: ecPem, PLAY_SERVICE_ACCOUNT_JSON: JSON.stringify({ client_email: 'a@b.iam', private_key: rsaPem }), MS_TENANT_ID: 't', MS_CLIENT_ID: 'c', MS_CLIENT_SECRET: 's', HUAWEI_CLIENT_ID: 'h', HUAWEI_CLIENT_SECRET: 'hs' };
r = await checkAll({ appstore: 'com.x.rej', play: 'com.p', msstore: '9ABC', huawei: '123' }, { mode: 'private', env, bases });
assert.equal(r.appstore.state, 'rejected'); assert.equal(r.play.state, 'live'); assert.equal(r.msstore.state, 'rejected'); assert.match(r.msstore.note, /10\.1/); assert.equal(r.huawei.state, 'unknown'); assert.match(r.huawei.raw, /3/);
assert.ok(seen.includes('EDIT-DELETED'), 'editia Play stearsa');
r = await checkAll({ appstore: 'x' }, { mode: 'private', env: {}, bases }); assert.match(r.appstore.note, /lipsesc/);
appleState = 'SOMETHING_NEW'; r = await checkAll({ appstore: 'com.x.rej' }, { mode: 'private', env, bases }); assert.equal(r.appstore.state, 'unknown');
// aplicare in rollout: doar inainte, doar pentru submitted/in_review
rmSync('/tmp/pecete-test-st', { recursive: true, force: true });
const R = new Rollout('/tmp/pecete-test-st/r.json', '/tmp/pecete-test-st/HALT'); R.s.kinds = { 'chiuta/a': 'android' }; R.setPlan(buildPlan([{ repo: 'chiuta/a', kind: 'android', ready: true }], '2026-12-14'));
const it = Object.values(R.s.items).find((i) => i.store === 'play'); R.markSubmitted(it.repo, 'play');
assert.deepEqual(applyToRollout(R, 'chiuta/a', { play: { state: 'unknown', raw: 'x', source: 'private' } }), []);
assert.equal(applyToRollout(R, 'chiuta/a', { play: { state: 'in_review', raw: 'x', source: 'public' } }).length, 1);
assert.equal(applyToRollout(R, 'chiuta/a', { play: { state: 'live', raw: 'completed', source: 'private' } }).length, 1); assert.equal(R.s.items[Object.keys(R.s.items).find((k) => R.s.items[k] === it) || ''] ?.status ?? Object.values(R.s.items).find((i) => i.store === 'play').status, 'live');
assert.deepEqual(applyToRollout(R, 'chiuta/a', { play: { state: 'rejected', raw: 'x', source: 'private' } }), [], 'nu se coboara din live');
srv.close(); console.log('status: OK');
