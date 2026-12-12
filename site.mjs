// SPDX-License-Identifier: Apache-2.0
// Pagină de descărcări verificabile (HTML unic, offline), generată din ultimele versiuni de pe GitHub.
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const osOf = (n) => /\.(exe|msi|msix|appx)$|win/i.test(n) ? 'Windows' : /\.(dmg|pkg)$|mac|darwin|osx/i.test(n) ? 'macOS' : /\.apk$|\.aab$/i.test(n) ? 'Android' : /\.ipa$/i.test(n) ? 'iOS' : /\.(deb|rpm|appimage|snap|flatpak)$|linux/i.test(n) ? 'Linux' : /\.(zip|xpi|crx)$/i.test(n) ? 'Extensie' : 'Altele';
/** apps: [{repo, tag, assets:[{name,url,size}], keyId, desc?, revoked?[]}] */
export function buildSite(apps, { title = 'Descărcări verificate', owner = '', revoked = [] } = {}) {
  const rows = apps.map((a) => {
    const name = a.repo.split('/')[1], groups = {};
    for (const x of a.assets || []) { if (/SHA256SUMS|\.sig$|PECETE-TAG/i.test(x.name)) continue; (groups[osOf(x.name)] ||= []).push(x); }
    const btn = Object.entries(groups).map(([os, L]) => `<div class="os"><b>${esc(os)}</b>${L.map((x) => `<a href="${esc(x.url)}" rel="noopener">${esc(x.name)}</a>`).join('')}</div>`).join('') || '<p class="mut">Nicio versiune publicată încă.</p>';
    const sum = (a.assets || []).find((x) => /^SHA256SUMS$/.test(x.name)), sig = (a.assets || []).find((x) => /^SHA256SUMS\.sig$/.test(x.name));
    return `<article id="${esc(name.toLowerCase())}" data-n="${esc(name.toLowerCase())}"><h2>${esc(name)} <small>${esc(a.tag || '')}</small></h2>${a.desc ? `<p>${esc(a.desc)}</p>` : ''}${btn}
<details><summary>Verifică descărcarea</summary><p>Instalare verificată (Linux/macOS):</p><pre>curl -fsSL https://raw.githubusercontent.com/${esc(a.repo)}/HEAD/.pecete/install.sh | PECETE_KEYID=${esc(a.keyId || '')} sh</pre>
<p>Windows (PowerShell):</p><pre>$env:PECETE_KEYID='${esc(a.keyId || '')}'; irm https://raw.githubusercontent.com/${esc(a.repo)}/HEAD/.pecete/install.ps1 | iex</pre>
<p>Amprenta cheii: <code>${esc(a.keyId || 'necunoscută')}</code>${sum ? ` · <a href="${esc(sum.url)}">SHA256SUMS</a>` : ''}${sig ? ` · <a href="${esc(sig.url)}">semnătură</a>` : ''}</p></details></article>`;
  }).join('\n');
  const rev = revoked.length ? `<section class="rev"><h2>Chei revocate</h2><p>Nu instala nimic semnat cu aceste chei:</p><ul>${revoked.map((r) => `<li><code>${esc(r.keyId)}</code> (${esc(r.repo)}, ${esc((r.at || '').slice(0, 10))}): ${esc(r.reason || '')}</li>`).join('')}</ul></section>` : '';
  return `<!doctype html><html lang="ro"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${esc(title)}</title>
<style>:root{--bg:#f4f1ea;--ink:#1c2230;--mut:#5d6679;--line:#d8d1c0;--acc:#1f4e79}@media(prefers-color-scheme:dark){:root{--bg:#10151f;--ink:#e9ecf3;--mut:#9aa5bd;--line:#2a3550;--acc:#8fc1f0}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.55 system-ui,sans-serif}header,main{max-width:860px;margin:auto;padding:18px}
input{width:100%;padding:10px 12px;border:1px solid var(--line);border-radius:8px;background:transparent;color:inherit;font:inherit}
article{border-top:1px solid var(--line);padding:14px 0}h1{font-size:24px;margin:.2em 0}h2{font-size:19px;margin:.2em 0}small,.mut{color:var(--mut);font-weight:400}
.os{display:flex;flex-wrap:wrap;gap:6px;align-items:center;margin:4px 0}.os b{min-width:84px}.os a{border:1px solid var(--line);border-radius:8px;padding:4px 10px;color:var(--acc);text-decoration:none}.os a:hover,.os a:focus-visible{border-color:var(--acc)}
pre{overflow:auto;background:rgba(127,127,127,.12);padding:8px;border-radius:6px;font-size:13px}.rev{border:1px solid #b33;border-radius:8px;padding:0 14px;margin-top:20px}summary{cursor:pointer}</style></head><body>
<header><h1>${esc(title)}</h1><p class="mut">Fiecare fișier este semnat cu o cheie proprie aplicației. Instalatorii de mai jos refuză orice fișier a cărui semnătură nu se potrivește.</p><input id="q" type="search" placeholder="Caută o aplicație" aria-label="Caută o aplicație"></header>
<main>${rows}${rev}</main><script>document.getElementById('q').oninput=e=>{const v=e.target.value.toLowerCase();document.querySelectorAll('article').forEach(a=>a.hidden=!a.dataset.n.includes(v))}</script></body></html>`;
}
