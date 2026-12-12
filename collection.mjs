// SPDX-License-Identifier: Apache-2.0
// Construiește o „aplicație-colecție" din aplicațiile HTML: un singur produs instalabil și offline,
// în loc de zeci de listări asemănătoare (risc de respingere pentru conținut similar la magazinele mari).
import { mkdirSync, writeFileSync, readFileSync, readdirSync, statSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import { join, basename, extname } from 'node:path';
import { deflateSync } from 'node:zlib';

const slug = (s) => String(s).toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'app';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

// --- PNG minimal (fără biblioteci): pictogramă rotunjită cu inele și rețea de puncte ---
const CRC = (() => { const t = new Uint32Array(256); for (let n = 0; n < 256; n++) { let c = n; for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1; t[n] = c >>> 0; } return t; })();
const crc = (b) => { let c = 0xffffffff; for (const x of b) c = CRC[(c ^ x) & 255] ^ (c >>> 8); return (c ^ 0xffffffff) >>> 0; };
const chunk = (type, data) => { const len = Buffer.alloc(4); len.writeUInt32BE(data.length); const td = Buffer.concat([Buffer.from(type), data]); const c = Buffer.alloc(4); c.writeUInt32BE(crc(td)); return Buffer.concat([len, td, c]); };
export function iconPng(size, maskable = false) {
  const px = Buffer.alloc(size * size * 4), cx = size / 2, R = size * (maskable ? 0 : 0.22);
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    const i = (y * size + x) * 4, u = x / size, v = y / size;
    // colțuri rotunjite
    const dx = Math.max(R - x, x - (size - 1 - R), 0), dy = Math.max(R - y, y - (size - 1 - R), 0);
    if (R > 0 && dx * dx + dy * dy > R * R) continue;
    let r = 15 + 20 * v, g = 20 + 30 * v, b = 38 + 60 * u; // fundal albastru-cerneală
    const d = Math.hypot(x - cx, y - cx) / size;
    const ring = (rad, w) => Math.max(0, 1 - Math.abs(d - rad) / w);
    const a = Math.max(ring(0.36, 0.012), ring(0.27, 0.01) * 0.7, ring(0.18, 0.008) * 0.5);
    r += (232 - r) * a; g += (181 - g) * a; b += (92 - b) * a;
    for (let gy = -1; gy <= 1; gy++) for (let gx = -1; gx <= 1; gx++) { // 3×3 puncte: o „colecție"
      const px0 = cx + gx * size * 0.1, py0 = cx + gy * size * 0.1, dd = Math.hypot(x - px0, y - py0) / size;
      const dot = Math.max(0, Math.min(1, (0.026 - dd) / 0.004)); r += (244 - r) * dot; g += (232 - g) * dot; b += (200 - b) * dot;
    }
    px[i] = r; px[i + 1] = g; px[i + 2] = b; px[i + 3] = 255;
  }
  const raw = Buffer.alloc((size * 4 + 1) * size); for (let y = 0; y < size; y++) { raw[y * (size * 4 + 1)] = 0; px.copy(raw, y * (size * 4 + 1) + 1, y * size * 4, (y + 1) * size * 4); }
  const ihdr = Buffer.alloc(13); ihdr.writeUInt32BE(size, 0); ihdr.writeUInt32BE(size, 4); ihdr[8] = 8; ihdr[9] = 6;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk('IHDR', ihdr), chunk('IDAT', deflateSync(raw, { level: 9 })), chunk('IEND', Buffer.alloc(0))]);
}

