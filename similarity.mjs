// SPDX-License-Identifier: Apache-2.0
// Detector de asemănare între aplicații (risc de respingere „spam / conținut similar") și semnale de funcții native.
// Amprentă = schițe bottom-k din liniile de cod, din textul README și din hash-urile fișierelor. Fără dependențe.
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, extname, relative } from 'node:path';
import { createHash } from 'node:crypto';

const SKIP = new Set(['.git', 'node_modules', 'target', 'build', 'dist', '.gradle', 'Pods', 'vendor', '.github']);
const CODE = new Set(['.html', '.htm', '.js', '.mjs', '.ts', '.css', '.rs', '.kt', '.java', '.swift', '.xml', '.json']);
const h32 = (s) => createHash('sha1').update(s).digest().readUInt32BE(0);
const K = 256;

function walk(d, out = [], depth = 0) {
  if (depth > 6 || out.length > 3000) return out;
  let es; try { es = readdirSync(d, { withFileTypes: true }); } catch { return out; }
  for (const e of es) { if (SKIP.has(e.name) || e.isSymbolicLink()) continue; const p = join(d, e.name); e.isDirectory() ? walk(p, out, depth + 1) : out.push(p); }
  return out;
}
const bottomK = (set, k) => [...set].sort((a, b) => a - b).slice(0, k);

/** Semnale că aplicația HTML face ceva ce un site simplu nu face. */
export function nativeSignals(html) {
  const T = String(html).slice(0, 2e6); const S = [];
  const t = (re, name) => { if (re.test(T)) S.push(name); };
  t(/serviceWorker\s*\.\s*register|navigator\.serviceWorker/, 'service worker (offline)');
  t(/rel=["']manifest["']|manifest\.webmanifest/, 'manifest web (instalabilă)');
  t(/showOpenFilePicker|showSaveFilePicker|showDirectoryPicker|<input[^>]{0,200}type=["']file["']/i, 'lucru cu fișiere locale');
  t(/indexedDB|localforage|openDatabase\s*\(/, 'date locale persistente (IndexedDB)');
  t(/Notification\.requestPermission|new Notification\s*\(/, 'notificări');
  t(/getUserMedia|MediaRecorder|SpeechRecognition|webkitSpeechRecognition/, 'microfon / cameră / voce');
  t(/navigator\.share\s*\(|navigator\.clipboard/, 'partajare / clipboard');
  t(/new\s+Worker\s*\(|WebAssembly\.|OffscreenCanvas/, 'calcul în fundal / WebAssembly');
  t(/getContext\(\s*["'](webgl2?|webgpu)["']|navigator\.gpu/, 'grafică 3D (WebGL/WebGPU)');
  t(/AudioContext|webkitAudioContext|speechSynthesis/, 'sunet / sinteză vocală');
  t(/navigator\.(geolocation|bluetooth|usb|serial)|DeviceOrientationEvent|DeviceMotionEvent/, 'senzori / dispozitive');
  t(/Blob\s*\([\s\S]{0,200}download=|URL\.createObjectURL/, 'export de fișiere');
  return S;
}

export function fingerprint(dir, readmeText) {
  const files = walk(dir); const lines = new Set(), fh = new Set(); let bytes = 0, nLines = 0; let nat = new Set();
  for (const f of files) {
    const ext = extname(f).toLowerCase(); if (!CODE.has(ext)) continue;
    let st; try { st = statSync(f); } catch { continue; } if (st.size > 3e6) continue;
    const txt = readFileSync(f, 'utf8'); bytes += txt.length;
    if (st.size >= 300 && ext !== '.json') fh.add(createHash('sha1').update(txt).digest('hex').slice(0, 12));
    for (const raw of txt.split('\n')) { const l = raw.trim().replace(/\s+/g, ' '); if (l.length >= 20) { lines.add(h32(l)); nLines++; } }
    if (ext === '.html' || ext === '.htm' || ext === '.js') for (const s of nativeSignals(txt)) nat.add(s);
  }
  let readme = readmeText;
  if (readme == null) { const r = files.find((p) => /(^|[\\/])README(\.\w+)?$/i.test(relative(dir, p))); readme = r ? readFileSync(r, 'utf8').slice(0, 20000) : ''; }
  const words = readme.toLowerCase().replace(/[^\p{L}\p{N}\s]/gu, ' ').split(/\s+/).filter(Boolean); const sh = new Set();
  for (let i = 0; i + 5 <= words.length; i++) sh.add(h32(words.slice(i, i + 5).join(' ')));
  return { v: 1, bytes, nLines, lines: bottomK(lines, K), readme: bottomK(sh, 128), files: [...fh].slice(0, 400), native: [...nat] };
}

/** Estimare Jaccard între două schițe bottom-k. */
export function jaccard(a, b, k = K) {
  if (!a.length || !b.length) return 0;
  const A = new Set(a), B = new Set(b); const u = bottomK(new Set([...a, ...b]), Math.min(k, a.length + b.length));
  let both = 0; for (const x of u) if (A.has(x) && B.has(x)) both++;
  return u.length ? both / u.length : 0;
}
const overlap = (a, b) => { if (!a.length || !b.length) return 0; const B = new Set(b); let n = 0; for (const x of a) if (B.has(x)) n++; return n / Math.min(a.length, b.length); };

/** fps: {nume: fingerprint}. Returnează perechi, scor pe aplicație și partea de „șablon comun". */
export function compare(fps) {
  const names = Object.keys(fps), pairs = [], per = {};
  for (const n of names) per[n] = { max: 0, with: null, common: 0 };
  const freq = new Map(); for (const n of names) for (const x of fps[n].lines) freq.set(x, (freq.get(x) || 0) + 1);
  for (const n of names) { const L = fps[n].lines; per[n].common = L.length ? L.filter((x) => (freq.get(x) || 0) >= 4).length / L.length : 0; }
  for (let i = 0; i < names.length; i++) for (let j = i + 1; j < names.length; j++) {
    const a = fps[names[i]], b = fps[names[j]];
    const code = jaccard(a.lines, b.lines), text = jaccard(a.readme, b.readme), files = overlap(a.files, b.files);
    const score = Math.max(code, text * 0.9, files);
    if (score >= 0.2) pairs.push({ a: names[i], b: names[j], score: +score.toFixed(2), code: +code.toFixed(2), text: +text.toFixed(2), files: +files.toFixed(2) });
    for (const [x, y] of [[names[i], names[j]], [names[j], names[i]]]) if (score > per[x].max) { per[x].max = +score.toFixed(2); per[x].with = y; }
  }
  pairs.sort((p, q) => q.score - p.score);
  return { pairs, per };
}
export const riskLevel = (s) => (s >= 0.8 ? 'foarte mare' : s >= 0.6 ? 'mare' : s >= 0.4 ? 'mediu' : s >= 0.2 ? 'mic' : 'neglijabil');
