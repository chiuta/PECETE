// SPDX-License-Identifier: Apache-2.0
// Capturi de ecran și pictograme la dimensiunile magazinelor, cu Chrome/Chromium/Edge instalat (mod headless).
// Aplicațiile HTML se fotografiază direct; pentru restul se compun imaginile pe care le ai (capturi făcute de tine).
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync, statSync, rmSync, mkdtempSync } from 'node:fs';
import { join, extname } from 'node:path';
import { tmpdir } from 'node:os';
import { pathToFileURL } from 'node:url';
import { iconPng } from './collection.mjs';

export const PRESETS = {
  play: [
    { id: 'telefon', w: 1080, h: 1920, note: 'Telefon: 2 până la 8 capturi, raport maxim 2:1' },
    { id: 'tableta-7', w: 1200, h: 1920, note: 'Tabletă 7 inch (opțional)' },
    { id: 'tableta-10', w: 1600, h: 2560, note: 'Tabletă 10 inch (opțional)' },
    { id: 'grafica-prezentare', w: 1024, h: 500, note: 'Grafică de prezentare (obligatorie)', banner: true },
  ],
  appstore: [
    { id: 'iphone-6.9', w: 1320, h: 2868, note: 'iPhone 6,9 inch' },
    { id: 'iphone-6.5', w: 1284, h: 2778, note: 'iPhone 6,5 inch' },
    { id: 'ipad-13', w: 2064, h: 2752, note: 'iPad 13 inch' },
    { id: 'ipad-12.9', w: 2048, h: 2732, note: 'iPad 12,9 inch' },
  ],
  msstore: [
    { id: 'desktop', w: 1920, h: 1080, note: 'Capturi desktop (cel puțin una)' },
    { id: 'caseta-1x1', w: 1080, h: 1080, note: 'Imagine pătrată pentru listare', banner: true },
  ],
  social: [{ id: 'previzualizare', w: 1200, h: 630, note: 'Previzualizare pentru site și rețele', banner: true }],
};
export const ICON_SIZES = { play: [512], appstore: [1024], msstore: [44, 50, 71, 150, 300, 310], extensions: [16, 32, 48, 128] };

export function findBrowser() {
  const env = process.env.PECETE_BROWSER; if (env && existsSync(env)) return env;
  const c = process.platform === 'win32'
    ? ['C:/Program Files/Google/Chrome/Application/chrome.exe', 'C:/Program Files (x86)/Google/Chrome/Application/chrome.exe', 'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', 'C:/Program Files/Microsoft/Edge/Application/msedge.exe']
    : process.platform === 'darwin'
      ? ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/Applications/Chromium.app/Contents/MacOS/Chromium', '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge']
      : ['/usr/bin/google-chrome', '/usr/bin/google-chrome-stable', '/usr/bin/chromium', '/usr/bin/chromium-browser', '/snap/bin/chromium', '/usr/bin/microsoft-edge'];
  return c.find((p) => existsSync(p)) || null;
}