function copyDir(src, dst, depth = 0) {
  if (depth > 4) return 0; mkdirSync(dst, { recursive: true }); let n = 0;
  for (const e of readdirSync(src, { withFileTypes: true })) {
    if (['.git', 'node_modules', '.github', 'target'].includes(e.name) || e.isSymbolicLink()) continue;
    const s = join(src, e.name), d = join(dst, e.name);
    if (e.isDirectory()) n += copyDir(s, d, depth + 1);
    else { try { if (statSync(s).size <= 8e6 && !/\.(rs|kt|java|swift|lock|toml|gradle)$/i.test(e.name)) { copyFileSync(s, d); n++; } } catch {} }
  }
  return n;
}
const mainHtml = (dir) => {
  const hs = readdirSync(dir).filter((f) => /\.html?$/i.test(f)); if (!hs.length) return null;
  return hs.includes('index.html') ? 'index.html' : hs.sort((a, b) => statSync(join(dir, b)).size - statSync(join(dir, a)).size)[0];
};
const title = (dir, html, name) => { try { return /<title>([^<]{1,80})<\/title>/i.exec(readFileSync(join(dir, html), 'utf8'))?.[1].trim() || name; } catch { return name; } };
const blurb = (dir, name) => { try { const f = readdirSync(dir).find((x) => /^README/i.test(x)); if (!f) return ''; const t = readFileSync(join(dir, f), 'utf8').split(/\n\s*\n/).map((p) => p.replace(/[#*_`>\[\]]/g, '').trim()).find((p) => p.length > 40 && !/^https?:/.test(p)); return (t || '').replace(/\s+/g, ' ').slice(0, 160); } catch { return ''; } };

/** apps: [{name, dir, tags?}] ; opts: {out, title, owner, version}. Returnează {out, count, skipped[]}. */
export function buildCollection(apps, opts) {
  const out = opts.out; rmSync(out, { recursive: true, force: true }); mkdirSync(join(out, 'apps'), { recursive: true });
  const list = [], skipped = [], used = new Set();
  for (const a of apps) {
    const html = mainHtml(a.dir); if (!html) { skipped.push({ name: a.name, why: 'nu are fișier HTML în rădăcină' }); continue; }
    let s = slug(a.name), n = 2; while (used.has(s)) s = slug(a.name) + '-' + n++; used.add(s);
    copyDir(a.dir, join(out, 'apps', s));
    list.push({ slug: s, name: a.name, title: title(a.dir, html, a.name), entry: html, desc: blurb(a.dir, a.name), tags: a.tags || [], size: statSync(join(a.dir, html)).size });
  }
  list.sort((x, y) => x.title.localeCompare(y.title, 'ro'));
  const T = opts.title || 'Colecția', files = [];
  const walkRel = (d, base = '') => { for (const e of readdirSync(d, { withFileTypes: true })) { const r = base + e.name; e.isDirectory() ? walkRel(join(d, e.name), r + '/') : files.push(r); } };
  writeFileSync(join(out, 'apps.json'), JSON.stringify({ title: T, version: opts.version || '1.0.0', apps: list }, null, 1));
  writeFileSync(join(out, 'icon-192.png'), iconPng(192)); writeFileSync(join(out, 'icon-512.png'), iconPng(512)); writeFileSync(join(out, 'icon-maskable-512.png'), iconPng(512, true));
  writeFileSync(join(out, 'manifest.webmanifest'), JSON.stringify({ name: T, short_name: T.slice(0, 12), start_url: './', scope: './', display: 'standalone', background_color: '#0f1420', theme_color: '#0f1420', lang: 'ro',
    description: `Colecție de ${list.length} aplicații care merg complet offline, fără cont și fără urmărire.`,
    icons: [{ src: 'icon-192.png', sizes: '192x192', type: 'image/png' }, { src: 'icon-512.png', sizes: '512x512', type: 'image/png' }, { src: 'icon-maskable-512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' }] }, null, 1));
  writeFileSync(join(out, 'index.html'), hubHtml(T));
  walkRel(out);
  const pre = ['./', ...files.filter((f) => f !== 'sw.js').map((f) => './' + f)];
  writeFileSync(join(out, 'sw.js'), `// Serviciu offline: păstrează colecția în memorie ca să meargă fără rețea.\nconst V='coll-${Date.now().toString(36)}';const FILES=${JSON.stringify(pre)};\nself.addEventListener('install',e=>{e.waitUntil(caches.open(V).then(c=>c.addAll(FILES)).then(()=>self.skipWaiting()))});\nself.addEventListener('activate',e=>{e.waitUntil(caches.keys().then(k=>Promise.all(k.filter(x=>x!==V).map(x=>caches.delete(x)))).then(()=>self.clients.claim()))});\nself.addEventListener('fetch',e=>{if(e.request.method!=='GET')return;e.respondWith(caches.match(e.request,{ignoreSearch:true}).then(r=>r||fetch(e.request)))});\n`);
  writeFileSync(join(out, 'LEGAL.txt'), `${T}\nLicență: Apache-2.0 pentru colecție; fiecare aplicație păstrează licența din propriul depozit.\nNu colectează date, nu are cont, nu folosește analitice și nu face cereri în afara acestei aplicații.\n`);
  return { out, count: list.length, skipped, apps: list };
}

function hubHtml(T) {
  return `<!doctype html><html lang="ro"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover"><title>${esc(T)}</title>
<link rel="manifest" href="manifest.webmanifest"><link rel="icon" href="icon-192.png"><meta name="theme-color" content="#0f1420">
<style>
:root{--bg:#0f1420;--panel:#171e2e;--line:#2a3550;--ink:#eef0f6;--mut:#9aa6c2;--acc:#e8b55c;--ok:#7fd1a0}
@media (prefers-color-scheme:light){:root{--bg:#f6f1e6;--panel:#fffaf0;--line:#d9ceb6;--ink:#1a2036;--mut:#5b6580;--acc:#9a6411}}
*{box-sizing:border-box}html,body{margin:0;height:100%}body{background:var(--bg);color:var(--ink);font:16px/1.5 Georgia,'Iowan Old Style',serif}
header{position:sticky;top:0;background:var(--bg);border-bottom:1px solid var(--line);padding:calc(10px + env(safe-area-inset-top)) 16px 10px;z-index:5}
h1{font-size:20px;margin:0 0 8px;letter-spacing:.01em}.row{display:flex;gap:8px;flex-wrap:wrap;align-items:center}
input[type=search]{flex:1;min-width:180px;background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:10px;padding:10px 12px;font:inherit}
button,.btn{background:var(--panel);color:var(--ink);border:1px solid var(--line);border-radius:10px;padding:9px 12px;font:inherit;cursor:pointer}
button:hover{border-color:var(--acc)}button:focus-visible,input:focus-visible,a:focus-visible{outline:2px solid var(--acc);outline-offset:2px}
.chips{margin-top:8px;display:flex;gap:6px;flex-wrap:wrap}.chip{padding:3px 10px;border-radius:99px;font-size:13px}.chip[aria-pressed=true]{background:var(--acc);color:#141414;border-color:var(--acc)}
main{padding:16px;display:grid;grid-template-columns:repeat(auto-fill,minmax(240px,1fr));gap:12px}
.card{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:14px;display:flex;flex-direction:column;gap:6px}
.card h2{font-size:17px;margin:0}.card p{margin:0;color:var(--mut);font-size:14px;flex:1}.card .act{display:flex;gap:6px}.card .act button:first-child{flex:1;background:var(--acc);color:#141414;border-color:var(--acc);font-weight:700}
.empty{grid-column:1/-1;color:var(--mut);text-align:center;padding:40px 0}
#viewer{position:fixed;inset:0;background:var(--bg);display:none;flex-direction:column;z-index:20}#viewer.on{display:flex}
#viewer .bar{display:flex;gap:8px;align-items:center;padding:calc(8px + env(safe-area-inset-top)) 12px 8px;border-bottom:1px solid var(--line)}#viewer iframe{flex:1;border:0;width:100%;background:#fff}
footer{padding:16px;color:var(--mut);font-size:13px;text-align:center}
</style></head><body>
<header><h1>${esc(T)}</h1><div class="row"><input id="q" type="search" placeholder="Caută o aplicație" aria-label="Caută o aplicație"><button id="fav" aria-pressed="false">Doar favoritele</button><button id="rnd">Aleatoriu</button><button id="inst" hidden>Instalează</button><button id="exp">Exportă favorite</button><button id="imp">Importă</button><input id="file" type="file" accept="application/json" hidden></div><div class="chips" id="chips"></div></header>
<main id="grid" aria-live="polite"></main>
<div id="viewer" role="dialog" aria-modal="true" aria-label="Aplicație deschisă"><div class="bar"><button id="back">← Înapoi</button><strong id="vt"></strong></div><iframe id="fr" sandbox="allow-scripts allow-same-origin allow-forms allow-modals allow-popups allow-downloads allow-pointer-lock" title="Aplicație"></iframe></div>
<footer id="foot"></footer>
<script>
const $=s=>document.querySelector(s);let DATA={apps:[]},favs=new Set(),recent=[],tag='',onlyFav=false;
const ld=(k,d)=>{try{return JSON.parse(localStorage.getItem(k))??d}catch{return d}},sv=(k,v)=>{try{localStorage.setItem(k,JSON.stringify(v))}catch{}};
favs=new Set(ld('fav',[]));recent=ld('rec',[]);
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
function draw(){const q=$('#q').value.trim().toLowerCase();
 let L=DATA.apps.filter(a=>(!q||(a.title+' '+a.desc+' '+a.tags.join(' ')).toLowerCase().includes(q))&&(!tag||a.tags.includes(tag))&&(!onlyFav||favs.has(a.slug)));
 L.sort((a,b)=>(favs.has(b.slug)-favs.has(a.slug))||(recent.indexOf(a.slug)<0?99:recent.indexOf(a.slug))-(recent.indexOf(b.slug)<0?99:recent.indexOf(b.slug))||a.title.localeCompare(b.title,'ro'));
 $('#grid').innerHTML=L.length?L.map(a=>'<article class="card"><h2>'+esc(a.title)+'</h2><p>'+esc(a.desc||'')+'</p><div class="act"><button data-o="'+a.slug+'">Deschide</button><button data-f="'+a.slug+'" aria-pressed="'+favs.has(a.slug)+'" title="Favorit">'+(favs.has(a.slug)?'★':'☆')+'</button></div></article>').join(''):'<div class="empty">Nicio aplicație nu se potrivește.</div>';
 $('#foot').textContent=DATA.apps.length+' aplicații · merg offline · fără cont, fără urmărire';}
function open_(slug){const a=DATA.apps.find(x=>x.slug===slug);if(!a)return;recent=[slug,...recent.filter(x=>x!==slug)].slice(0,12);sv('rec',recent);
 $('#vt').textContent=a.title;$('#fr').src='apps/'+a.slug+'/'+encodeURI(a.entry);$('#viewer').classList.add('on');history.pushState({a:slug},'');}
function close_(){$('#viewer').classList.remove('on');$('#fr').src='about:blank';draw();}
$('#grid').onclick=e=>{const o=e.target.closest('[data-o]'),f=e.target.closest('[data-f]');if(o)open_(o.dataset.o);if(f){const s=f.dataset.f;favs.has(s)?favs.delete(s):favs.add(s);sv('fav',[...favs]);draw();}};
$('#back').onclick=()=>history.state?.a?history.back():close_();addEventListener('popstate',()=>{if($('#viewer').classList.contains('on'))close_()});
addEventListener('keydown',e=>{if(e.key==='Escape'&&$('#viewer').classList.contains('on'))$('#back').click()});
$('#q').oninput=draw;$('#fav').onclick=e=>{onlyFav=!onlyFav;e.target.setAttribute('aria-pressed',onlyFav);draw()};
$('#rnd').onclick=()=>{const L=DATA.apps;if(L.length)open_(L[Math.floor(Math.random()*L.length)].slug)};
$('#exp').onclick=()=>{const b=new Blob([JSON.stringify({favorite:[...favs]},null,1)],{type:'application/json'}),u=URL.createObjectURL(b),a=document.createElement('a');a.href=u;a.download='favorite.json';a.click();setTimeout(()=>URL.revokeObjectURL(u),2000)};
$('#imp').onclick=()=>$('#file').click();$('#file').onchange=async e=>{try{const j=JSON.parse(await e.target.files[0].text());favs=new Set((j.favorite||[]).filter(x=>DATA.apps.some(a=>a.slug===x)));sv('fav',[...favs]);draw()}catch{alert('Fișier invalid.')}};
let dp=null;addEventListener('beforeinstallprompt',e=>{e.preventDefault();dp=e;$('#inst').hidden=false});$('#inst').onclick=async()=>{if(dp){dp.prompt();dp=null;$('#inst').hidden=true}};
fetch('apps.json').then(r=>r.json()).then(d=>{DATA=d;const tags=[...new Set(d.apps.flatMap(a=>a.tags))].sort();
 $('#chips').innerHTML=tags.map(t=>'<button class="chip" data-t="'+esc(t)+'" aria-pressed="false">'+esc(t)+'</button>').join('');
 $('#chips').onclick=e=>{const b=e.target.closest('[data-t]');if(!b)return;tag=tag===b.dataset.t?'':b.dataset.t;document.querySelectorAll('.chip').forEach(c=>c.setAttribute('aria-pressed',c.dataset.t===tag));draw()};draw()}).catch(()=>{$('#grid').innerHTML='<div class="empty">Nu pot încărca lista de aplicații.</div>'});
if('serviceWorker' in navigator)addEventListener('load',()=>navigator.serviceWorker.register('sw.js').catch(()=>{}));
</script></body></html>`;
}
