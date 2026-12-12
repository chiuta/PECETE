// SPDX-License-Identifier: Apache-2.0
// Audit static de accesibilitate pentru pagini HTML, fără DOM: expresii regulate pe etichete.
// Limite: nu rulează JavaScript, nu vede conținut generat dinamic, contrastul se calculează doar pentru reguli CSS cu culori hexazecimale.
const tags = (html, name) => [...html.matchAll(new RegExp(`<${name}\\b([^>]*)>`, 'gi'))].map((m) => ({ attrs: m[1], idx: m.index }));
const attr = (a, n) => { const m = new RegExp(`(?:^|\\s)${n}\\s*=\\s*("([^"]*)"|'([^']*)'|([^\\s>]+))`, 'i').exec(a); return m ? (m[2] ?? m[3] ?? m[4] ?? '') : null; };
const hasAttr = (a, n) => new RegExp(`(?:^|\\s)${n}(?:\\s*=|\\s|$)`, 'i').test(a);
function lum(h) { h = String(h).replace('#', ''); if (!/^[0-9a-f]+$/i.test(h)) return null; if (h.length === 3) h = [...h].map((c) => c + c).join(''); if (h.length !== 6) return null; const [r, g, b] = [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16) / 255).map((c) => (c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; }
export function contrast(a, b) { const x = lum(a), y = lum(b); if (x == null || y == null) return null; const [hi, lo] = x > y ? [x, y] : [y, x]; return (hi + 0.05) / (lo + 0.05); }
export function auditHtml(html) {
  const f = [], add = (id, sev, msg, n = 1) => f.push({ id, sev, msg, count: n });
  const noScript = html.replace(/<script[\s\S]*?<\/script>/gi, '').replace(/<!--[\s\S]*?-->/g, '');
  const root = /<html\b([^>]*)>/i.exec(noScript);
  if (!root || !attr(root[1], 'lang')) add('lang', 'important', 'Elementul <html> nu are atributul lang; cititoarele de ecran aleg greșit vocea.');
  if (!/<title[^>]*>\s*\S/i.test(noScript)) add('title', 'important', 'Pagina nu are <title>.');
  const vp = tags(noScript, 'meta').find((m) => /name\s*=\s*["']?viewport/i.test(m.attrs));
  if (!vp) add('viewport', 'important', 'Lipsește meta viewport; pagina nu se adaptează pe telefon.');
  else if (/user-scalable\s*=\s*(no|0)|maximum-scale\s*=\s*1(\.0)?\b/i.test(vp.attrs)) add('zoom', 'important', 'Viewport blochează mărirea (user-scalable=no / maximum-scale=1).');
  const imgs = tags(noScript, 'img').filter((t) => !hasAttr(t.attrs, 'alt')); if (imgs.length) add('img-alt', 'important', 'Imagini fără atributul alt.', imgs.length);
  const labelFor = new Set([...noScript.matchAll(/<label\b[^>]*\bfor\s*=\s*["']?([^"'\s>]+)/gi)].map((m) => m[1]));
  let bad = 0; for (const t of [...tags(noScript, 'input'), ...tags(noScript, 'select'), ...tags(noScript, 'textarea')]) {
    const type = (attr(t.attrs, 'type') || 'text').toLowerCase(); if (['hidden', 'submit', 'button', 'reset', 'image'].includes(type)) continue;
    const id = attr(t.attrs, 'id'); const before = noScript.slice(Math.max(0, t.idx - 200), t.idx);
    if (!(hasAttr(t.attrs, 'aria-label') || hasAttr(t.attrs, 'aria-labelledby') || hasAttr(t.attrs, 'title') || (id && labelFor.has(id)) || /<label\b[^>]*>(?:(?!<\/label>)[\s\S])*$/i.test(before))) bad++;
  }
  if (bad) add('field-label', 'important', 'Câmpuri de formular fără etichetă (label, aria-label sau title). Placeholder-ul singur nu este etichetă.', bad);
  const unnamed = [...noScript.matchAll(/<(button|a)\b([^>]*)>([\s\S]*?)<\/\1>/gi)].filter((m) => { const inner = m[3].replace(/<[^>]*>/g, '').trim(); const imgAlt = /<img\b[^>]*\balt\s*=\s*["'][^"']+/i.test(m[3]); return !inner && !imgAlt && !hasAttr(m[2], 'aria-label') && !hasAttr(m[2], 'aria-labelledby') && !hasAttr(m[2], 'title'); });
  if (unnamed.length) add('name', 'important', 'Butoane sau legături fără text accesibil.', unnamed.length);
  const clicky = [...noScript.matchAll(/<(div|span|li|td|p)\b([^>]*\bonclick\b[^>]*)>/gi)].filter((m) => !/role\s*=/i.test(m[2]) || !/tabindex/i.test(m[2]));
  if (clicky.length) add('click-div', 'important', 'Elemente care reacționează la clic, dar nu sunt butoane (fără role și tabindex): nu se pot folosi de la tastatură.', clicky.length);
  const tab = [...noScript.matchAll(/tabindex\s*=\s*["']?([1-9]\d*)/gi)]; if (tab.length) add('tabindex', 'minor', 'tabindex pozitiv schimbă ordinea firească de navigare.', tab.length);
  const css = [...noScript.matchAll(/<style[^>]*>([\s\S]*?)<\/style>/gi)].map((m) => m[1]).join('\n');
  if (/outline\s*:\s*(none|0)\b/i.test(css) && !/:focus-visible|:focus\s*\{[^}]*(box-shadow|border|background)/i.test(css)) add('focus', 'important', 'Conturul de focalizare este eliminat fără o alternativă vizibilă.');
  if (/(animation|transition)\s*:/i.test(css) && !/prefers-reduced-motion/i.test(css)) add('motion', 'minor', 'Animații fără suport pentru prefers-reduced-motion.');
  let low = 0, worst = 99; for (const m of css.matchAll(/\{([^{}]*)\}/g)) {
    const col = /(?:^|;)\s*color\s*:\s*(#[0-9a-f]{3,6})\b/i.exec(m[1]), bg = /(?:^|;)\s*background(?:-color)?\s*:\s*(#[0-9a-f]{3,6})\b/i.exec(m[1]);
    if (col && bg) { const c = contrast(col[1], bg[1]); if (c != null && c < 4.5) { low++; worst = Math.min(worst, c); } }
  }
  if (low) add('contrast', 'important', `Contrast sub 4,5:1 în ${low} reguli CSS (cel mai slab ${worst.toFixed(1)}:1).`, low);
  const hs = [...noScript.matchAll(/<h([1-6])\b/gi)].map((m) => +m[1]); if (!hs.includes(1) && hs.length) add('h1', 'minor', 'Nu există niciun titlu <h1>.');
  if (hs.some((h, i) => i && h - hs[i - 1] > 1)) add('heading-skip', 'minor', 'Ierarhie de titluri cu salturi (de exemplu h2 urmat de h4).');
  if (/<(video|audio)\b[^>]*\bautoplay\b/i.test(noScript)) add('autoplay', 'important', 'Media care pornește singură.');
  if (/<video\b/i.test(noScript) && !/<track\b/i.test(noScript)) add('captions', 'minor', 'Video fără <track> pentru subtitrări.');
  const w = { important: 10, minor: 3 }; const score = Math.max(0, 100 - f.reduce((n, x) => n + (w[x.sev] || 0) * Math.min(3, Math.max(1, Math.ceil(x.count / 3))), 0));
  return { findings: f, score, limits: 'Verificare statică: nu execută JavaScript și nu vede conținutul generat dinamic. Completează cu un test manual cu cititor de ecran și tastatură.' };
}
