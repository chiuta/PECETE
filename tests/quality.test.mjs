import test from 'node:test'; import assert from 'node:assert/strict'; import { mkdtempSync } from 'node:fs'; import { tmpdir } from 'node:os'; import { join } from 'node:path';
import { scanText } from '../compliance.mjs'; import { auditHtml, contrast } from '../a11y.mjs'; import { policy } from '../privacy.mjs';
import { BuildCache } from '../buildcache.mjs'; import { classifyFailure, canRetry } from '../retry.mjs'; import { Memento, addDaysISO } from '../memento.mjs';
import { checklist } from '../assistant.mjs'; import { rejections, calibration, pilot, categorize } from '../dash.mjs';
const tmp = () => mkdtempSync(join(tmpdir(), 'q-'));
test('compliance: afirmații medicale, mărci, disclaimer', () => {
  const r = scanText({ title: 'WD-40 pentru toți', short: 'Vindecă durerea cu acupunctură', full: 'Aplicație despre acupunctură.' });
  const ids = r.findings.map((f) => f.id); assert.ok(ids.includes('medical') && ids.includes('trademark') && ids.includes('disclaimer'));
  assert.ok(r.score < 60); assert.ok(r.disclaimers.length >= 1);
  const ok = scanText({ title: 'Atlas de origami', short: 'Modele pas cu pas, offline', full: 'Învață origami. Aplicație educativă.' });
  assert.deepEqual(ok.findings, []); assert.equal(ok.score, 100);
  const d = scanText({ full: 'Chiromanție pentru distracție. Aplicație de divertisment, nu oferă predicții reale.' }); assert.ok(!d.findings.some((f) => f.id === 'disclaimer'));
  assert.ok(scanText({ title: 'Cel mai bun joc 🎮' }).findings.some((f) => f.id === 'emoji'));
  assert.ok(scanText({ short: 'rapid rapid rapid rapid' }).findings.some((f) => f.id === 'stuffing'));
  assert.ok(!scanText({ full: 'Funcționează pe Android și Windows' }).findings.some((f) => f.id === 'store-names'), 'numele platformelor sunt tolerate în descrierea lungă');
  assert.ok(scanText({ title: 'App pentru Android' }).findings.some((f) => f.id === 'store-names'));
});
test('a11y: probleme tipice și pagină curată', () => {
  const bad = auditHtml('<html><head></head><body><img src=a><input type=text><button></button><div onclick="x()">clic</div><style>a{color:#777;background:#888;outline:none}</style></body></html>');
  const ids = bad.findings.map((f) => f.id); for (const x of ['lang', 'title', 'viewport', 'img-alt', 'field-label', 'name', 'click-div', 'contrast', 'focus']) assert.ok(ids.includes(x), x);
  const good = auditHtml('<!doctype html><html lang="ro"><head><title>T</title><meta name="viewport" content="width=device-width,initial-scale=1"><style>a{color:#000;background:#fff}</style></head><body><h1>Titlu</h1><label for="n">Nume</label><input id="n"><img src=a alt="Poză"><button>Trimite</button></body></html>');
  assert.deepEqual(good.findings, []); assert.equal(good.score, 100); assert.ok(contrast('#000', '#fff') > 20); assert.equal(contrast('#fff', 'zzz'), null);
  assert.ok(auditHtml('<html lang=ro><title>t</title><meta name=viewport content="user-scalable=no"><script>var s="<img>"</script>').findings.some((f) => f.id === 'zoom'));
});
test('privacy: fără rețea, cu rețea și urmăritoare; escapare', () => {
  const a = policy({ name: 'App <X>', facts: {}, developer: 'Alexio', contact: 'a@b.ro', lang: 'ro' }); assert.ok(a.complete && a.html.includes('nu colectează') && a.html.includes('App &lt;X&gt;') && a.warnings.length === 0);
  const b = policy({ name: 'N', facts: { network: true, trackers: true, externalHosts: ['api.x.com'], permissions: ['INTERNET'] }, lang: 'en' });
  assert.ok(!b.complete && b.html.includes('api.x.com') && b.html.includes('[to be completed]') && b.warnings.length >= 2);
});
test('buildcache: nou, schimbat, neschimbat, forțat', () => {
  const c = new BuildCache(join(tmp(), 'b.json')); let p = c.plan({ 'a/x': 'a'.repeat(40) }); assert.equal(p[0].changed, true);
  c.mark('a/x', 'a'.repeat(40)); assert.equal(c.plan({ 'a/x': 'a'.repeat(40) })[0].changed, false); assert.equal(c.plan({ 'a/x': 'b'.repeat(40) })[0].changed, true);
  assert.equal(c.plan({ 'a/x': 'a'.repeat(40) }, { force: true })[0].changed, true); assert.equal(c.plan({ 'a/y': null })[0].changed, true); assert.throws(() => c.mark('a/x', '../x'));
  assert.equal(new BuildCache(c.path).get('a/x').sha, 'a'.repeat(40));
});
test('retry: rețea da, cod nu, limită de reîncercări', () => {
  assert.ok(classifyFailure('npm ERR! network ECONNRESET\n').retryable); assert.ok(classifyFailure('HTTP 429 Too Many Requests').retryable);
  assert.ok(!classifyFailure('error: could not compile `x`\nECONNRESET earlier').retryable, 'cod bate rețeaua');
  assert.ok(!classifyFailure('Bad credentials 401').retryable); assert.ok(!classifyFailure('').retryable); assert.equal(classifyFailure('ceva ciudat').kind, 'unknown');
  assert.ok(canRetry({}, 'k').ok); const now = Date.now(); assert.ok(!canRetry({ k: { n: 2, at: 0 } }, 'k', { now }).ok); assert.ok(!canRetry({ k: { n: 1, at: now - 1000 } }, 'k', { now }).ok); assert.ok(canRetry({ k: { n: 1, at: now - 3600e3 } }, 'k', { now }).ok);
});
test('memento: stări, repetare, validare', () => {
  const m = new Memento(join(tmp(), 'm.json')); const a = m.add({ title: 'Cheie', due: '2026-12-20', repeatDays: 365 }); m.add({ title: 'Vechi', due: '2026-12-01' }); m.add({ title: 'Departe', due: '2027-06-01' });
  const s = m.status('2026-12-12'); assert.deepEqual(s.map((x) => x.state), ['expirat', 'curând', 'ok']);
  m.done(a.id, '2026-12-12'); assert.equal(m.d.items.find((i) => i.id === a.id).due, addDaysISO('2026-12-20', 365));
  const v = m.d.items.find((i) => i.title === 'Vechi'); m.done(v.id, '2026-12-12'); assert.ok(!m.d.items.some((i) => i.title === 'Vechi'), 'fără repetare: dispare');
  assert.throws(() => m.add({ title: 'x', due: '12.12.2026' })); assert.throws(() => m.add({ title: '', due: '2026-01-01' }));
});
test('asistent: pași, progres, pași lipsă', () => {
  const c = checklist({ repo: 'a/x', store: 'play', listing: { title: 'T', short: 'S', full: 'F' }, shots: ['/s/1.png'], icon: '/i.png', answers: [['Colectează date?', 'Nu']], progress: { title: true } });
  assert.equal(c.done, 1); assert.ok(c.steps.some((s) => s.id === 'privacy' && s.kind === 'check') && c.steps.some((s) => s.id === 'ans0' && s.value === 'Nu') && c.steps.at(-1).id === 'submit'); assert.equal(c.steps[0].url, 'https://play.google.com/console');
  const e = checklist({ repo: 'a/x', store: 'appstore', listing: {} }); assert.ok(e.steps.some((s) => s.id === 'text-missing') && e.steps.some((s) => s.id === 'shots-missing'));
});
test('dash: categorii, repetări, calibrare, pilot', () => {
  assert.equal(categorize('Guideline 4.3 spam'), 'funcționalitate minimă / duplicat'); assert.equal(categorize('???'), 'altele');
  const items = { 1: { repo: 'a/1', store: 'play', status: 'rejected', note: 'Data safety greșit', score: 70 }, 2: { repo: 'a/2', store: 'play', status: 'rejected', note: 'privacy policy lipsă', score: 80 }, 3: { repo: 'a/3', store: 'play', status: 'live', score: 90 } };
  const r = rejections(items); assert.equal(r.total, 2); assert.equal(r.repeated[0].cat, 'confidențialitate'); assert.ok(Math.abs(r.rate - 2 / 3) < 1e-9);
  const c = calibration(items); assert.equal(c.enough, false); assert.match(c.note, /prea puține/);
  const many = {}; for (let i = 0; i < 12; i++) many[i] = { status: i % 2 ? 'live' : 'rejected', score: 85, repo: 'x/' + i, store: 'play' }; assert.equal(calibration(many).enough, true);
  const p = pilot([{ repo: 'a/h1', kind: 'html', score: 80 }, { repo: 'a/h2', kind: 'html', score: 90 }, { repo: 'a/r', kind: 'rust', score: 70 }, { repo: 'a/s', kind: 'android', score: 60, sim: 0.9 }, { repo: 'a/n', kind: 'android', score: 50, sim: 0.1 }]);
  assert.deepEqual(p.map((x) => x.repo), ['a/h2', 'a/r', 'a/n']);
});
import { runHealth } from '../health.mjs'; import { writeFileSync, mkdirSync } from 'node:fs'; import { dirname } from 'node:path';
test('health: cheie necriptată, copie lipsă, termen depășit', () => {
  const h = tmp(); writeFileSync(join(h, 'pecete.pub'), 'x'); writeFileSync(join(h, 'pecete.key'), 'x');
  const m = new Memento(join(h, 'memento.json')); m.add({ title: 'Vechi', due: '2020-01-01' });
  const r = runHealth({ home: h, root: dirname(new URL(import.meta.url).pathname), tz: 'UTC' }); const ids = r.problems.map((p) => p.id);
  assert.ok(ids.includes('key-plain') && ids.includes('backup') && ids.some((i) => i.startsWith('memento:'))); assert.equal(r.ok, false);
});
