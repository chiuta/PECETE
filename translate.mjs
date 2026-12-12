// SPDX-License-Identifier: Apache-2.0
// Traduceri pentru listările din magazine, cu motoare LOCALE sau auto-găzduite (fără trimitere de text la terți):
// LibreTranslate (adresa ta), Ollama (model local) sau o comandă locală (ex. Argos Translate).
// Protejează adrese, cod și termeni din glosar, respectă limitele de caractere, ține o memorie de traducere.
// Traducerea automată trebuie citită de un om înainte de publicare: PECETE marchează tot ca „de revizuit".
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { join, dirname } from 'node:path';

/** play/apple = codul din magazin (null = magazinul nu acceptă limba). */
export const LANGS = [
  { code: 'ro', name: 'română', play: 'ro', apple: 'ro' },
  { code: 'en', name: 'engleză', play: 'en-US', apple: 'en-US' },
  { code: 'hu', name: 'maghiară', play: 'hu-HU', apple: 'hu', minorityRO: true },
  { code: 'de', name: 'germană', play: 'de-DE', apple: 'de-DE', minorityRO: true },
  { code: 'uk', name: 'ucraineană', play: 'uk', apple: 'uk', minorityRO: true },
  { code: 'sr', name: 'sârbă', play: 'sr', apple: null, minorityRO: true },
  { code: 'hr', name: 'croată', play: 'hr', apple: 'hr', minorityRO: true },
  { code: 'bg', name: 'bulgară', play: 'bg', apple: 'bg', minorityRO: true },
  { code: 'tr', name: 'turcă', play: 'tr-TR', apple: 'tr', minorityRO: true },
  { code: 'ru', name: 'rusă', play: 'ru-RU', apple: 'ru', minorityRO: true },
  { code: 'sk', name: 'slovacă', play: 'sk', apple: 'sk', minorityRO: true },
  { code: 'cs', name: 'cehă', play: 'cs-CZ', apple: 'cs', minorityRO: true },
  { code: 'pl', name: 'poloneză', play: 'pl-PL', apple: 'pl', minorityRO: true },
  { code: 'el', name: 'greacă', play: 'el-GR', apple: 'el', minorityRO: true },
  { code: 'it', name: 'italiană', play: 'it-IT', apple: 'it', minorityRO: true },
  { code: 'sq', name: 'albaneză', play: 'sq', apple: null, minorityRO: true },
  { code: 'mk', name: 'macedoneană', play: 'mk-MK', apple: null, minorityRO: true },
  { code: 'hy', name: 'armeană', play: 'hy-AM', apple: null, minorityRO: true },
  { code: 'fr', name: 'franceză', play: 'fr-FR', apple: 'fr-FR' },
  { code: 'es', name: 'spaniolă', play: 'es-ES', apple: 'es-ES' },
  { code: 'pt', name: 'portugheză', play: 'pt-PT', apple: 'pt-PT' },
  { code: 'nl', name: 'neerlandeză', play: 'nl-NL', apple: 'nl-NL' },
  { code: 'sv', name: 'suedeză', play: 'sv-SE', apple: 'sv' },
  // limbi minoritare din România pe care magazinele nu le oferă: traducerea ajunge doar în aplicații și pe site
  { code: 'rom', name: 'romani', play: null, apple: null, minorityRO: true },
  { code: 'yi', name: 'idiș', play: null, apple: null, minorityRO: true },
  { code: 'tt', name: 'tătară', play: null, apple: null, minorityRO: true },
];

const sha = (s) => createHash('sha1').update(s).digest('hex');

