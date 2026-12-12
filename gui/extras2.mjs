// SPDX-License-Identifier: Apache-2.0
// Endpoint-uri: citirea rezultatelor din magazine, capturi de ecran, traduceri, canale independente.
import { readFileSync, writeFileSync, mkdirSync, existsSync, readdirSync, statSync, mkdtempSync, rmSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { tmpdir } from 'node:os';
import { secure } from '../secure.mjs';
import { checkAll, applyToRollout } from '../status.mjs';
import { captureApp, composeImages, makeIcons, findBrowser, PRESETS } from '../shots.mjs';
import { makeEngine, translateListing, writeListings, Memory, LANGS } from '../translate.mjs';
import { listingOf, LIM } from '../submission.mjs';
import * as CH from '../channels.mjs';

const VAR_TO_STORE = { PLAY_PACKAGE_NAME: 'play', IOS_BUNDLE_ID: 'appstore', MSSTORE_PRODUCT_ID: 'msstore', FIREFOX_ADDON_ID: 'extensions', HUAWEI_APP_ID: 'huawei', SNAP_NAME: 'snap' };
const NAME = /^[\w.-]{1,100}$/;

export async function handleExtras2(c, { url, req, res, json, readBody }) {
  const p = url.pathname, post = req.method === 'POST', H = c.HOME;
  const rd = (f, d) => { try { return JSON.parse(readFileSync(join(H, f), 'utf8')); } catch { return d; } };
  const wr = (f, o) => { mkdirSync(dirname(join(H, f)), { recursive: true }); writeFileSync(join(H, f), JSON.stringify(o, null, 1)); secure(join(H, f)); };
  const stream = () => { res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' }); return (o) => res.write(JSON.stringify(o) + '\n'); };
  const repos = (b, n = 300) => (Array.isArray(b.repos) ? b.repos : []).filter((r) => !c.badRepo(r)).slice(0, n);
  const tmp = () => mkdtempSync(join(tmpdir(), 'pecete-x-'));
  const clone = async (repo, dir) => { const r = await c.gh(['repo', 'clone', repo, dir, '--', '--depth', '1', '-q']); if (r.code !== 0) throw new Error(String(r.err || r.out).split('\n')[0] || 'clonare eșuată'); };
  const mainHtml = (d) => { const hs = readdirSync(d).filter((f) => /\.html?$/i.test(f)); return hs.length ? join(d, hs.includes('index.html') ? 'index.html' : hs.sort((a, b) => statSync(join(d, b)).size - statSync(join(d, a)).size)[0]) : null; };
  try {
    /* ===== rezultate din magazine ===== */
    if (p === '/api/status/ids' && !post) return json(200, rd('appids.json', {}));
    if (p === '/api/status/ids' && post) {
      const b = await readBody(req), o = {};
      for (const [repo, m] of Object.entries(b.ids || {})) { if (c.badRepo(repo)) continue; o[repo] = Object.fromEntries(Object.entries(m || {}).filter(([k, v]) => /^[a-z]+$/.test(k) && /^[\w.\-]{1,120}$/.test(String(v))).map(([k, v]) => [k, String(v)])); }
      wr('appids.json', o); c.journal('identificatori magazine', { aplicatii: Object.keys(o).length }); return json(200, o);
    }
    if (p === '/api/status/install' && post) {
      const b = await readBody(req), out = stream(), S = c.loadSettings(); let ok = 0;
      for (const repo of repos(b)) {
        try {
          const notes = []; const wf = await c.workflowContent(join(c.here, '..', 'templates', 'pecete-status.yml'), S, notes);
          await c.putFile(repo, '.pecete/status.mjs', readFileSync(join(c.here, '..', 'status.mjs')), 'Adaugă cititorul de stare PECETE', 'Actualizează cititorul de stare PECETE');
          await c.putFile(repo, '.github/workflows/pecete-status.yml', wf, 'Adaugă citirea stării din magazine (PECETE)', 'Actualizează citirea stării (PECETE)');
          out({ repo, step: 'instalat', ok: true, msg: notes.join(' · ') }); ok++;
        } catch (e) { out({ repo, step: 'instalat', ok: false, msg: e.message }); }
      }
      c.journal('status instalat', { ok }); out({ step: 'final', ok: true, done: ok }); return res.end();
    }
    if (p === '/api/status/run' && post) {
      const b = await readBody(req), out = stream();
      for (const repo of repos(b)) { const r = await c.gh(['workflow', 'run', 'pecete-status.yml', '-R', repo]); out({ repo, step: 'pornit', ok: r.code === 0, msg: r.code === 0 ? 'Citirea a pornit; adu rezultatele peste un minut.' : String(r.err || r.out).split('\n')[0] }); }
      out({ step: 'final', ok: true }); return res.end();
    }
    if (p === '/api/status/check' && post) {
      const b = await readBody(req), out = stream(), manual = rd('appids.json', {}); let changed = 0;
      c.RO.s = c.RO._load();
      for (const repo of repos(b)) {
        const ids = { ...(manual[repo] || {}) };
        const v = await c.gh(['variable', 'list', '-R', repo, '--json', 'name,value']); let vars = []; try { vars = JSON.parse(v.out); } catch {}
        for (const x of vars) { const st = VAR_TO_STORE[x.name]; if (st && x.value && !ids[st]) ids[st] = x.value; }
        if (ids.play) { ids.fdroid ||= ids.play; ids.izzy ||= ids.play; }
        let results = Object.keys(ids).length ? await checkAll(ids, { mode: 'public', bases: (() => { try { return JSON.parse(process.env.PECETE_STORE_BASES || '{}'); } catch { return {}; } })() }) : {};
        let source = 'public';
        if (b.collect) { // rezultatele citite în workflow-ul cu credențiale
          const ls = await c.gh(['run', 'list', '-R', repo, '--workflow', 'pecete-status.yml', '--limit', '1', '--json', 'databaseId,status,conclusion']);
          let run = null; try { run = JSON.parse(ls.out)[0]; } catch {}
          if (run && run.status === 'completed' && run.conclusion === 'success') {
            const d = tmp();
            try { const dl = await c.gh(['run', 'download', String(run.databaseId), '-R', repo, '-n', 'pecete-status', '-D', d]); const f = join(d, 'status.json');
              if (dl.code === 0 && existsSync(f)) { const priv = JSON.parse(readFileSync(f, 'utf8')); for (const [st, r] of Object.entries(priv)) if (r.state !== 'unknown' || !results[st]) results[st] = { ...r, source: 'private' }; source = 'public+private'; } }
            finally { rmSync(d, { recursive: true, force: true }); }
          } else if (run) out({ repo, step: 'workflow', ok: false, msg: `Citirea cu credențiale: ${run.status}${run.conclusion ? '/' + run.conclusion : ''}` });
        }
        const ch = applyToRollout(c.RO, repo, results); changed += ch.length;
        out({ repo, step: 'stare', ok: true, source, results, changed: ch });
      }
      if (changed) c.journal('stare citită din magazine', { schimbari: changed });
      out({ step: 'final', ok: true, changed }); return res.end();
    }

    /* ===== capturi de ecran ===== */
    if (p === '/api/shots/info' && !post) return json(200, { browser: findBrowser(), presets: PRESETS });
    if (p === '/api/shots' && post) {
      const b = await readBody(req), out = stream(); const stores = (Array.isArray(b.stores) ? b.stores : ['play', 'appstore', 'msstore']).filter((s) => PRESETS[s]);
      if (!c.badRepo(b.repo) && findBrowser()) {
        const name = b.repo.split('/')[1], d = tmp(), dest = join(H, 'screens', name);
        try {
          await clone(b.repo, join(d, name)); const src = join(d, name); const caption = String(b.caption || '').slice(0, 80); let files = [];
          const imgs = [];
          for (const rel of ['fastlane/metadata/android/ro/images/phoneScreenshots', 'fastlane/metadata/android/en-US/images/phoneScreenshots', 'screenshots', 'docs/screenshots']) { const dd = join(src, rel); if (existsSync(dd)) for (const f of readdirSync(dd).sort()) if (/\.(png|jpe?g)$/i.test(f)) imgs.push(join(dd, f)); }
          const html = mainHtml(src);
          if (html && b.mode !== 'images') { out({ step: 'captură', ok: true, msg: 'Se fotografiază aplicația HTML…' }); files = await captureApp(html, dest, stores, { caption }); }
          else if (imgs.length) { out({ step: 'compunere', ok: true, msg: `Se compun ${imgs.length} imagini din depozit…` }); files = await composeImages(imgs.slice(0, 8), dest, stores, { caption }); }
          else { out({ step: 'final', ok: false, msg: 'Nu am găsit nici pagină HTML, nici imagini în depozit (screenshots/, fastlane/…/phoneScreenshots). Pune acolo capturile făcute de tine și reia.' }); return res.end(); }
          const icon = ['icon.png', 'logo.png', 'assets/icon.png', 'fastlane/metadata/android/en-US/images/icon.png', 'fastlane/metadata/android/ro/images/icon.png'].map((x) => join(src, x)).find(existsSync);
          const ic = await makeIcons(icon || null, join(dest, 'pictograme'), stores.filter((s) => ['play', 'appstore', 'msstore'].includes(s)));
          c.journal('capturi', { repo: b.repo, fisiere: files.length + ic.made.length });
          out({ step: 'final', ok: true, dir: dest, count: files.length, icons: ic.made.length, genericIcon: ic.generic, files: files.map((f) => ({ store: f.store, preset: f.preset, w: f.w, h: f.h })) });
        } catch (e) { out({ step: 'final', ok: false, msg: e.message }); } finally { rmSync(d, { recursive: true, force: true }); }
      } else out({ step: 'final', ok: false, msg: c.badRepo(b.repo) ? 'Depozit invalid' : 'Nu am găsit Chrome, Chromium sau Edge pe acest calculator.' });
      return res.end();
    }

    /* ===== traduceri ===== */
    if (p === '/api/translate/config' && !post) { const t = rd('translate.json', {}); return json(200, { ...t, apiKey: t.apiKey ? '********' : '', langs: LANGS }); }
    if (p === '/api/translate/config' && post) {
      const b = await readBody(req), cur = rd('translate.json', {});
      const n = { backend: ['libretranslate', 'ollama', 'command'].includes(b.backend) ? b.backend : '', url: String(b.url || '').slice(0, 200), model: String(b.model || '').slice(0, 60), cmd: String(b.cmd || '').slice(0, 120), args: Array.isArray(b.args) ? b.args.map(String).slice(0, 12) : [], allowRemote: !!b.allowRemote, glossary: Array.isArray(b.glossary) ? b.glossary.map((x) => String(x).trim().slice(0, 40)).filter(Boolean).slice(0, 200) : cur.glossary || [], apiKey: b.apiKey && b.apiKey !== '********' ? String(b.apiKey).slice(0, 200) : cur.apiKey || '' };
      if (n.url && !/^https?:\/\//.test(n.url)) return json(400, { error: 'Adresa trebuie să înceapă cu http:// sau https://' });
      try { if (n.backend) makeEngine(n); } catch (e) { return json(400, { error: e.message }); }
      wr('translate.json', n); return json(200, { ok: true });
    }
    if (p === '/api/translate/test' && post) {
      try { const eng = makeEngine(rd('translate.json', {})); const t = await eng('Bună ziua', 'ro', 'en'); return json(200, { ok: true, sample: String(t).slice(0, 80) }); } catch (e) { return json(400, { error: e.message }); }
    }
    if (p === '/api/translate' && post) {
      const b = await readBody(req), out = stream();
      try {
        if (c.badRepo(b.repo)) throw new Error('Depozit invalid');
        const name = b.repo.split('/')[1], a = rd(`audits/${name}.json`, null); if (!a?.facts) throw new Error('Rulează mai întâi auditul (pasul 5) pentru această aplicație.');
        const cfg = rd('translate.json', {}); const eng = makeEngine(cfg); const langs = (Array.isArray(b.langs) ? b.langs : []).filter((l) => LANGS.some((x) => x.code === l)).slice(0, 30);
        if (!langs.length) throw new Error('Alege limbile.');
        const from = LANGS.some((x) => x.code === b.from) ? b.from : 'ro'; const listing = listingOf({ name, facts: a.facts });
        const mem = new Memory(join(H, 'tm.json')), id = cfg.backend + '|' + (cfg.model || cfg.cmd || cfg.url);
        const res2 = await translateListing(eng, listing, from, langs.filter((l) => l !== from), { limits: LIM.play, glossary: [name, ...(cfg.glossary || [])], memory: mem, engineId: id, onProgress: (l, o) => out({ step: 'limbă', ok: true, lang: l, flags: o.flags }) });
        const dir = join(H, 'translations', name); const w = writeListings(dir, res2, from);
        c.journal('traduceri', { repo: b.repo, limbi: w.count }); out({ step: 'final', ok: true, dir, count: w.count, skipped: w.skipped, warnTextless: !listing.hasText });
      } catch (e) { out({ step: 'final', ok: false, msg: e.message }); }
      return res.end();
    }

    /* ===== canale independente ===== */
    const releaseData = async (repo) => {
      const r = await c.gh(['release', 'view', '-R', repo, '--json', 'tagName,assets,publishedAt']); let rel = null; try { rel = JSON.parse(r.out); } catch {}
      const app = { repo, tag: rel?.tagName || '', date: (rel?.publishedAt || '').slice(0, 10), assets: (rel?.assets || []).map((x) => ({ name: x.name, url: x.url, size: x.size })), sums: {} };
      if (rel) { const s = await c.gh(['release', 'download', rel.tagName, '-R', repo, '-p', 'SHA256SUMS', '-O', '-']); if (s.code === 0) for (const l of s.out.split('\n')) { const m = /^([0-9a-f]{64})\s+\*?(.+)$/.exec(l.trim()); if (m) app.sums[m[2]] = m[1]; } }
      const meta = await c.gh(['repo', 'view', repo, '--json', 'description,licenseInfo,homepageUrl']); try { const j = JSON.parse(meta.out); app.desc = j.description || ''; app.license = j.licenseInfo?.spdxId || ''; app.homepage = j.homepageUrl || ''; } catch {}
      const reg = c.REG.get(repo); app.keyId = reg?.keyId; return app;
    };
    if (p === '/api/channels/list' && !post) return json(200, { channels: CH.CHANNELS, generated: rd('channels.json', {}) });
    if (p === '/api/channels/coverage' && post) {
      const b = await readBody(req), out = stream(), apps = [];
      for (const repo of repos(b, 120)) { apps.push(await releaseData(repo)); }
      const cfg = rd('channels.json', {}); const cv = CH.coverage(apps, Object.fromEntries(Object.entries(cfg).map(([k, v]) => [k, v.configured || {}])));
      out({ step: 'final', ok: true, coverage: cv }); return res.end();
    }
    if (p === '/api/channels/generate' && post) {
      const b = await readBody(req), out = stream(), apps = [], made = [];
      for (const repo of repos(b, 200)) { const a = await releaseData(repo); apps.push(a); out({ repo, step: 'versiune', ok: !!a.tag, msg: a.tag || 'fără versiune publicată' }); }
      const put = (dir, g) => { if (!g) return; const f = join(H, 'channels', dir, g.file); mkdirSync(dirname(f), { recursive: true }); writeFileSync(f, g.content); made.push({ channel: dir, file: g.file, warn: g.warn || (g.missingHash ? 'lipsește suma SHA256 (rulează semnarea)' : '') }); };
      for (const a of apps) { put('scoop', CH.scoop(a)); put('homebrew', CH.homebrew(a)); put('aur', CH.aur(a)); }
      put('obtainium', CH.obtainium(apps)); put('altstore', CH.altstore(apps, { name: String(b.sourceName || 'Aplicațiile mele').slice(0, 60), identifier: b.sourceId && /^[\w.-]{3,60}$/.test(b.sourceId) ? b.sourceId : undefined }));
      c.journal('canale generate', { fisiere: made.length }); out({ step: 'final', ok: true, dir: join(H, 'channels'), made }); return res.end();
    }
    if (p === '/api/channels/install' && post) {
      const b = await readBody(req), out = stream(), S = c.loadSettings(), which = (Array.isArray(b.which) ? b.which : []).filter((w) => ['mirror', 'fdroid-repo'].includes(w));
      for (const repo of repos(b)) for (const w of which) {
        try { const notes = []; const content = await c.workflowContent(join(c.here, '..', 'templates', 'channels', w + '.yml'), S, notes);
          await c.putFile(repo, `.github/workflows/pecete-${w}.yml`, content, `Adaugă canalul ${w} (PECETE)`, `Actualizează canalul ${w} (PECETE)`);
          const cfg = rd('channels.json', {}); (cfg[repo] ||= {}).configured = { ...(cfg[repo].configured || {}), [w === 'fdroid-repo' ? 'fdroid-repo' : 'mirror']: true }; wr('channels.json', cfg);
          out({ repo, step: w, ok: true, msg: w === 'mirror' ? 'Adaugă secretele MIRROR_URL, MIRROR_USER, MIRROR_TOKEN în depozit.' : 'Adaugă secretele FDROID_KEYSTORE_B64 și FDROID_KEYSTORE_PASS și activează GitHub Pages (sursa: GitHub Actions).' }); }
        catch (e) { out({ repo, step: w, ok: false, msg: e.message }); }
      }
      out({ step: 'final', ok: true }); return res.end();
    }
    if (p === '/api/channels/publish' && post) {
      const b = await readBody(req), out = stream(); const ch = String(b.channel || '');
      try {
        if (!['scoop', 'homebrew', 'aur', 'obtainium', 'altstore'].includes(ch)) throw new Error('Canal necunoscut');
        if (c.badRepo(b.target)) throw new Error('Depozit țintă invalid (format proprietar/nume)');
        const dir = join(H, 'channels', ch); if (!existsSync(dir)) throw new Error('Generează întâi fișierele.');
        const v = await c.gh(['repo', 'view', b.target, '--json', 'name']);
        if (v.code !== 0) { const mk = await c.gh(['repo', 'create', b.target, '--public', '--description', `Canal ${ch} generat de PECETE`]); if (mk.code !== 0) throw new Error('Nu pot crea depozitul: ' + String(mk.err || mk.out).split('\n')[0]); out({ step: 'depozit', ok: true, msg: 'Depozit creat: ' + b.target }); }
        const walk = (d, base = '') => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? walk(join(d, e.name), base + e.name + '/') : [base + e.name]);
        for (const f of walk(dir)) { await c.putFile(b.target, f, readFileSync(join(dir, f)), `Adaugă ${f}`, `Actualizează ${f}`); out({ step: 'fișier', ok: true, msg: f }); }
        const cfg = rd('channels.json', {}); cfg._published = { ...(cfg._published || {}), [ch]: b.target }; wr('channels.json', cfg);
        c.journal('canal publicat', { canal: ch, tinta: b.target }); out({ step: 'final', ok: true, target: b.target });
      } catch (e) { out({ step: 'final', ok: false, msg: e.message }); }
      return res.end();
    }
  } catch (e) { return json(e.status || (e.code === 'BAD' ? 400 : 500), { error: String(e.message || e) }); }
  return false;
}
