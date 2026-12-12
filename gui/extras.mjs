// SPDX-License-Identifier: Apache-2.0
// Endpoint-urile pentru pașii 9 (Unelte) și 10 (Siguranță). Primește contextul serverului ca să nu depindă circular de el.
import { readFileSync, writeFileSync, mkdirSync, existsSync, unlinkSync, readdirSync, mkdtempSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { seal, unseal } from '../seal.mjs';
import { secure } from '../secure.mjs';
import { keyIdOfPub } from '../keys.mjs';
import { compare, riskLevel } from '../similarity.mjs';
import { buildCollection } from '../collection.mjs';
import { buildKit } from '../submission.mjs';
import { buildSite } from '../site.mjs';
import { makeBackup, restoreBackup, listState } from '../backup.mjs';
import { selfCheck } from '../selfcheck.mjs';
import { markBackup } from '../health.mjs';
import { notify } from '../journal.mjs';
import { reconcile, DEFAULT_TZ } from '../rollout.mjs';

const NAME = /^[\w.-]{1,100}$/;
let fails = 0, lockUntil = 0;
const throttle = () => { if (Date.now() < lockUntil) throw Object.assign(new Error(`Prea multe încercări. Așteaptă ${Math.ceil((lockUntil - Date.now()) / 1000)} s.`), { status: 429 }); };
const failed = () => { if (++fails >= 5) lockUntil = Date.now() + Math.min(3600, 30 * 2 ** (fails - 5)) * 1000; };

export async function handleExtras(c, { url, req, res, json, readBody }) {
  const p = url.pathname, post = req.method === 'POST';
  const H = c.HOME, rd = (f, d) => { try { return JSON.parse(readFileSync(join(H, f), 'utf8')); } catch { return d; } };
  const wr = (f, o) => { mkdirSync(dirname(join(H, f)), { recursive: true }); writeFileSync(join(H, f), JSON.stringify(o, null, 1)); secure(join(H, f)); };
  const stream = () => { res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' }); return (o) => res.write(JSON.stringify(o) + '\n'); };
  try {
    // ---------- setări, notificări ----------
    if (p === '/api/settings' && !post) return json(200, { settings: c.loadSettings(), notify: c.notifyCfg(), key: c.keyState(), tz: DEFAULT_TZ, node: process.version });
    if (p === '/api/settings' && post) {
      const b = await readBody(req);
      const s = c.saveSettings(b.settings || {});
      if (b.notify) { const n = { desktop: !!b.notify.desktop, ntfyUrl: String(b.notify.ntfyUrl || '').slice(0, 200), ntfyTopic: String(b.notify.ntfyTopic || '').slice(0, 100) }; if (n.ntfyUrl && !/^https:\/\//.test(n.ntfyUrl)) return json(400, { error: 'Adresa ntfy trebuie să înceapă cu https://' }); wr('notify.json', n); }
      c.journal('setări', { ...s });
      return json(200, { settings: s, notify: c.notifyCfg() });
    }
    if (p === '/api/notify/test' && post) { const r = await notify(c.notifyCfg(), 'PECETE', 'Notificare de probă: dacă o vezi, alertele funcționează.'); return json(200, r || { ok: true }); }

    // ---------- protecția cheii principale ----------
    if (p.startsWith('/api/key/') && post) {
      const op = p.slice(9), b = await readBody(req), pass = String(b.pass || '');
      const encK = join(H, 'pecete.key.enc'), plainK = join(H, 'pecete.key'), encA = join(H, 'android.json.enc'), plainA = join(H, 'android.json');
      if (op === 'lock') { c.lockKeys(); return json(200, c.keyState()); }
      if (op === 'protect') {
        if (!existsSync(plainK)) return json(400, { error: existsSync(encK) ? 'Cheia este deja protejată.' : 'Nu există cheie.' });
        const pem = readFileSync(plainK); const enc = seal(pem, pass);
        if (Buffer.compare(unseal(enc, pass), pem) !== 0) return json(500, { error: 'Verificarea criptării a eșuat; nu am șters nimic.' });
        writeFileSync(encK, enc); secure(encK);
        if (existsSync(plainA)) { const a = readFileSync(plainA); const ea = seal(a, pass); if (Buffer.compare(unseal(ea, pass), a) !== 0) return json(500, { error: 'Verificare Android eșuată.' }); writeFileSync(encA, ea); secure(encA); unlinkSync(plainA); }
        unlinkSync(plainK); c.lockKeys(); c.journal('cheie protejată', {});
        return json(200, c.keyState());
      }
      throttle();
      if (op === 'unlock' || op === 'unprotect') {
        if (!existsSync(encK)) return json(400, { error: 'Cheia nu este protejată.' });
        let pem, android = null;
        try { pem = unseal(readFileSync(encK, 'utf8'), pass).toString('utf8'); if (existsSync(encA)) android = JSON.parse(unseal(readFileSync(encA, 'utf8'), pass).toString('utf8')); fails = 0; }
        catch { failed(); return json(400, { error: 'Parolă greșită sau fișier alterat.' }); }
        if (op === 'unlock') { c.MEM.pem = pem; c.MEM.android = android; c.armLock(); c.journal('cheie deblocată', {}); return json(200, c.keyState()); }
        writeFileSync(plainK, pem); secure(plainK); if (android) { writeFileSync(plainA, JSON.stringify(android)); secure(plainA); unlinkSync(encA); }
        unlinkSync(encK); c.lockKeys(); c.journal('protecție scoasă', {});
        return json(200, c.keyState());
      }
      return json(404, { error: 'Operație necunoscută' });
    }

    // ---------- chei pe aplicație ----------
    if (p === '/api/keys' && !post) { c.REG.reload(); return json(200, { repos: Object.entries(c.REG.d.repos).map(([repo, v]) => ({ repo, keyId: v.keyId, epoch: v.epoch, createdAt: v.createdAt, revoked: (v.revoked || []).length })), revoked: c.REG.revokedList() }); }
    if (p === '/api/keys/rotate' && post) {
      const b = await readBody(req); if (c.badRepo(b.repo)) return json(400, { error: 'Depozit invalid' });
      const dk = c.REG.rotate(c.masterPem(), b.repo, String(b.reason || 'rotație').slice(0, 120));
      c.journal('rotație cheie', { repo: b.repo, keyId: dk.keyId });
      const out = stream(); const ok = await c.install(b.repo, { installers: true, android: false, runNow: false }, out); out({ step: 'final', ok }); return res.end();
    }

    // ---------- asemănare ----------
    if (p === '/api/similarity') {
      if (post) {
        const dir = join(H, 'fp'); const fps = {};
        if (existsSync(dir)) for (const f of readdirSync(dir)) if (f.endsWith('.json')) { try { fps[f.slice(0, -5)] = JSON.parse(readFileSync(join(dir, f), 'utf8')); } catch {} }
        const r = compare(fps); const out = { at: new Date().toISOString(), count: Object.keys(fps).length, pairs: r.pairs.filter((x) => x.score >= 0.2).slice(0, 400).map((x) => ({ ...x, risk: riskLevel(x.score) })), per: r.per, native: Object.fromEntries(Object.entries(fps).map(([k, v]) => [k, (v.native || []).length])) };
        wr('similarity.json', out); return json(200, out);
      }
      return json(200, rd('similarity.json', { pairs: [], per: {}, count: 0 }));
    }

    // ---------- colecție ----------
    if (p === '/api/collection' && post) {
      const b = await readBody(req); const repos = (Array.isArray(b.repos) ? b.repos : []).filter((r) => !c.badRepo(r)).slice(0, 250);
      if (!repos.length) return json(400, { error: 'Alege aplicațiile HTML.' });
      const out = stream(); const tmp = mkdtempSync(join(tmpdir(), 'pecete-col-'));
      try {
        const apps = [];
        for (const repo of repos) {
          const name = repo.split('/')[1], d = join(tmp, name);
          const r = await c.gh(['repo', 'clone', repo, d, '--', '--depth', '1', '-q']);
          if (r.code !== 0) { out({ repo, step: 'clonare', ok: false, msg: String(r.err || r.out).split('\n')[0] }); continue; }
          apps.push({ name, dir: d, tags: Array.isArray(b.tags?.[repo]) ? b.tags[repo].map(String).slice(0, 4) : [] }); out({ repo, step: 'clonare', ok: true });
        }
        const slug = String(b.title || 'colectie').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '').slice(0, 40) || 'colectie';
        const dest = join(H, 'collection', slug);
        const r = buildCollection(apps, { out: dest, title: String(b.title || 'Colecția mea').slice(0, 60) });
        c.journal('colecție', { slug, count: r.count });
        out({ step: 'final', ok: true, dir: dest, count: r.count, skipped: r.skipped });
      } catch (e) { out({ step: 'final', ok: false, msg: e.message }); }
      finally { try { rmSync(tmp, { recursive: true, force: true }); } catch {} }
      return res.end();
    }

    // ---------- kit de trimitere ----------
    if (p === '/api/submission' && post) {
      const b = await readBody(req); if (c.badRepo(b.repo)) return json(400, { error: 'Depozit invalid' });
      const name = b.repo.split('/')[1]; const a = rd(`audits/${name}.json`, null);
      if (!a || !a.facts) return json(400, { error: 'Rulează mai întâi auditul (pasul 4) pentru această aplicație.' });
      const acc = c.loadAcc(); const kit = buildKit({ name, kind: a.kind || [], facts: a.facts, findings: a.findings || [], profile: acc.profile || {}, repoUrl: `https://github.com/${b.repo}` });
      const d = join(H, 'submission', name); mkdirSync(d, { recursive: true });
      for (const [f, t] of Object.entries(kit.files)) { writeFileSync(join(d, f), t); }
      return json(200, { dir: d, files: kit.files, warnings: kit.warnings });
    }

    // ---------- pagina de descărcări ----------
    if (p === '/api/site' && post) {
      const b = await readBody(req); const repos = (Array.isArray(b.repos) ? b.repos : []).filter((r) => !c.badRepo(r)).slice(0, 300);
      const out = stream(); const apps = []; c.REG.reload();
      for (const repo of repos) {
        const r = await c.gh(['release', 'view', '-R', repo, '--json', 'tagName,assets']);
        let rel = null; try { rel = JSON.parse(r.out); } catch {}
        const reg = c.REG.get(repo);
        apps.push({ repo, tag: rel?.tagName || '', keyId: reg?.keyId || c.keyState().id, assets: (rel?.assets || []).map((x) => ({ name: x.name, url: x.url, size: x.size })) });
        out({ repo, step: 'versiune', ok: !!rel, msg: rel ? rel.tagName : 'fără versiune publicată' });
      }
      const dir = join(H, 'site'); mkdirSync(dir, { recursive: true });
      writeFileSync(join(dir, 'index.html'), buildSite(apps, { title: String(b.title || 'Descărcări verificate').slice(0, 80), revoked: c.REG.revokedList() }));
      writeFileSync(join(dir, 'revoked.json'), JSON.stringify(c.REG.revokedList(), null, 1));
      out({ step: 'final', ok: true, dir, count: apps.length }); return res.end();
    }

    // ---------- jurnal ----------
    if (p === '/api/journal' && !post) { const n = Math.min(1000, Math.max(1, +url.searchParams.get('n') || 200)); return json(200, { entries: c.JOURNAL.tail(n) }); }
    if (p === '/api/journal/export' && !post) { res.writeHead(200, { 'content-type': 'text/plain; charset=utf-8', 'content-disposition': 'attachment; filename="pecete-jurnal.txt"' }); return res.end(c.JOURNAL.raw()); }

    // ---------- copie de rezervă ----------
    if (p === '/api/backup' && post) {
      const b = await readBody(req); const r = makeBackup(H, String(b.pass || '')); markBackup(H); c.journal('copie de rezervă', { fisiere: r.count });
      res.writeHead(200, { 'content-type': 'application/json', 'content-disposition': `attachment; filename="pecete-rezerva-${new Date().toISOString().slice(0, 10)}.json"` }); return res.end(r.json);
    }
    if (p === '/api/restore' && post) {
      const b = await readBody(req, 60e6); throttle();
      try { const r = restoreBackup(H, typeof b.data === 'string' ? b.data : JSON.stringify(b.data), String(b.pass || ''), { apply: !!b.apply, overwrite: !!b.overwrite }); fails = 0; if (b.apply) c.journal('restaurare', { fisiere: r.plan.length }); return json(200, r); }
      catch (e) { failed(); return json(400, { error: /parol|autentific|decript/i.test(e.message) ? 'Parolă greșită sau fișier alterat.' : e.message }); }
    }
    if (p === '/api/state/files' && !post) return json(200, { home: H, files: listState(H) });

    // ---------- integritatea kitului ----------
    if (p === '/api/selfcheck' && !post) { const root = join(c.here, '..'); let pub = null; try { pub = readFileSync(join(H, 'pecete.pub'), 'utf8'); } catch {} return json(200, selfCheck(root, pub)); }

    // ---------- recuperare ----------
    if (p === '/api/recovery' && !post) { const r = JSON.parse(readFileSync(join(c.here, 'recovery.json'), 'utf8')); return json(200, { ...r, profile: c.loadAcc().profile || {} }); }

    // ---------- rezultatul real al workflow-urilor ----------
    if (p === '/api/rollout/reconcile' && post) {
      const o = await reconcile(c.RO, {
        getRuns: async (repo, wf) => { const r = await c.gh(['run', 'list', '-R', repo, '--workflow', wf, '--limit', '5', '--json', 'status,conclusion,createdAt']); try { return JSON.parse(r.out); } catch { return []; } },
        workflowsOf: (store) => (c.STORES.find((x) => x.id === store)?.templates || []).map((t) => 'pecete-publish-' + t),
      });
      c.journal('verificare workflow-uri', o); return json(200, { ...o, ...c.rolloutState() });
    }
  } catch (e) { return json(e.status || (e.code === 'BAD' ? 400 : 500), { error: String(e.message || e) }); }
  return false;
}
