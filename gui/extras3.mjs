// SPDX-License-Identifier: Apache-2.0
// Endpoint-uri: calitate (politici, accesibilitate, confidențialitate), build incremental, reîncercări, memento/sănătate, asistent, tablou.
import { readFileSync, writeFileSync, mkdirSync, existsSync, readdirSync, mkdtempSync, rmSync, statSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { secure } from '../secure.mjs';
import { scanText } from '../compliance.mjs';
import { auditHtml } from '../a11y.mjs';
import { policy } from '../privacy.mjs';
import { BuildCache } from '../buildcache.mjs';
import { classifyFailure, canRetry } from '../retry.mjs';
import { Memento, SUGGESTED } from '../memento.mjs';
import { checklist } from '../assistant.mjs';
import { rejections, calibration, pilot } from '../dash.mjs';
import { listingOf, dataSafety } from '../submission.mjs';
import { runHealth, todayISO } from '../health.mjs';
import { DEFAULT_TZ } from '../rollout.mjs';

const SHA = /^[0-9a-f]{40}$/;
export async function handleExtras3(c, { url, req, res, json, readBody }) {
  const p = url.pathname, post = req.method === 'POST', H = c.HOME;
  const rd = (f, d) => { try { return JSON.parse(readFileSync(join(H, f), 'utf8')); } catch { return d; } };
  const wr = (f, o) => { mkdirSync(dirname(join(H, f)), { recursive: true }); writeFileSync(join(H, f), JSON.stringify(o, null, 1)); secure(join(H, f)); };
  const stream = () => { res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' }); return (o) => res.write(JSON.stringify(o) + '\n'); };
  const repos = (b, n = 300) => (Array.isArray(b.repos) ? b.repos : []).filter((r) => !c.badRepo(r)).slice(0, n);
  const tz = () => c.loadSettings().tz || DEFAULT_TZ;
  const memento = () => new Memento(join(H, 'memento.json'));
  const tmp = () => mkdtempSync(join(tmpdir(), 'pecete-q-'));
  const walkHtml = (d, depth = 0, out = []) => { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.name.startsWith('.') || e.name === 'node_modules') continue; const f = join(d, e.name); if (e.isDirectory() && depth < 2) walkHtml(f, depth + 1, out); else if (/\.html?$/i.test(e.name) && out.length < 12 && statSync(f).size < 3e6) out.push(f); } return out; };
  try {
    /* ===== calitate ===== */
    if (p === '/api/quality/scan' && post) {
      const b = await readBody(req), out = stream();
      for (const repo of repos(b, 40)) {
        const name = repo.split('/')[1], d = tmp();
        try {
          const cl = await c.gh(['repo', 'clone', repo, join(d, name), '--', '--depth', '1', '-q']); if (cl.code !== 0) throw new Error(String(cl.err || cl.out).split('\n')[0] || 'clonare eșuată');
          const src = join(d, name), audit = rd(`audits/${name}.json`, null); const listing = listingOf({ name, facts: audit?.facts || { readme: existsSync(join(src, 'README.md')) ? readFileSync(join(src, 'README.md'), 'utf8') : '' } });
          const comp = scanText({ title: listing.title, short: listing.short, full: listing.full });
          const pages = walkHtml(src).map((f) => ({ file: f.slice(src.length + 1), ...auditHtml(readFileSync(f, 'utf8')) }));
          const a11y = pages.length ? { score: Math.min(...pages.map((x) => x.score)), pages: pages.map((x) => ({ file: x.file, score: x.score, findings: x.findings })), limits: pages[0].limits } : null;
          const rep = { repo, at: new Date().toISOString(), compliance: comp, a11y, hasText: listing.hasText }; wr(`quality/${name}.json`, rep);
          out({ repo, step: 'calitate', ok: true, ...rep });
        } catch (e) { out({ repo, step: 'calitate', ok: false, msg: e.message }); } finally { rmSync(d, { recursive: true, force: true }); }
      }
      c.journal('control calitate', {}); out({ step: 'final', ok: true }); return res.end();
    }
    if (p === '/api/privacy' && post) {
      const b = await readBody(req);
      if (c.badRepo(b.repo)) return json(400, { error: 'Depozit invalid' });
      const name = b.repo.split('/')[1], a = rd(`audits/${name}.json`, null); const facts = a?.facts || {};
      const contact = String(b.contact || '').slice(0, 120), developer = String(b.developer || '').slice(0, 120);
      if (contact && !/^[^\s<>"']+@[^\s<>"']+\.[^\s<>"']+$|^https?:\/\/[^\s<>"']+$/.test(contact)) return json(400, { error: 'Contactul trebuie să fie un e-mail sau o adresă web.' });
      const out = { warnings: [], files: [] }; if (!a?.facts) out.warnings.push('Nu există audit pentru această aplicație (pasul 5): politica nu poate ține cont de rețea, urmăritoare sau permisiuni. Rulează auditul întâi.');
      const dir = join(H, 'privacy', name); mkdirSync(dir, { recursive: true });
      for (const lang of ['ro', 'en']) { const r = policy({ name, facts, developer, contact, lang }); const f = join(dir, lang === 'ro' ? 'privacy.html' : 'privacy-en.html'); writeFileSync(f, r.html); out.files.push(f); if (lang === 'ro') { out.warnings.push(...r.warnings); out.complete = r.complete; } }
      out.dir = dir;
      if (b.publish) {
        if (!a?.facts) return json(400, { error: 'Rulează auditul înainte să publici politica.' });
        for (const [f, dest] of [['privacy.html', 'docs/privacy.html'], ['privacy-en.html', 'docs/privacy-en.html']]) await c.putFile(b.repo, dest, readFileSync(join(dir, f)), 'Adaugă politica de confidențialitate (PECETE)', 'Actualizează politica de confidențialitate (PECETE)');
        const owner = b.repo.split('/')[0]; out.url = `https://${owner}.github.io/${name}/privacy.html`; out.warnings.push('Fișierul este în docs/privacy.html. Activează GitHub Pages (Settings → Pages → ramura principală, folderul /docs) ca adresa să funcționeze.');
        const ids = rd('policy-urls.json', {}); ids[b.repo] = out.url; wr('policy-urls.json', ids);
      }
      c.journal('politică confidențialitate', { repo: b.repo, publicata: !!b.publish }); return json(200, out);
    }
    /* ===== build incremental ===== */
    const bc = () => new BuildCache(join(H, 'built.json'));
    if (p === '/api/incremental/plan' && post) {
      const b = await readBody(req), heads = {};
      for (const repo of repos(b, 300)) { const r = await c.gh(['api', `repos/${repo}/commits/HEAD`, '-q', '.sha']); const s = (r.out || '').trim(); heads[repo] = r.code === 0 && SHA.test(s) ? s : null; }
      return json(200, { plan: bc().plan(heads, { force: !!b.force }) });
    }
    if (p === '/api/incremental/mark' && post) {
      const b = await readBody(req), cache = bc(); let n = 0;
      for (const x of Array.isArray(b.items) ? b.items.slice(0, 400) : []) { if (c.badRepo(x?.repo) || !SHA.test(x?.sha || '')) continue; cache.mark(x.repo, x.sha); n++; }
      c.journal('build incremental marcat', { aplicatii: n }); return json(200, { marked: n });
    }
    /* ===== reîncercare automată ===== */
    if (p === '/api/rollout/retry' && post) {
      const out = stream(), tries = rd('retries.json', {}); c.RO.s = c.RO._load(); let n = 0;
      for (const it of Object.values(c.RO.s.items).filter((i) => i.status === 'failed')) {
        const key = it.repo + '|' + it.store, g = canRetry(tries, key);
        if (!g.ok) { out({ repo: it.repo, store: it.store, step: 'omis', ok: false, msg: g.why }); continue; }
        const wfs = (c.STORES.find((x) => x.id === it.store)?.templates || []).map((t) => 'pecete-publish-' + t); let done = false;
        for (const wf of wfs) {
          const ls = await c.gh(['run', 'list', '-R', it.repo, '--workflow', wf, '--limit', '1', '--json', 'databaseId,conclusion']); let run = null; try { run = JSON.parse(ls.out)[0]; } catch {}
          if (!run || run.conclusion === 'success') continue;
          const lg = await c.gh(['run', 'view', String(run.databaseId), '-R', it.repo, '--log-failed']); const cls = classifyFailure(lg.out);
          if (!cls.retryable) { out({ repo: it.repo, store: it.store, step: 'omis', ok: false, msg: `Nu reîncerc (${cls.kind}): ${cls.reason}` }); done = true; break; }
          const rr = await c.gh(['run', 'rerun', String(run.databaseId), '-R', it.repo, '--failed']);
          if (rr.code === 0) { tries[key] = { n: (tries[key]?.n || 0) + 1, at: Date.now() }; n++; out({ repo: it.repo, store: it.store, step: 'repornit', ok: true, msg: cls.reason }); } else out({ repo: it.repo, store: it.store, step: 'repornit', ok: false, msg: String(rr.err || rr.out).split('\n')[0] });
          done = true; break;
        }
        if (!done) out({ repo: it.repo, store: it.store, step: 'omis', ok: false, msg: 'Nu am găsit rularea eșuată.' });
      }
      wr('retries.json', tries); if (n) c.journal('reîncercări automate', { n }); out({ step: 'final', ok: true, retried: n }); return res.end();
    }
    /* ===== memento și sănătate ===== */
    if (p === '/api/memento' && !post) return json(200, { items: memento().status(todayISO(tz())), suggested: SUGGESTED, today: todayISO(tz()) });
    if (p === '/api/memento' && post) {
      const b = await readBody(req), m = memento();
      try {
        if (b.op === 'add') m.add(b); else if (b.op === 'done') m.done(String(b.id), todayISO(tz())); else if (b.op === 'remove') m.remove(String(b.id)); else return json(400, { error: 'Operație necunoscută' });
      } catch (e) { return json(400, { error: e.message }); }
      return json(200, { items: m.status(todayISO(tz())) });
    }
    if (p === '/api/health' && !post) return json(200, runHealth({ home: H, root: join(c.here, '..'), tz: tz() }));
    /* ===== asistent de completare ===== */
    if (p === '/api/assistant' && !post) {
      const repo = url.searchParams.get('repo') || '', store = url.searchParams.get('store') || '';
      if (c.badRepo(repo) || !/^[a-z]+$/.test(store)) return json(400, { error: 'Parametri invalizi' });
      const name = repo.split('/')[1], a = rd(`audits/${name}.json`, null), prog = rd('progress.json', {})[repo + '|' + store] || {};
      const listing = a?.facts ? listingOf({ name, facts: a.facts }) : {};
      const dir = (...x) => join(H, ...x), files = (d) => existsSync(d) ? readdirSync(d, { recursive: true }).map((f) => join(d, String(f))).filter((f) => /\.(png|jpe?g)$/i.test(f)) : [];
      const sd = dir('screens', name), shots = files(sd).filter((f) => !/pictograme/.test(f)), icon = files(join(sd, 'pictograme')).sort()[0];
      const answers = a?.facts ? dataSafety(a.facts, a.kind) : [];
      return json(200, checklist({ repo, store, listing, privacyUrl: rd('policy-urls.json', {})[repo], shots: shots.slice(0, 12), icon, translationsDir: existsSync(dir('translations', name)) ? dir('translations', name) : null, answers, progress: prog }));
    }
    if (p === '/api/assistant' && post) {
      const b = await readBody(req); if (c.badRepo(b.repo) || !/^[a-z]+$/.test(b.store || '') || !/^[\w-]{1,30}$/.test(b.step || '')) return json(400, { error: 'Parametri invalizi' });
      const all = rd('progress.json', {}), k = b.repo + '|' + b.store; (all[k] ||= {})[b.step] = !!b.done; wr('progress.json', all); return json(200, { ok: true });
    }
    /* ===== tablou: respingeri, calibrare, pilot ===== */
    if (p === '/api/dash' && !post) {
      c.RO.s = c.RO._load(); const items = c.RO.s.items || {};
      const best = {}; for (const i of Object.values(items)) if (typeof i.score === 'number' && (best[i.repo]?.score ?? -1) < i.score) best[i.repo] = { repo: i.repo, score: i.score };
      const apps = Object.values(best).map((x) => { const q = rd(`quality/${x.repo.split('/')[1]}.json`, null); return { ...x, kind: c.RO.s.kinds?.[x.repo] || 'html', ready: !q || (q.compliance?.findings || []).every((f) => f.sev !== 'blocant') }; });
      return json(200, { rejections: rejections(items), calibration: calibration(items), pilot: pilot(apps) });
    }
  } catch (e) { return json(e.status || (e.code === 'BAD' ? 400 : 500), { error: String(e.message || e) }); }
  return false;
}