/* ---------- motoare ---------- */
const post = async (url, body, headers = {}, f = fetch) => {
  const r = await f(url, { method: 'POST', headers: { 'content-type': 'application/json', ...headers }, body: JSON.stringify(body) });
  const t = await r.text(); if (!r.ok) throw new Error(`motor de traducere: HTTP ${r.status} ${t.slice(0, 120)}`); return JSON.parse(t);
};
function cmd(bin, args, input, timeout = 60000) {
  return new Promise((resolve, reject) => {
    const p = spawn(bin, args, { stdio: ['pipe', 'pipe', 'pipe'] }); let o = '', e = '';
    const t = setTimeout(() => p.kill(), timeout);
    p.stdout.on('data', (d) => (o += d)); p.stderr.on('data', (d) => (e += d));
    p.on('error', (x) => { clearTimeout(t); reject(x); });
    p.on('close', (c) => { clearTimeout(t); c === 0 ? resolve(o.trim()) : reject(new Error(`${bin}: ${e.slice(0, 120)}`)); });
    p.stdin.end(input);
  });
}
const LOCAL = /^(127\.|localhost$|\[::1\]|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)/;
/** cfg: {backend:'libretranslate'|'ollama'|'command', url, apiKey, model, cmd, args}. Adresele publice cer allowRemote=true. */
export function makeEngine(cfg, { fetchFn = fetch } = {}) {
  if (!cfg || !cfg.backend) throw new Error('Alege un motor de traducere în Siguranță/Unelte.');
  if (cfg.url) { const u = new URL(cfg.url); if (!LOCAL.test(u.hostname) && !cfg.allowRemote) throw new Error('Motorul este pe un server public: textul tău ar pleca pe internet. Bifează „permit server extern” dacă accepți asta.'); }
  const base = (cfg.url || '').replace(/\/$/, '');
  if (cfg.backend === 'libretranslate') return async (text, from, to) => (await post(base + '/translate', { q: text, source: from, target: to, format: 'text', ...(cfg.apiKey ? { api_key: cfg.apiKey } : {}) }, {}, fetchFn)).translatedText;
  if (cfg.backend === 'ollama') return async (text, from, to, hint = '') => (await post(base + '/api/generate', { model: cfg.model || 'llama3', stream: false, prompt: `Translate the following text from ${from} to ${to}. Keep tokens like __P0__ unchanged. Output only the translation.${hint}\n\n${text}` }, {}, fetchFn)).response.trim();
  if (cfg.backend === 'command') {
    if (!cfg.cmd || /[;&|`$<>\n]/.test(cfg.cmd)) throw new Error('Comandă locală invalidă.');
    return (text, from, to) => cmd(cfg.cmd, (cfg.args || []).map((a) => String(a).replaceAll('{from}', from).replaceAll('{to}', to)), text);
  }
  throw new Error('Motor necunoscut: ' + cfg.backend);
}

/* ---------- protecția elementelor care nu se traduc ---------- */
export function protect(text, glossary = []) {
  const keep = []; const tok = (m) => { keep.push(m); return `__P${keep.length - 1}__`; };
  let t = text.replace(/`[^`\n]+`|https?:\/\/\S+|\{\{[^}]+\}\}|%[sd]|\{[0-9a-z_]+\}/gi, tok);
  for (const g of glossary) if (g) t = t.replace(new RegExp(`\\b${g.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\b`, 'g'), tok);
  return { t, keep };
}
export const restore = (t, keep) => ({ text: t.replace(/__P(\d+)__/g, (m, i) => keep[+i] ?? m), ok: keep.every((_, i) => t.includes(`__P${i}__`)) });
const cut = (s, max) => (s.length <= max ? s : s.slice(0, max - 1).replace(/\s+\S*$/, '') + '…');

export class Memory {
  constructor(path) { this.path = path; try { this.d = JSON.parse(readFileSync(path, 'utf8')); } catch { this.d = {}; } }
  get(k) { return this.d[k]; } set(k, v) { this.d[k] = v; }
  save() { mkdirSync(dirname(this.path), { recursive: true }); writeFileSync(this.path, JSON.stringify(this.d)); }
}

/** Traduce un text (în paragrafe). Returnează {text, flags[]}. */
export async function translateText(engine, text, from, to, { glossary = [], max = Infinity, memory, engineId = '' } = {}) {
  const flags = []; const out = [];
  for (const para of String(text).split(/\n{2,}/)) {
    if (!para.trim()) continue;
    const key = sha([engineId, from, to, para, glossary.join(',')].join('|'));
    if (memory?.get(key) != null) { out.push(memory.get(key)); continue; }
    const { t, keep } = protect(para, glossary);
    let tr; try { tr = await engine(t, from, to); } catch (e) { throw e; }
    const r = restore(String(tr || ''), keep);
    if (!r.ok || !r.text.trim()) { flags.push('element protejat pierdut: paragraf lăsat în limba sursă'); out.push(para); continue; }
    memory?.set(key, r.text); out.push(r.text);
  }
  let res = out.join('\n\n');
  if (res.length > max) { res = cut(res, max); flags.push(`tăiat la ${max} de caractere`); }
  return { text: res, flags };
}

/** listing: {title, short, full}; limits: {name, short, full}. Returnează {lang: {title, short, full, flags[]}}. */
export async function translateListing(engine, listing, from, langs, { limits = { name: 30, short: 80, full: 4000 }, glossary = [], memory, engineId, onProgress } = {}) {
  const res = {};
  for (const lang of langs) {
    const o = { flags: [] };
    for (const [k, src, max] of [['title', listing.title, limits.name], ['short', listing.short, limits.short], ['full', listing.full, limits.full]]) {
      const r = await translateText(engine, src, from, lang, { glossary: [listing.title, ...glossary], max, memory, engineId });
      o[k] = k === 'title' ? r.text.replace(/\n+/g, ' ') : r.text; o.flags.push(...r.flags.map((f) => `${k}: ${f}`));
    }
    res[lang] = o; onProgress?.(lang, o);
  }
  memory?.save(); return res;
}

/** Scrie rezultatul în structurile cerute de magazine și de fastlane/F-Droid. */
export function writeListings(dir, res, from = 'ro') {
  mkdirSync(dir, { recursive: true }); const byCode = Object.fromEntries(LANGS.map((l) => [l.code, l])); const review = [], skipped = [];
  for (const [code, o] of Object.entries(res)) {
    const L = byCode[code] || { code, play: code, apple: null };
    const w = (p, t) => { mkdirSync(dirname(p), { recursive: true }); writeFileSync(p, t.trim() + '\n'); };
    if (L.play) { const d = join(dir, 'fastlane/metadata/android', L.play); w(join(d, 'title.txt'), o.title); w(join(d, 'short_description.txt'), o.short); w(join(d, 'full_description.txt'), o.full); }
    if (L.apple) { const d = join(dir, 'fastlane/metadata', L.apple); w(join(d, 'name.txt'), o.title); w(join(d, 'subtitle.txt'), o.short.slice(0, 30)); w(join(d, 'promotional_text.txt'), o.short.slice(0, 170)); w(join(d, 'description.txt'), o.full); }
    w(join(dir, 'altele', `${code}.md`), `# ${o.title}\n\n${o.short}\n\n${o.full}`);
    if (!L.play && !L.apple) skipped.push(code);
    review.push(`- ${code}${o.flags.length ? ': ' + o.flags.join('; ') : ''}`);
  }
  writeFileSync(join(dir, 'REVIZUIRE.md'), `# De revizuit înainte de publicare\n\nToate textele sunt traduse automat din „${from}”. Citește-le sau pune pe cineva care vorbește limba să le citească: o traducere greșită într-o listare se vede public.\n\n${review.join('\n')}\n${skipped.length ? `\nLimbi pe care magazinele nu le oferă (rămân în folderul „altele”, pentru aplicație și site): ${skipped.join(', ')}\n` : ''}`);
  return { dir, count: Object.keys(res).length, skipped };
}