function run(bin, args, timeout = 45000) {
  return new Promise((resolve) => {
    const p = spawn(bin, args, { stdio: ['ignore', 'ignore', 'pipe'] }); let err = '';
    p.stderr.on('data', (d) => { err += d; if (err.length > 4000) err = err.slice(-4000); });
    const t = setTimeout(() => p.kill('SIGKILL'), timeout);
    p.on('error', (e) => { clearTimeout(t); resolve({ ok: false, err: String(e) }); });
    p.on('close', (code) => { clearTimeout(t); resolve({ ok: code === 0, err }); });
  });
}
/** Fotografiază o adresă (file:// sau http://127.0.0.1) la dimensiunea cerută. */
export async function shoot(url, out, w, h, { wait = 1500 } = {}) {
  const bin = findBrowser(); if (!bin) throw new Error('Nu am găsit Chrome, Chromium sau Edge. Instalează unul sau setează PECETE_BROWSER.');
  const prof = mkdtempSync(join(tmpdir(), 'pecete-chrome-'));
  try {
    const r = await run(bin, ['--headless=new', '--no-sandbox', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1', `--user-data-dir=${prof}`, `--window-size=${w},${h}`, `--virtual-time-budget=${wait}`, `--screenshot=${out}`, url]);
    if (!existsSync(out) || statSync(out).size < 200) throw new Error('Captura nu s-a creat. ' + r.err.split('\n').slice(-2).join(' '));
    return out;
  } finally { try { rmSync(prof, { recursive: true, force: true }); } catch {} }
}
const MIME = { '.png': 'image/png', '.jpg': 'image/jpeg', '.jpeg': 'image/jpeg', '.webp': 'image/webp' };
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const dataUri = (p) => `data:${MIME[extname(p).toLowerCase()] || 'image/png'};base64,${readFileSync(p).toString('base64')}`;

/** Pagină de compoziție: imaginea ta într-un cadru, cu titlu opțional, pe fundal color. */
export function composeHtml({ w, h, image, caption = '', bg = ['#0f1b2e', '#2c4066'], banner = false }) {
  const cap = caption ? `<h1>${esc(caption)}</h1>` : '';
  const pad = Math.round(Math.min(w, h) * 0.06), fs = Math.round(Math.min(w, h) * (banner ? 0.07 : 0.055));
  return `<!doctype html><meta charset="utf-8"><style>
html,body{margin:0;width:${w}px;height:${h}px;overflow:hidden}
body{background:linear-gradient(160deg,${bg[0]},${bg[1]});display:flex;${banner ? 'flex-direction:row;align-items:center;justify-content:center;gap:' + pad + 'px' : 'flex-direction:column;align-items:center;justify-content:flex-start;gap:' + Math.round(pad * .6) + 'px'};padding:${pad}px;box-sizing:border-box;font-family:system-ui,Segoe UI,Roboto,sans-serif;color:#fff}
h1{margin:0;font-size:${fs}px;line-height:1.15;font-weight:700;text-align:${banner ? 'left' : 'center'};max-width:${banner ? Math.round(w * .42) : Math.round(w * .86)}px}
.f{flex:1;min-height:0;min-width:0;display:flex;align-items:${banner ? 'center' : 'flex-start'};justify-content:center}
img{max-width:100%;max-height:100%;border-radius:${Math.round(Math.min(w, h) * .03)}px;box-shadow:0 ${pad / 2}px ${pad * 1.4}px rgba(0,0,0,.45);object-fit:contain}
</style>${banner ? `${cap}<div class="f"><img src="${image}"></div>` : `${cap}<div class="f"><img src="${image}"></div>`}`;
}

/** App HTML -> capturi pentru fiecare presetare cerută. Returnează lista fișierelor create. */
export async function captureApp(htmlFile, outDir, stores = ['play', 'appstore', 'msstore'], { caption = '', wait = 1800 } = {}) {
  mkdirSync(outDir, { recursive: true }); const made = [];
  const tmp = mkdtempSync(join(tmpdir(), 'pecete-shot-'));
  try {
    const raw = join(tmp, 'raw.png');
    for (const st of stores) for (const pr of PRESETS[st] || []) {
      const dir = join(outDir, st); mkdirSync(dir, { recursive: true }); const out = join(dir, `${pr.id}-1.png`);
      if (pr.banner) { // grafica de prezentare: captură a aplicației într-un cadru, cu titlul
        await shoot(pathToFileURL(htmlFile).href, raw, 1280, 800, { wait });
        const page = join(tmp, 'c.html'); writeFileSync(page, composeHtml({ w: pr.w, h: pr.h, image: dataUri(raw), caption, banner: true }));
        await shoot(pathToFileURL(page).href, out, pr.w, pr.h, { wait: 500 });
      } else await shoot(pathToFileURL(htmlFile).href, out, pr.w, pr.h, { wait });
      made.push({ store: st, preset: pr.id, w: pr.w, h: pr.h, file: out });
    }
  } finally { try { rmSync(tmp, { recursive: true, force: true }); } catch {} }
  return made;
}
/** Imagini existente (capturi făcute de tine) -> presetări, cu titlu opțional. */
export async function composeImages(images, outDir, stores, { caption = '', bg } = {}) {
  mkdirSync(outDir, { recursive: true }); const made = [], tmp = mkdtempSync(join(tmpdir(), 'pecete-cmp-'));
  try {
    for (const st of stores) for (const pr of PRESETS[st] || []) {
      const dir = join(outDir, st); mkdirSync(dir, { recursive: true });
      for (let i = 0; i < Math.min(images.length, pr.banner ? 1 : 8); i++) {
        const page = join(tmp, `c${i}.html`), out = join(dir, `${pr.id}-${i + 1}.png`);
        writeFileSync(page, composeHtml({ w: pr.w, h: pr.h, image: dataUri(images[i]), caption: Array.isArray(caption) ? caption[i] || '' : caption, bg: bg || undefined, banner: !!pr.banner }));
        await shoot(pathToFileURL(page).href, out, pr.w, pr.h, { wait: 500 }); made.push({ store: st, preset: pr.id, w: pr.w, h: pr.h, file: out });
      }
    }
  } finally { try { rmSync(tmp, { recursive: true, force: true }); } catch {} }
  return made;
}
/** Pictograme la toate dimensiunile. Fără sursă: pictograma generică PECETE (de înlocuit!). Apple cere pictograma fără transparență. */
export async function makeIcons(src, outDir, stores = ['play', 'appstore', 'msstore']) {
  mkdirSync(outDir, { recursive: true }); const made = [], tmp = mkdtempSync(join(tmpdir(), 'pecete-ico-'));
  try {
    let img = src && existsSync(src) ? dataUri(src) : 'data:image/png;base64,' + iconPng(512).toString('base64');
    for (const st of stores) for (const n of ICON_SIZES[st] || []) {
      const page = join(tmp, `i${st}${n}.html`), out = join(outDir, `${st}-${n}.png`);
      writeFileSync(page, `<!doctype html><meta charset="utf-8"><style>html,body{margin:0;width:${n}px;height:${n}px;overflow:hidden;background:${st === 'appstore' ? '#ffffff' : 'transparent'}}img{width:${n}px;height:${n}px;display:block}</style><img src="${img}">`);
      await shoot(pathToFileURL(page).href, out, n, n, { wait: 300 }); made.push({ store: st, size: n, file: out });
    }
  } finally { try { rmSync(tmp, { recursive: true, force: true }); } catch {} }
  return { made, generic: !(src && existsSync(src)) };
}
