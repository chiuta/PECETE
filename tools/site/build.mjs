#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Construiește pagina de prezentare (docs/index.html) și README-urile în 27 de limbi din strings-a.mjs și strings-b.mjs.
// Folosire: node tools/site/build.mjs [--site https://exemplu.ro/pecete/]
import { writeFileSync, mkdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { A } from './strings-a.mjs';
import { B } from './strings-b.mjs';
import { SA } from './steps-a.mjs';
import { SB } from './steps-b.mjs';
import { DL } from './strings-dl.mjs';
import { readFileSync } from 'node:fs';
import { readdirSync } from 'node:fs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
export const SHOTS = readdirSync(join(root, 'docs', 'shots')).filter((f) => /^gui-\d+[a-z]?\.png$/.test(f)).sort();
const argv = process.argv.slice(2), opt = (n, d) => (argv.includes(n) ? argv[argv.indexOf(n) + 1] : d);
const SITE = opt('--site', 'https://pecete.chiuta.ro/').replace(/\/?$/, '/');
const REPO = 'https://github.com/chiuta/pecete';
const S0 = { ...A, ...B }, ST = { ...SA, ...SB };
// Varianta Rust: text doar în engleză și română (celelalte limbi afișează engleza până la traducere de către vorbitori nativi).
const RUSTT = {
  en: { dru: 'New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.', drl: 'Rust edition' },
  ro: { dru: 'Nou: varianta Rust, un singur executabil, fără Node.js. Pornești interfața cu „pecete gui”. Aceleași formate de fișiere ca varianta Node.', drl: 'Varianta Rust' },
};
const S = Object.fromEntries(Object.keys(S0).map((c) => [c, { ...S0[c], ...ST[c], ...DL[c], ...RUSTT.en, ...(RUSTT[c] || {}) }]));
const V = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8')).version;
const RUST = [['Windows x64', 'windows-x64.zip'], ['macOS Apple Silicon', 'macos-arm64.tar.gz'], ['macOS Intel', 'macos-x64.tar.gz'], ['Linux x64', 'linux-x64.tar.gz']].map(([a, f]) => [a, `pecete-rust-${V}-${f}`]);
const BASE = `${REPO}/releases/download/v${V}/`;
const PLAT = [
  ['win', 'Windows', [['x64', `PECETE-${V}-windows-x64.zip`], ['ARM64', `PECETE-${V}-windows-arm64.zip`]]],
  ['mac', 'macOS', [['Apple Silicon', `PECETE-${V}-macos-arm64.tar.gz`], ['Intel', `PECETE-${V}-macos-x64.tar.gz`]]],
  ['lin', 'Linux', [['x64', `PECETE-${V}-linux-x64.tar.gz`], ['ARM64', `PECETE-${V}-linux-arm64.tar.gz`]]],
];
const CODESPACES = 'https://codespaces.new/chiuta/PECETE';
const INSTALL = `${REPO}/blob/main/INSTALL.md`;
export const LANGS = [
  ['ro', 'Română'], ['en', 'English'], ['fr', 'Français'], ['it', 'Italiano'], ['es', 'Español'], ['pt', 'Português'], ['de', 'Deutsch'], ['hu', 'Magyar'],
  ['uk', 'Українська'], ['ru', 'Русский'], ['bg', 'Български'], ['sr', 'Српски'], ['mk', 'Македонски'], ['pl', 'Polski'], ['cs', 'Čeština'], ['sk', 'Slovenčina'],
  ['hr', 'Hrvatski'], ['sq', 'Shqip'], ['el', 'Ελληνικά'], ['hy', 'Հայերեն'], ['tr', 'Türkçe'], ['crh', 'Qırımtatarca'], ['rmy', 'Romani čhib'], ['rue', 'Русиньскый язык'],
  ['yi', 'ייִדיש'], ['eo', 'Esperanto'], ['la', 'Latina'],
];
export const STRINGS = S;
const RTL = new Set(['yi']);
if (LANGS.length !== 27 || LANGS.some(([c]) => !S[c])) throw new Error('Lipsesc limbi');
const KEYS = Object.keys(S.en);
for (const [c] of LANGS) for (const k of KEYS) if (!S[c][k]) throw new Error(`Lipsește ${c}.${k}`);
const esc = (s) => String(s).replace(/[&<>"]/g, (m) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[m]));
const CMD = 'node pecete.mjs gui';
const CLONE = `git clone ${REPO}.git && cd pecete && ${CMD}`;
const CARDS = [1, 2, 3, 4, 5, 6, 7, 8];

/* ---------- pecetea (SVG), folosită în site, în README și în imaginea de partajare ---------- */
export function sealSvg({ size = 360, id = 's', ring = 'PECETE ✦ ED25519 ✦ PECETE ✦ ED25519 ✦ ' } = {}) {
  const cx = 200, cy = 200, pts = [], N = 96;
  for (let i = 0; i < N; i++) { const a = (i / N) * Math.PI * 2, r = 168 + 5.5 * Math.sin(a * 9 + 0.6) + 3 * Math.sin(a * 5 + 2) + 2 * Math.sin(a * 17); pts.push([cx + r * Math.cos(a), cy + r * Math.sin(a)]); }
  let d = `M${pts[0].map((v) => v.toFixed(1)).join(' ')}`;
  for (let i = 0; i < N; i++) { const p0 = pts[(i - 1 + N) % N], p1 = pts[i], p2 = pts[(i + 1) % N], p3 = pts[(i + 2) % N]; const c1 = [p1[0] + (p2[0] - p0[0]) / 6, p1[1] + (p2[1] - p0[1]) / 6], c2 = [p2[0] - (p3[0] - p1[0]) / 6, p2[1] - (p3[1] - p1[1]) / 6]; d += `C${c1.map((v) => v.toFixed(1)).join(' ')} ${c2.map((v) => v.toFixed(1)).join(' ')} ${p2.map((v) => v.toFixed(1)).join(' ')}`; }
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 400" width="${size}" height="${size}" role="img" aria-label="PECETE"><defs>
<radialGradient id="${id}w" cx="38%" cy="32%" r="80%"><stop offset="0" stop-color="#d4404f"/><stop offset=".55" stop-color="#a81d2d"/><stop offset="1" stop-color="#6e0f1b"/></radialGradient>
<radialGradient id="${id}h" cx="30%" cy="25%" r="50%"><stop offset="0" stop-color="#fff" stop-opacity=".35"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
<path id="${id}r" d="M200 200m-122 0a122 122 0 1 1 244 0a122 122 0 1 1-244 0"/></defs>
<path d="${d}Z" fill="url(#${id}w)"/><path d="${d}Z" fill="url(#${id}h)"/>
<circle cx="200" cy="200" r="141" fill="none" stroke="#5a0b16" stroke-opacity=".55" stroke-width="3"/><circle cx="200" cy="200" r="144" fill="none" stroke="#f0a0a8" stroke-opacity=".35" stroke-width="2"/>
<text font-family="Georgia,'Palatino Linotype',serif" font-size="27" font-weight="700" letter-spacing="3" fill="#5a0b16" fill-opacity=".7" transform="translate(1.2 1.6)"><textPath href="#${id}r" startOffset="0">${ring}</textPath></text>
<text font-family="Georgia,'Palatino Linotype',serif" font-size="27" font-weight="700" letter-spacing="3" fill="#f6b8bf" fill-opacity=".85"><textPath href="#${id}r" startOffset="0">${ring}</textPath></text>
<circle cx="200" cy="200" r="88" fill="none" stroke="#5a0b16" stroke-opacity=".5" stroke-width="3"/><circle cx="200" cy="200" r="91" fill="none" stroke="#f0a0a8" stroke-opacity=".3" stroke-width="2"/>
<path d="M150 204l36 36 66-84" fill="none" stroke="#5a0b16" stroke-opacity=".7" stroke-width="22" stroke-linecap="round" stroke-linejoin="round" transform="translate(2 3)"/>
<path d="M150 204l36 36 66-84" fill="none" stroke="#f9c9ce" stroke-width="20" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
}

/* ---------- README ---------- */
const switcher = (cur) => LANGS.map(([c, n]) => (c === cur ? `**${n}**` : `[${n}](${c === 'en' ? 'README.md' : `README.${c}.md`})`)).join(' · ');
function readme(code) {
  const t = S[code];
  return `<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**${t.tg}**

${switcher(code)}

${t.le}

**[${t.c1}](${REPO}/releases/latest)** · [${t.c2}](MANUAL.md) · [${new URL(SITE).host}${new URL(SITE).pathname.replace(/\/$/, '')}](${SITE}${code}/)

## ${t.sd}

${CARDS.map((i) => `- **${t[`k${i}t`]}**. ${t[`k${i}d`]}`).join('\n')}

## ${t.k6t}

[![PECETE](docs/film/pecete-${code}.jpg)](docs/film/pecete-${code}.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## ${t.dl}

${t.dn}

| | |
|---|---|
${PLAT.map(([, n, fs]) => `| **${n}** | ${fs.map(([a, f]) => `[${a}](${BASE}${f})`).join(' · ')} |`).join('\n')}
| **${t.dm}** | [Android · Termux](${INSTALL}) · [iPhone · iPad · Codespaces](${CODESPACES}) |
| | [${t.dsrc}](${BASE}PECETE-${V}-source.zip) · [${t.dsum}](${BASE}SHA256SUMS) · [${t.dall}](${REPO}/releases) · [${t.di}](INSTALL.md) |

${t.dmn}

**${t.drl}:** ${t.dru}

${RUST.map(([a, f]) => `[${a}](${BASE}${f})`).join(' · ')}

> ${t.dw}

## ${t.ss}

1. ${t.p1}
2. ${t.p2}
   \`\`\`
   ${CLONE}
   \`\`\`
3. ${t.p3}

## ${t.sh}

- ${t.h1}
- ${t.h2}
- ${t.h3}

---

${t.ft} [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
`;
}

/* ---------- pagina de prezentare ---------- */
const ICON = {
  1: '<path d="M3 16c3-7 5-10 7-10s1 9 4 9 3-4 7-4"/><path d="M3 21h18"/>',
  2: '<circle cx="8" cy="15" r="4"/><path d="M11 12l9-9M16 7l3 3M14 9l2 2"/>',
  3: '<path d="M2 7c3-3 5 3 8 0s5 3 8 0 3 0 4-1M2 13c3-3 5 3 8 0s5 3 8 0 3 0 4-1M2 19c3-3 5 3 8 0s5 3 8 0 3 0 4-1"/>',
  4: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
  5: '<path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z"/><circle cx="12" cy="12" r="3"/>',
  6: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18M7 17l3-4 3 3 2-2 3 3"/>',
  7: '<circle cx="5" cy="6" r="2.2"/><circle cx="19" cy="6" r="2.2"/><circle cx="12" cy="18" r="2.2"/><path d="M7 7l4 9M17 7l-4 9M7.2 6h9.6"/>',
  8: '<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M8.5 12l2.5 2.5 5-5"/>',
};
const entry = (i) => `<li class="entry"><svg class="ic" viewBox="0 0 24 24" aria-hidden="true">${ICON[i]}</svg><div><h3 data-i="k${i}t">${esc(T[`k${i}t`])}</h3><p data-i="k${i}d">${esc(T[`k${i}d`])}</p></div></li>`;
let T = S.en;
const JSBTN = `var tr=document.getElementById('track');function go(d){var w=tr.clientWidth+16;tr.scrollBy({left:d*w,behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth'})}document.getElementById('pv').onclick=function(){go(RTLD?1:-1)};document.getElementById('nx').onclick=function(){go(RTLD?-1:1)};tr.addEventListener('keydown',function(e){if(e.key==='ArrowRight'){go(RTLD?-1:1);e.preventDefault()}if(e.key==='ArrowLeft'){go(RTLD?1:-1);e.preventDefault()}});`;
export function pageHtml(lang = 'en', sub = false) {
  T = S[lang];
  const data = JSON.stringify(Object.fromEntries(LANGS.map(([c]) => [c, S[c]]))).replace(/</g, '\\u003c');
  const names = JSON.stringify(Object.fromEntries(LANGS));
  const html = `<!doctype html>
<html lang="${lang}"${RTL.has(lang) ? ' dir="rtl"' : ''}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${esc(T.ti)}</title>
<meta name="description" content="${esc(T.de)}">
<meta property="og:type" content="website"><meta property="og:title" content="${esc(T.ti)}"><meta property="og:description" content="${esc(T.de)}">
<meta property="og:image" content="${SITE}og.png"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630">
<meta name="twitter:card" content="summary_large_image"><meta name="twitter:image" content="${SITE}og.png">
<meta name="color-scheme" content="light dark"><meta name="theme-color" content="#a81d2d"><meta name="referrer" content="no-referrer">
<link rel="icon" href="seal.svg" type="image/svg+xml">
<style>
:root{--bg:#e9eef0;--sheet:#f7f9f9;--ink:#17232b;--mute:#4a5a64;--wax:#a81d2d;--wax2:#8a1523;--ok:#1b6f63;--rule:#c3cfd4;--code:#dde6e9;
--serif:"Iowan Old Style","Palatino Linotype",Palatino,"Book Antiqua","Noto Serif",Georgia,serif;--sans:system-ui,-apple-system,"Segoe UI",Roboto,"Noto Sans","Helvetica Neue",Arial,sans-serif;--mono:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace}
@media (prefers-color-scheme:dark){:root{--bg:#10171b;--sheet:#172025;--ink:#e6edf0;--mute:#9fb0b8;--wax:#e0505f;--wax2:#ee6c79;--ok:#55bba9;--rule:#2b3a42;--code:#0c1215}}
*{box-sizing:border-box}html{-webkit-text-size-adjust:100%}
body{margin:0;background:var(--bg);color:var(--ink);font:17px/1.6 var(--sans);-webkit-font-smoothing:antialiased}
a{color:var(--wax)}a:hover{color:var(--wax2)}
:focus-visible{outline:3px solid var(--wax);outline-offset:3px;border-radius:4px}
.wrap{max-width:1120px;margin:0 auto;padding:0 clamp(18px,4vw,40px)}
header.top{display:flex;align-items:center;justify-content:space-between;gap:16px;padding:20px 0}
.word{font:700 1.35rem/1 var(--serif);letter-spacing:.04em;color:var(--ink);text-decoration:none}
.lang{display:flex;align-items:center;gap:8px;color:var(--mute)}
.lang svg{width:20px;height:20px;fill:none;stroke:currentColor;stroke-width:1.6}
select{font:inherit;font-size:.95rem;color:var(--ink);background:var(--sheet);border:1px solid var(--rule);border-radius:8px;padding:8px 10px;max-width:46vw}
.hero{display:grid;grid-template-columns:minmax(0,1.15fr) minmax(0,.85fr);gap:clamp(24px,5vw,72px);align-items:center;padding:clamp(24px,6vw,72px) 0 clamp(32px,6vw,80px)}
h1{font:600 clamp(2.1rem,5.2vw,3.9rem)/1.06 var(--serif);letter-spacing:-.015em;margin:0 0 20px;text-wrap:balance}
.lead{font-size:clamp(1.05rem,1.8vw,1.25rem);color:var(--mute);margin:0 0 28px;max-width:34em}
.cta{display:flex;flex-wrap:wrap;gap:12px;margin-bottom:26px}
.btn{display:inline-block;font:600 1rem/1 var(--sans);padding:15px 22px;border-radius:10px;text-decoration:none;border:2px solid var(--wax)}
.btn.p{background:var(--wax);color:#fff}.btn.p:hover{background:var(--wax2);border-color:var(--wax2);color:#fff}
.btn.s{color:var(--wax);background:transparent}.btn.s:hover{background:color-mix(in srgb,var(--wax) 10%,transparent)}
pre.cmd{margin:0;background:var(--code);border:1px solid var(--rule);border-radius:10px;padding:14px 16px;font:.92rem/1.5 var(--mono);overflow-x:auto;user-select:all;white-space:pre-wrap;overflow-wrap:anywhere;max-width:100%}.hero>*{min-width:0}
.stage{position:relative;justify-self:center;width:min(100%,420px);aspect-ratio:1/1.04}
.doc{position:absolute;inset:12% 2% 0 2%;background:var(--sheet);border:1px solid var(--rule);border-radius:6px;box-shadow:0 18px 40px -22px rgba(0,0,0,.45);padding:9% 9% 0}
.doc i{display:block;height:7px;border-radius:4px;background:var(--rule);margin:0 0 15px}.doc i:nth-child(2){width:86%}.doc i:nth-child(3){width:94%}.doc i:nth-child(4){width:62%}
.sig{position:absolute;left:9%;right:36%;bottom:13%;border-top:1.5px solid var(--mute)}
.sig svg{position:absolute;left:4%;bottom:2px;width:78%;height:56px;fill:none;stroke:var(--ink);stroke-width:2.4;stroke-linecap:round;stroke-linejoin:round}
.sig path{stroke-dasharray:420;stroke-dashoffset:420}
.seal{position:absolute;right:-2%;top:0;width:62%;aspect-ratio:1;border:0;background:none;padding:0;cursor:pointer;filter:drop-shadow(0 14px 18px rgba(80,0,10,.35));transform:translateY(-34px) scale(1.12) rotate(-8deg);opacity:0;transition:transform .5s cubic-bezier(.2,.9,.2,1.2),filter .5s}
.seal svg{width:100%;height:100%;display:block}
.stage.on .seal,.stage.rest .seal{opacity:1}
.stage.on .seal{transform:translateY(0) scale(1) rotate(-8deg);filter:drop-shadow(0 5px 6px rgba(80,0,10,.4))}
.stage.rest .seal{transform:translateY(0) scale(1) rotate(-8deg);filter:drop-shadow(0 5px 6px rgba(80,0,10,.4))}
.stage.on .sig path,.stage.rest .sig path{stroke-dashoffset:0;transition:stroke-dashoffset 1s ease .35s}
.stage.rest .sig path{transition:none}
.ok{position:absolute;left:3%;bottom:-2%;display:flex;align-items:center;gap:8px;color:var(--ok);font-weight:600;font-size:.98rem;opacity:0;transform:translateY(6px);transition:opacity .4s .9s,transform .4s .9s}
.ok svg{width:22px;height:22px;fill:none;stroke:currentColor;stroke-width:2.6;stroke-linecap:round;stroke-linejoin:round}
.stage.on .ok,.stage.rest .ok{opacity:1;transform:none}.stage.rest .ok{transition:none}
.hint{position:absolute;right:2%;top:64%;font-size:.88rem;color:var(--mute);max-width:11em;text-align:right}
section{padding:clamp(32px,5vw,64px) 0;border-top:1px solid var(--rule)}
h2{font:600 clamp(1.5rem,3vw,2.1rem)/1.15 var(--serif);margin:0 0 28px;letter-spacing:-.01em}
.ledger{list-style:none;margin:0;padding:0;display:grid;grid-template-columns:1fr 1fr;column-gap:clamp(24px,5vw,72px)}
.entry{display:flex;gap:16px;padding:20px 0;border-bottom:1px solid var(--rule)}
.entry .ic{flex:none;width:32px;height:32px;margin-top:3px;fill:none;stroke:var(--wax);stroke-width:1.7;stroke-linecap:round;stroke-linejoin:round}
.entry h3{font:600 1.18rem/1.25 var(--serif);margin:0 0 4px}.entry p{margin:0;color:var(--mute)}
ol.steps{list-style:none;margin:0;padding:0;max-width:46rem}
ol.steps>li{display:grid;grid-template-columns:3.2rem 1fr;gap:6px 14px;padding:0 0 22px;position:relative}
ol.steps>li::before{content:counter(s);counter-increment:s;font:600 2.4rem/1 var(--serif);color:var(--wax)}
ol.steps{counter-reset:s}ol.steps p{margin:6px 0 8px}ol.steps pre{grid-column:2}
.honest{max-width:46rem;background:var(--sheet);border:1px solid var(--rule);border-inline-start:5px solid var(--ok);border-radius:8px;padding:6px clamp(18px,3vw,30px)}
.honest ul{margin:0;padding:0;list-style:none}.honest li{padding:14px 0;border-bottom:1px solid var(--rule)}.honest li:last-child{border:0}
video.film{display:block;width:100%;max-width:960px;aspect-ratio:16/9;background:#000;border-radius:12px;border:1px solid var(--rule);margin:0 0 20px}.show{position:relative;max-width:960px}.track{display:flex;overflow-x:auto;scroll-snap-type:x mandatory;gap:16px;scrollbar-width:thin;border-radius:12px}.slide{flex:0 0 100%;min-width:0;margin:0;scroll-snap-align:start;background:var(--sheet);border:1px solid var(--rule);border-radius:12px;overflow:hidden}.slide img{display:block;width:100%;height:auto;aspect-ratio:8/5;object-fit:cover;object-position:top}.slide figcaption{padding:14px 18px 16px;font-size:1.02rem;line-height:1.5;color:var(--mute)}.slide figcaption b{color:var(--ink);font:600 1.15rem var(--serif);display:block;margin-bottom:2px}.slide figcaption i{display:block;margin-top:6px;font-size:.85rem;font-style:normal}.nav{display:flex;gap:10px;margin-top:12px}.nav button{font:600 1.4rem/1 var(--sans);width:48px;height:44px;border-radius:10px;border:1px solid var(--rule);background:var(--sheet);color:var(--ink);cursor:pointer}.nav button:hover{border-color:var(--wax);color:var(--wax)}
.dn{max-width:46rem;color:var(--mute);margin:-10px 0 24px}
.dl{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:16px;margin-bottom:20px}
.pk{background:var(--sheet);border:1px solid var(--rule);border-radius:10px;padding:18px;display:flex;flex-direction:column;gap:10px;min-width:0}
.pk.sug{border:2px solid var(--wax);padding:17px}
.pk h3{font:600 1.3rem/1.2 var(--serif);margin:0;display:flex;flex-wrap:wrap;align-items:baseline;gap:4px 10px}
.rec{font:600 .78rem/1.2 var(--sans);color:var(--wax)}
.get{display:flex;flex-direction:column;gap:2px;padding:11px 14px;border-radius:8px;border:1.5px solid var(--wax);text-decoration:none;color:var(--wax)}
.get:hover{background:var(--wax);color:#fff}.get:hover code{color:#fff}
.get b{font-weight:600}.get code{font:.78rem/1.3 var(--mono);color:var(--mute);overflow-wrap:anywhere}
.mn{margin:2px 0 0;font-size:.88rem;color:var(--mute)}
.more{display:flex;flex-wrap:wrap;gap:6px 24px;margin:0 0 22px}
footer{padding:36px 0 56px;border-top:1px solid var(--rule);color:var(--mute);font-size:.95rem}
footer .links{display:flex;flex-wrap:wrap;gap:6px 22px;margin-top:10px}
[dir=rtl] .seal{right:auto;left:-2%}[dir=rtl] .hint{right:auto;left:2%;text-align:left}
@media (max-width:1000px){.dl{grid-template-columns:1fr 1fr}}
@media (max-width:820px){.dl{grid-template-columns:1fr}.hero{grid-template-columns:1fr}.stage{order:-1;width:min(86%,340px)}.ledger{grid-template-columns:1fr}.stage{margin-bottom:34px}.hint{top:auto;bottom:-34px;right:4%;left:4%;text-align:center;max-width:none}.ok{bottom:-8px}[dir=rtl] .hint{left:4%;text-align:center}}
@media (prefers-reduced-motion:reduce){*{transition:none!important;animation:none!important}}
</style>
</head>
<body>
<div class="wrap">
<header class="top"><a class="word" href="#top">PECETE</a><label class="lang"><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3.2 3 14.8 0 18M12 3c-3 3.2-3 14.8 0 18"/></svg><select id="lang" aria-label="${esc(T.lg)}"></select></label></header>
<main id="top">
<div class="hero">
<div>
<h1 data-i="tg">${esc(T.tg)}</h1>
<p class="lead" data-i="le">${esc(T.le)}</p>
<div class="cta"><a class="btn p" href="#download" data-i="c1">${esc(T.c1)}</a><a class="btn s" href="${REPO}/blob/main/MANUAL.md" data-i="c2">${esc(T.c2)}</a></div>
<pre class="cmd" dir="ltr">${esc(CLONE)}</pre>
</div>
<div class="stage" id="stage"><div class="doc" aria-hidden="true"><i></i><i></i><i></i><i></i><i></i></div>
<div class="sig" aria-hidden="true"><svg viewBox="0 0 160 56"><path d="M4 40c10-26 22-34 28-26 6 8-14 30-4 30 12 0 22-26 34-24 10 2-2 20 8 20 12 0 18-14 30-14 6 0 8 4 14 4"/></svg></div>
<button class="seal" id="seal" type="button" aria-describedby="hint">${sealSvg({ size: 400, id: 'a' })}</button>
<div class="ok" id="ok" role="status"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12.5l5 5L20 6.5"/></svg><span id="oktxt" data-i="so">${esc(T.so)}</span></div>
<div class="hint" id="hint" data-i="sh1">${esc(T.sh1)}</div></div>
</div>
<section id="download" aria-labelledby="h-dl"><h2 id="h-dl" data-i="dl">${esc(T.dl)}</h2><p class="dn" data-i="dn">${esc(T.dn)}</p>
<div class="dl">${PLAT.map(([id, n, fs]) => `<div class="pk" data-os="${id}"><h3>${n}<span class="rec" data-i="dr" hidden>${esc(T.dr)}</span></h3>${fs.map(([a, f]) => `<a class="get" href="${BASE}${f}" download><b>${a}</b><code dir="ltr">${f.replace(`PECETE-${V}-`, '')}</code></a>`).join('')}</div>`).join('')}
<div class="pk" data-os="mob"><h3><span data-i="dm">${esc(T.dm)}</span><span class="rec" data-i="dr" hidden>${esc(T.dr)}</span></h3><a class="get" href="${INSTALL}"><b>Android</b><code dir="ltr">Termux</code></a><a class="get" href="${CODESPACES}"><b>iPhone · iPad</b><code dir="ltr">Codespaces</code></a><p class="mn" data-i="dmn">${esc(T.dmn)}</p></div></div>
<p class="more"><a href="${BASE}PECETE-${V}-source.zip" data-i="dsrc">${esc(T.dsrc)}</a><a href="${BASE}SHA256SUMS" data-i="dsum">${esc(T.dsum)}</a><a href="${REPO}/releases" data-i="dall">${esc(T.dall)}</a><a href="${INSTALL}" data-i="di">${esc(T.di)}</a></p>
<p class="more rust"><span data-i="dru">${esc(T.dru)}</span>${RUST.map(([a, f]) => `<a href="${BASE}${f}" download>${a}</a>`).join('')}</p>
<div class="honest"><ul><li data-i="dw">${esc(T.dw)}</li></ul></div></section>
<section aria-labelledby="h-fl"><h2 id="h-fl" data-i="k6t">${esc(T.k6t)}</h2>
<video id="film" class="film" controls playsinline preload="none" poster="film/pecete-en.jpg" src="film/pecete-en.mp4" aria-label="${esc(T.ti)}"></video>
<div class="show" role="group" aria-roledescription="carousel" aria-label="${esc(T.k6t)}"><div class="track" id="track" tabindex="0">${SHOTS.map((f, i) => { const n = Number(f.match(/\d+/)[0]); return `<figure class="slide"><img ${i ? 'loading="lazy" ' : ''}src="shots/${f}" width="1280" height="800" alt=""><figcaption><b data-i="s${n}t">${esc(T[`s${n}t`])}</b> <span data-i="s${n}d">${esc(T[`s${n}d`])}</span> <i dir="ltr">${i + 1} / ${SHOTS.length}</i></figcaption></figure>`; }).join('')}</div>
<div class="nav"><button type="button" id="pv" data-ia="pv" aria-label="${esc(T.pv)}">‹</button><button type="button" id="nx" data-ia="nx" aria-label="${esc(T.nx)}">›</button></div></div>
</section>
<section aria-labelledby="h-do"><h2 id="h-do" data-i="sd">${esc(T.sd)}</h2><ul class="ledger">${CARDS.map(entry).join('')}</ul></section>
<section aria-labelledby="h-st"><h2 id="h-st" data-i="ss">${esc(T.ss)}</h2><ol class="steps">
<li><p data-i="p1">${esc(T.p1)}</p></li>
<li><p data-i="p2">${esc(T.p2)}</p><pre class="cmd" dir="ltr">${esc(CMD)}</pre></li>
<li><p data-i="p3">${esc(T.p3)}</p></li></ol></section>
<section aria-labelledby="h-hn"><h2 id="h-hn" data-i="sh">${esc(T.sh)}</h2><div class="honest"><ul><li data-i="h1">${esc(T.h1)}</li><li data-i="h2">${esc(T.h2)}</li><li data-i="h3">${esc(T.h3)}</li></ul></div></section>
</main>
<footer><div data-i="ft">${esc(T.ft)}</div><div class="links"><a href="${REPO}">GitHub</a><a href="${REPO}/blob/main/MANUAL.md">MANUAL</a><a href="${REPO}/blob/main/LICENSE">Apache-2.0</a><a href="${REPO}/blob/main/SECURITY.md">SECURITY</a></div></footer>
</div>
<script type="application/json" id="i18n">${data}</script>
<script>
(function(){
var D=JSON.parse(document.getElementById('i18n').textContent),N=${names},RTL={yi:1},sel=document.getElementById('lang'),st=document.getElementById('stage');
Object.keys(N).forEach(function(c){var o=document.createElement('option');o.value=c;o.textContent=N[c];sel.appendChild(o)});
function pick(){var u=new URLSearchParams(location.search).get('lang');if(u&&D[u])return u;try{var s=localStorage.getItem('pecete-lang');if(s&&D[s])return s}catch(e){}
var l=(navigator.languages||[navigator.language||'en']);for(var i=0;i<l.length;i++){var b=String(l[i]).toLowerCase().split('-')[0];if(D[b])return b}return 'en'}
function apply(c){var t=D[c];document.documentElement.lang=c;document.documentElement.dir=RTL[c]?'rtl':'ltr';sel.value=c;sel.setAttribute('aria-label',t.lg);
document.querySelectorAll('[data-i]').forEach(function(e){var v=t[e.getAttribute('data-i')];if(v)e.textContent=v});document.querySelectorAll('[data-ia]').forEach(function(e){var v=t[e.getAttribute('data-ia')];if(v)e.setAttribute('aria-label',v)});document.title=t.ti;var f=document.getElementById('film');if(f&&f.getAttribute('data-l')!==c){var was=!f.paused;f.setAttribute('data-l',c);f.poster='film/pecete-'+c+'.jpg';f.src='film/pecete-'+c+'.mp4';f.setAttribute('aria-label',t.ti);if(was)f.play().catch(function(){})};
var m=document.querySelector('meta[name=description]');if(m)m.setAttribute('content',t.de)}
var RTLD=false;var tr=document.getElementById('track');function go(d){var w=tr.clientWidth+16;tr.scrollBy({left:d*w,behavior:matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth'})}document.getElementById('pv').onclick=function(){go(RTLD?1:-1)};document.getElementById('nx').onclick=function(){go(RTLD?-1:1)};tr.addEventListener('keydown',function(e){if(e.key==='ArrowRight'){go(RTLD?-1:1);e.preventDefault()}if(e.key==='ArrowLeft'){go(RTLD?1:-1);e.preventDefault()}});sel.addEventListener('change',function(){apply(sel.value);RTLD=!!RTL[sel.value];try{localStorage.setItem('pecete-lang',sel.value)}catch(e){}
try{var u=new URL(location.href);u.searchParams.set('lang',sel.value);history.replaceState(null,'',u)}catch(e){}});
apply(pick());RTLD=document.documentElement.dir==='rtl';
var rm=window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches;
function stamp(){st.classList.remove('on','rest');void st.offsetWidth;st.classList.add('on')}
if(rm){st.classList.add('rest')}else{setTimeout(stamp,500)}
document.getElementById('seal').addEventListener('click',function(){if(rm){st.classList.add('rest');return}st.classList.remove('on');void st.offsetWidth;setTimeout(stamp,60)});
})();
</script>
<script>
(function(){var u=navigator.userAgent||'',k=/Android|iPhone|iPad|iPod/.test(u)?'mob':/Windows/.test(u)?'win':/Mac/.test(u)?'mac':/Linux|X11|CrOS/.test(u)?'lin':'';if(!k)return;var c=document.querySelector('.pk[data-os="'+k+'"]');if(!c)return;c.classList.add('sug');var r=c.querySelector('.rec');if(r)r.hidden=false})();
</script>
</body>
</html>
`;
  const alts = LANGS.map(([c]) => `<link rel="alternate" hreflang="${c}" href="${SITE}${c}/">`).join('') + `<link rel="alternate" hreflang="x-default" href="${SITE}">`;
  const pageUrl = `${SITE}${sub ? lang + '/' : ''}`;
  const ld = JSON.stringify({ '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'PECETE', description: T.de, url: SITE, applicationCategory: 'DeveloperApplication', operatingSystem: 'Windows, macOS, Linux (Node.js 24+)', inLanguage: lang, isAccessibleForFree: true, offers: { '@type': 'Offer', price: '0', priceCurrency: 'EUR' }, license: 'https://github.com/chiuta/PECETE/blob/main/LICENSE', author: { '@type': 'Person', name: 'Alexandru-Ionuț Chiuță', alternateName: 'Alexio', url: 'https://chiuta.ro/' } }).replace(/</g, '\\u003c');
  const seo = `<meta property="og:url" content="${pageUrl}"><meta property="og:site_name" content="PECETE"><script type="application/ld+json">${ld}</script>`;
  let out = html.replace('<link rel="icon"', `${alts}<link rel="canonical" href="${pageUrl}">${seo}<link rel="icon"`);
  if (!sub) return out;
  const P = '../';
  out = out.replace('href="seal.svg"', `href="${P}seal.svg"`).replaceAll('href="shots/', `href="${P}shots/`).replaceAll('src="shots/', `src="${P}shots/`)
    .replace('poster="film/pecete-en.jpg" src="film/pecete-en.mp4"', `poster="${P}film/pecete-${lang}.jpg" src="${P}film/pecete-${lang}.mp4"`)
    .replace(/<script type="application\/json" id="i18n">[\s\S]*?<\/script>\n<script>[\s\S]*?<\/script>/, () => `<script>
(function(){var N=${names},sel=document.getElementById('lang'),st=document.getElementById('stage');
Object.keys(N).forEach(function(c){var o=document.createElement('option');o.value=c;o.textContent=N[c];sel.appendChild(o)});sel.value='${lang}';var RTLD=${RTL.has(lang)};${JSBTN}
sel.addEventListener('change',function(){try{localStorage.setItem('pecete-lang',sel.value)}catch(e){}location.href='../'+sel.value+'/'});
var rm=window.matchMedia&&matchMedia('(prefers-reduced-motion: reduce)').matches;
function stamp(){st.classList.remove('on','rest');void st.offsetWidth;st.classList.add('on')}
if(rm){st.classList.add('rest')}else{setTimeout(stamp,500)}
document.getElementById('seal').addEventListener('click',function(){if(rm){st.classList.add('rest');return}st.classList.remove('on');void st.offsetWidth;setTimeout(stamp,60)});
})();
</script>`);
  return out;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  mkdirSync(join(root, 'docs'), { recursive: true });
  writeFileSync(join(root, 'docs', 'index.html'), pageHtml());
  for (const [c] of LANGS) { mkdirSync(join(root, 'docs', c), { recursive: true }); writeFileSync(join(root, 'docs', c, 'index.html'), pageHtml(c, true)); }
  writeFileSync(join(root, 'docs', 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${['', ...LANGS.map(([c]) => c + '/')].map((u) => `<url><loc>${SITE}${u}</loc></url>`).join('\n')}\n</urlset>\n`);
  writeFileSync(join(root, 'docs', 'seal.svg'), sealSvg({ size: 400, id: 'r' }));
  writeFileSync(join(root, 'docs', '.nojekyll'), '');
  writeFileSync(join(root, 'docs', 'robots.txt'), `User-agent: *\nAllow: /\nSitemap: ${SITE}sitemap.xml\n`);
  for (const [c] of LANGS) writeFileSync(join(root, c === 'en' ? 'README.md' : `README.${c}.md`), readme(c));
  console.log(`Gata: docs/index.html + ${LANGS.length} README-uri (site: ${SITE})`);
}
