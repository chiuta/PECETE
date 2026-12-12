// SPDX-License-Identifier: Apache-2.0
// PECETE rollout: planificare în valuri, plafoane pe magazin, întrerupătoare și stare salvată.
// Nu are efecte secundare: serverul execută acțiunile returnate. Fără dependențe.
import { secure } from './secure.mjs';
import { readFileSync, writeFileSync, existsSync, mkdirSync, renameSync, chmodSync, unlinkSync } from 'node:fs';
import { dirname } from 'node:path';
import { rank } from './score.mjs';

/** Plafoane implicite, alese prudent de PECETE (NU sunt reguli oficiale ale magazinelor). Se pot modifica în setări. */
export const DEFAULT_LIMITS = {
  winget:     { perDay: 3,  perWeek: 10, maxInReview: 10, observeDays: 3 },
  msstore:    { perDay: 2,  perWeek: 8,  maxInReview: 8,  observeDays: 4 },
  play:       { perDay: 1,  perWeek: 4,  maxInReview: 4,  observeDays: 8 },
  appstore:   { perDay: 1,  perWeek: 2,  maxInReview: 2,  observeDays: 8 },
  altstore:   { perDay: 10, perWeek: 50, maxInReview: 99, observeDays: 1 },
  extensions: { perDay: 2,  perWeek: 6,  maxInReview: 6,  observeDays: 4 },
  snap:       { perDay: 3,  perWeek: 12, maxInReview: 12, observeDays: 2 },
  flathub:    { perDay: 1,  perWeek: 2,  maxInReview: 3,  observeDays: 7 },
  fdroid:     { perDay: 1,  perWeek: 2,  maxInReview: 4,  observeDays: 10 },
  izzy:       { perDay: 1,  perWeek: 3,  maxInReview: 5,  observeDays: 5 },
  galaxy:     { perDay: 1,  perWeek: 3,  maxInReview: 4,  observeDays: 14 },
  huawei:     { perDay: 1,  perWeek: 3,  maxInReview: 4,  observeDays: 7 },
  itch:       { perDay: 5,  perWeek: 25, maxInReview: 99, observeDays: 1 },
};
export const DEFAULT_TZ = (() => { try { return Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'; } catch { return 'UTC'; } })();
export const DEFAULT_SETTINGS = {
  globalPerDay: 6,        // total pe toate magazinele
  firstWave: 3,           // aplicații pe magazin în valul de probă
  growth: 2,              // fiecare val următor e de atâtea ori mai mare
  maxWave: 24,
  groupPerWeek: 3,        // câte aplicații similare (același grup) pe magazin pe săptămână
  workdays: [1, 2, 3, 4], // luni–joi; vinerea nu se trimite nimic, ca să nu rămână probleme în weekend
  rejectPauseDays: 7,
  maxRejectsGlobal30d: 6,
  limits: DEFAULT_LIMITS,
  tz: DEFAULT_TZ,
};

/** Ce magazine se potrivesc implicit fiecărui tip; Play și App Store pentru HTML cer confirmare (risc „site reambalat”). */
const BY_KIND = {
  html: ['itch'],
  rust: ['winget', 'msstore', 'snap', 'flathub', 'itch'],
  android: ['play', 'fdroid', 'izzy', 'galaxy', 'huawei'],
  ios: ['altstore', 'appstore'],
  extension: ['extensions'],
  node: ['snap', 'winget'],
  other: ['itch'],
};
export const OPT_IN = { html: ['msstore', 'play', 'appstore'] }; // doar dacă aplicația are valoare nativă confirmată (nu e site reambalat)
export function storesFor(kind, native = false) {
  const base = BY_KIND[kind] || BY_KIND.other;
  return native && OPT_IN[kind] ? [...base, ...OPT_IN[kind]] : base;
}

const DAY = 86400000;
/** Ziua calendaristică (AAAA-LL-ZZ) în fusul orar ales: „luni–joi" se socotește local, nu în UTC. */
export const localDay = (ms, tz = DEFAULT_TZ) => { try { return new Intl.DateTimeFormat('en-CA', { timeZone: tz, year: 'numeric', month: '2-digit', day: '2-digit' }).format(ms); } catch { return new Date(ms).toISOString().slice(0, 10); } };
const iso = (d) => new Date(d).toISOString().slice(0, 10);
const addDays = (s, n) => iso(new Date(s + 'T00:00:00Z').getTime() + n * DAY);
const dow = (s) => new Date(s + 'T00:00:00Z').getUTCDay();
const weekKey = (s) => { const d = new Date(s + 'T00:00:00Z'); const day = (d.getUTCDay() + 6) % 7; return iso(d.getTime() - day * DAY); };

/**
 * apps: [{repo, kind, group?, native?, priority?, ready?}] -> programul proiectat.
 * Programul este o estimare; tick() reevaluează la fiecare rulare cu plafoanele și întrerupătoarele reale.
 */
export function buildPlan(apps, startDay, settings = {}) {
  const S = { ...DEFAULT_SETTINGS, ...settings, limits: { ...DEFAULT_LIMITS, ...(settings.limits || {}) } };
  const queues = {};
  const ordered = [...apps].sort((a, b) => (b.ready ? 1 : 0) - (a.ready ? 1 : 0) || (b.priority || 0) - (a.priority || 0) || a.repo.localeCompare(b.repo));
  for (const a of ordered) for (const st of storesFor(a.kind, a.native)) (queues[st] ??= []).push({ repo: a.repo, group: a.group || a.kind });
  // în fiecare magazin intră primele aplicațiile cu cea mai mare șansă de acceptare
  const scores = {};
  for (const id of Object.keys(queues)) {
    const r = rank(apps.filter((a) => queues[id].some((x) => x.repo === a.repo)), id), pos = new Map(r.map((x, i) => [x.repo, i]));
    for (const x of r) (scores[x.repo] ??= {})[id] = x.score;
    queues[id].sort((a, b) => (pos.get(a.repo) ?? 1e9) - (pos.get(b.repo) ?? 1e9));
  }
  const st = {}; for (const id of Object.keys(queues)) st[id] = { next: startDay, waveLeft: S.firstWave, waveSize: S.firstWave, wave: 1, weekCount: {}, groupWeek: {} };
  const items = []; const globalDay = {};
  const total = Object.values(queues).reduce((n, q) => n + q.length, 0);
  let day = startDay, guard = 0;
  while (items.length < total && guard++ < 3000) {
    if (S.workdays.includes(dow(day))) {
      for (const id of Object.keys(queues)) {
        const q = queues[id], s = st[id], L = S.limits[id] || { perDay: 1, perWeek: 3, observeDays: 7 };
        if (!q.length || day < s.next) continue;
        const wk = weekKey(day); let today = 0;
        while (q.length && today < L.perDay && (s.weekCount[wk] || 0) < L.perWeek && (globalDay[day] || 0) < S.globalPerDay && s.waveLeft > 0) {
          const idx = q.findIndex((x) => (s.groupWeek[wk + '|' + x.group] || 0) < S.groupPerWeek);
          if (idx < 0) break;
          const [x] = q.splice(idx, 1);
          items.push({ date: day, store: id, repo: x.repo, wave: s.wave, score: scores[x.repo]?.[id] ?? null });
          today++; s.weekCount[wk] = (s.weekCount[wk] || 0) + 1; s.groupWeek[wk + '|' + x.group] = (s.groupWeek[wk + '|' + x.group] || 0) + 1;
          globalDay[day] = (globalDay[day] || 0) + 1; s.waveLeft--;
        }
        if (s.waveLeft === 0 && q.length) { s.wave++; s.waveSize = Math.min(S.maxWave, Math.ceil(s.waveSize * S.growth)); s.waveLeft = s.waveSize; s.next = addDays(day, L.observeDays + 1); }
      }
    }
    day = addDays(day, 1);
  }
  const summary = {};
  for (const it of items) { const m = (summary[it.store] ??= { count: 0, first: it.date, last: it.date, waves: 0 }); m.count++; m.last = it.date > m.last ? it.date : m.last; m.waves = Math.max(m.waves, it.wave); }
  return { settings: S, items, summary, endDay: items.length ? items[items.length - 1].date : startDay };
}

// ---------------- stare ----------------
export class Rollout {
  constructor(path, haltFile) { this.path = path; this.haltFile = haltFile; this.s = this._load(); }
  _load() { try { return JSON.parse(readFileSync(this.path, 'utf8')); } catch { return { plan: null, items: {}, events: [], halted: false, haltReason: '' }; } }
  save() { mkdirSync(dirname(this.path), { recursive: true }); const t = this.path + '.tmp'; writeFileSync(t, JSON.stringify(this.s, null, 1)); secure(t); renameSync(t, this.path); }
  key(repo, store) { return repo + '|' + store; }
  setPlan(plan) {
    this.s.plan = plan;
    const inPlan = new Set(plan.items.map((x) => this.key(x.repo, x.store)));
    for (const [k, it] of Object.entries(this.s.items)) if (it.status === 'queued' && !inPlan.has(k)) { it.status = 'skipped'; it.note = 'scos din plan'; }
    for (const it of plan.items) { const k = this.key(it.repo, it.store); if (!this.s.items[k]) this.s.items[k] = { repo: it.repo, store: it.store, status: 'queued', date: it.date, wave: it.wave, score: it.score }; else if (this.s.items[k].status === 'queued') { this.s.items[k].date = it.date; this.s.items[k].wave = it.wave; this.s.items[k].score = it.score; } }
    this.save();
  }
  event(type, data, now) { const ev = { t: new Date(now).toISOString(), type, ...data }; try { this.onEvent?.(ev); } catch {} this.s.events.push(ev); if (this.s.events.length > 2000) this.s.events.splice(0, 500); }
  killSwitch() { return (this.haltFile && existsSync(this.haltFile)) || this.s.halted; }
  halt(on, reason, now = Date.now()) {
    if (!on && this.haltFile) { try { unlinkSync(this.haltFile); } catch {} } this.s.halted = !!on; this.s.haltReason = on ? (reason || 'oprire manuală') : ''; this.event(on ? 'halt' : 'resume', { reason }, now); this.save(); }

  record(repo, store, outcome, note = '', now = Date.now()) {
    const it = this.s.items[this.key(repo, store)]; if (!it) throw new Error('Element necunoscut în plan.');
    const ok = ['submitted', 'in_review', 'live', 'rejected', 'warning', 'skipped', 'queued', 'failed'];
    if (!ok.includes(outcome)) throw new Error('Rezultat invalid.');
    if (outcome === 'warning') { this.s.halted = true; this.s.haltReason = `Avertisment de cont la ${store} (${repo}). Oprit până îl rezolvi.`; it.status = 'rejected'; }
    else it.status = outcome;
    it.note = String(note).slice(0, 300); it.decidedAt = ['live', 'rejected', 'warning'].includes(outcome) ? new Date(now).toISOString() : it.decidedAt;
    if (outcome === 'submitted') it.submittedAt = new Date(now).toISOString();
    this.event('record', { repo, store, outcome }, now); this.save();
  }

  /** Starea de sănătate: întrerupătoare globale și pe magazin. */
  health(now = Date.now()) {
    const S = this.s.plan?.settings || DEFAULT_SETTINGS;
    const items = Object.values(this.s.items);
    const since = (d) => now - d * DAY;
    const decidedAt = (i) => (i.decidedAt ? Date.parse(i.decidedAt) : 0);
    const global = { halted: false, reason: '' };
    if (this.killSwitch()) { global.halted = true; global.reason = this.s.haltReason || 'Întrerupătorul de urgență este activ.'; }
    const rej30 = items.filter((i) => i.status === 'rejected' && decidedAt(i) >= since(30)).length;
    if (!global.halted && rej30 >= S.maxRejectsGlobal30d) { global.halted = true; global.reason = `${rej30} respingeri în ultimele 30 de zile (limită ${S.maxRejectsGlobal30d}).`; }
    const stores = {};
    for (const id of new Set(items.map((i) => i.store))) {
      const mine = items.filter((i) => i.store === id);
      const rej14 = mine.filter((i) => i.status === 'rejected' && decidedAt(i) >= since(14));
      const decided30 = mine.filter((i) => ['live', 'rejected'].includes(i.status) && decidedAt(i) >= since(30));
      const rate = decided30.length ? mine.filter((i) => i.status === 'rejected' && decidedAt(i) >= since(30)).length / decided30.length : 0;
      const inReview = mine.filter((i) => ['submitted', 'in_review'].includes(i.status)).length;
      const L = (S.limits || DEFAULT_LIMITS)[id] || {};
      let paused = false, reason = '';
      if (rej14.length >= 2 && rate >= 0.25) {
        const last = Math.max(...rej14.map(decidedAt));
        if (now < last + S.rejectPauseDays * DAY) { paused = true; reason = `${rej14.length} respingeri recente (${Math.round(rate * 100)}% din deciziile din 30 de zile). Pauză până la ${iso(last + S.rejectPauseDays * DAY)}.`; }
      }
      const fails = this.s.events.filter((e) => e.type === 'dispatch_failed' && e.store === id).slice(-3);
      if (fails.length === 3 && fails.every((e) => Date.parse(e.t) >= since(3))) { paused = true; reason = '3 erori consecutive la pornirea workflow-ului.'; }
      stores[id] = { paused, reason, inReview, maxInReview: L.maxInReview ?? 99, rate };
    }
    return { global, stores };
  }

  /** Decide ce se poate trimite azi. Nu execută nimic. */
  tick(now = Date.now(), { onlyAuto = new Set() } = {}) {
    const S = this.s.plan?.settings || DEFAULT_SETTINGS; const tz = S.tz || DEFAULT_TZ; const day = localDay(now, tz);
    const H = this.health(now); const actions = [];
    if (!this.s.plan) return { day, actions, health: H, note: 'Nu există plan.' };
    if (H.global.halted) return { day, actions: [], health: H, note: 'OPRIT: ' + H.global.reason };
    const evDay = (e) => localDay(Date.parse(e.t), tz);
    const sentToday = (f) => this.s.events.filter((e) => e.type === 'submit' && evDay(e) === day && f(e)).length;
    const weekStart = weekKey(day);
    const sentWeek = (f) => this.s.events.filter((e) => e.type === 'submit' && evDay(e) >= weekStart && f(e)).length;
    let global = sentToday(() => true);
    const planned = [];
    const due = Object.values(this.s.items).filter((i) => i.status === 'queued' && i.date <= day).sort((a, b) => a.date.localeCompare(b.date) || a.wave - b.wave);
    const local = { store: {}, week: {}, inReview: {}, group: {} };
    for (const it of due) {
      const L = (S.limits || DEFAULT_LIMITS)[it.store] || { perDay: 1, perWeek: 3, maxInReview: 3 };
      const sh = H.stores[it.store];
      const why = (r) => planned.push({ repo: it.repo, store: it.store, action: 'wait', reason: r });
      if (!S.workdays.includes(dow(day))) { why('Azi nu e zi de trimitere (luni–joi).'); continue; }
      if (sh?.paused) { why('Magazin în pauză: ' + sh.reason); continue; }
      if (it.wave > 1) { // poarta de val: valul următor pornește doar după cel anterior
        const prev = Object.values(this.s.items).filter((x) => x.store === it.store && x.wave === it.wave - 1 && x.status !== 'skipped');
        const obs = (L.observeDays ?? 3) * DAY;
        if (prev.some((x) => x.status === 'queued')) { why('Valul anterior nu a plecat încă.'); continue; }
        if (prev.some((x) => x.status === 'in_review')) { why('Valul anterior e în review; marchează rezultatul când îl primești.'); continue; }
        if (prev.some((x) => x.status === 'submitted' && (!x.submittedAt || now < Date.parse(x.submittedAt) + obs))) { why('Perioadă de observare după valul anterior.'); continue; }
        if (prev.some((x) => x.status === 'rejected' && !x.ack)) { why('Valul anterior are respingeri. Rezolvă-le, apoi apasă „Continuă după respingeri”.'); continue; }
      }
      if (global + (local.global || 0) >= S.globalPerDay) { why('Plafonul zilnic global a fost atins.'); continue; }
      const nDay = sentToday((e) => e.store === it.store) + (local.store[it.store] || 0);
      if (nDay >= L.perDay) { why('Plafonul zilnic al magazinului a fost atins.'); continue; }
      const nWeek = sentWeek((e) => e.store === it.store) + (local.week[it.store] || 0);
      if (nWeek >= L.perWeek) { why('Plafonul săptămânal al magazinului a fost atins.'); continue; }
      const inRev = (sh?.inReview || 0) + (local.inReview[it.store] || 0);
      if (inRev >= (L.maxInReview ?? 99)) { why('Prea multe aplicații în review la acest magazin.'); continue; }
      const kind = this.s.kinds?.[it.repo] || 'other'; const gk = it.store + '|' + (this.s.groups?.[it.repo] || kind);
      const nGroup = sentWeek((e) => (e.store + '|' + (this.s.groups?.[e.repo] || this.s.kinds?.[e.repo] || 'other')) === gk) + (local.group[gk] || 0);
      if (nGroup >= S.groupPerWeek) { why('Prea multe aplicații asemănătoare săptămâna aceasta la acest magazin.'); continue; }
      const mode = onlyAuto.has(it.store) ? 'dispatch' : 'manual';
      planned.push({ repo: it.repo, store: it.store, action: mode, reason: mode === 'dispatch' ? 'Pornește publicarea automată.' : 'Trimite manual astăzi, apoi marchează „trimis”.' });
      local.store[it.store] = (local.store[it.store] || 0) + 1; local.week[it.store] = (local.week[it.store] || 0) + 1; local.inReview[it.store] = (local.inReview[it.store] || 0) + 1; local.group[gk] = (local.group[gk] || 0) + 1; local.global = (local.global || 0) + 1;
    }
    return { day, actions: planned, health: H, note: '' };
  }
  ack(store) { for (const i of Object.values(this.s.items)) if (i.store === store && i.status === 'rejected') i.ack = true; this.event('ack', { store }, Date.now()); this.save(); }
  markSubmitted(repo, store, now = Date.now()) {
    const it = this.s.items[this.key(repo, store)]; if (!it) throw new Error('Element necunoscut.');
    it.status = 'submitted'; it.submittedAt = new Date(now).toISOString(); this.event('submit', { repo, store }, now); this.save();
  }
  dispatchFailed(repo, store, msg, now = Date.now()) { this.event('dispatch_failed', { repo, store, msg: String(msg).slice(0, 200) }, now); this.save(); }
  progress() {
    const c = { queued: 0, submitted: 0, in_review: 0, live: 0, rejected: 0, skipped: 0, failed: 0 };
    for (const i of Object.values(this.s.items)) c[i.status] = (c[i.status] || 0) + 1; return c;
  }
}

/** Rulează decizia de azi. runWorkflow(repo, template) -> {ok,msg}. Doar magazinele din `auto` (au workflow) pornesc singure. */
let _chain = Promise.resolve();
/** Rulările sunt puse la coadă: două apăsări simultane nu pot depăși plafoanele. */
export function executeTick(R, o) { const r = _chain.then(() => _executeTick(R, o)); _chain = r.catch(() => {}); return r; }
async function _executeTick(R, { auto, runWorkflow, execute = false, now = Date.now() }) {
  R.s = R._load();
  const t = R.tick(now, { onlyAuto: new Set(Object.keys(auto)) });
  const out = [];
  for (const a of t.actions) {
    if (a.action !== 'dispatch' || !execute) { out.push(a); continue; }
    let okAll = true, msg = '';
    for (const tpl of auto[a.store]) { const r = await runWorkflow(a.repo, tpl); if (!r.ok) { okAll = false; msg = r.msg || 'eroare'; break; } }
    if (okAll) { R.markSubmitted(a.repo, a.store, now); out.push({ ...a, action: 'dispatched' }); }
    else { R.dispatchFailed(a.repo, a.store, msg, now); out.push({ ...a, action: 'failed', reason: msg }); }
  }
  return { ...t, actions: out };
}

/** Citește rezultatul real al workflow-urilor pornite: „trimis" nu mai înseamnă doar „pornit".
 *  getRuns(repo, workflowFile) -> [{status, conclusion, createdAt}] ; workflowsOf(storeId) -> [numele șabloanelor]. */
export function reconcile(R, { getRuns, workflowsOf, now = Date.now() }) {
  const job = async () => {
    R.s = R._load(); const out = { ok: 0, failed: 0, pending: 0 };
    for (const it of Object.values(R.s.items)) {
      if (it.status !== 'submitted' || it.workflowOk) continue;
      const tpls = workflowsOf(it.store) || []; if (!tpls.length) continue; // trimitere manuală: nu avem ce citi
      let pending = false, bad = null;
      for (const t of tpls) {
        const runs = (await getRuns(it.repo, t)) || [];
        const run = runs.filter((r) => Date.parse(r.createdAt) >= Date.parse(it.submittedAt || 0) - 120000).sort((a, b) => Date.parse(b.createdAt) - Date.parse(a.createdAt))[0];
        if (!run || run.status !== 'completed') { pending = true; continue; }
        if (run.conclusion !== 'success') bad = `${t}: ${run.conclusion}`;
      }
      if (bad) { it.status = 'failed'; it.note = 'workflow eșuat (' + bad + ')'; it.decidedAt = new Date(now).toISOString(); R.event('dispatch_failed', { repo: it.repo, store: it.store, msg: it.note }, now); out.failed++; }
      else if (pending) out.pending++;
      else { it.workflowOk = true; it.note = 'workflow reușit; așteaptă decizia magazinului'; out.ok++; }
    }
    R.save(); return out;
  };
  const r = _chain.then(job); _chain = r.catch(() => {}); return r;
}
