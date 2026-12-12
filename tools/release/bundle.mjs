#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// Construiește pachetele portabile PECETE (kit + runtime Node.js inclus) pentru Windows, macOS și Linux, plus SHA256SUMS.
// Folosire: node tools/release/bundle.mjs --version 1.0.0 [--out dist] [--node v24.x.y] [--local-node /cale/spre/node]
//   --local-node: folosește un executabil Node local pentru TOATE țintele (doar pentru probă, pachetele rezultate nu sunt portabile).
import { mkdirSync, rmSync, cpSync, writeFileSync, readFileSync, readdirSync, chmodSync, existsSync, statSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..', '..');
const argv = process.argv.slice(2), opt = (n, d) => (argv.includes(n) ? argv[argv.indexOf(n) + 1] : d);
const version = opt('--version'); if (!/^\d+\.\d+\.\d+$/.test(version || '')) throw new Error('Dă --version X.Y.Z');
const out = resolve(opt('--out', 'dist')), local = opt('--local-node');
const TARGETS = [ // [nume, platformă Node, arhivă, binar în arhivă]
  ['windows-x64', 'win-x64', 'zip', 'node.exe'], ['windows-arm64', 'win-arm64', 'zip', 'node.exe'],
  ['macos-arm64', 'darwin-arm64', 'tar.gz', 'bin/node'], ['macos-x64', 'darwin-x64', 'tar.gz', 'bin/node'],
  ['linux-x64', 'linux-x64', 'tar.xz', 'bin/node'], ['linux-arm64', 'linux-arm64', 'tar.xz', 'bin/node'],
];
const EXCLUDE = new Set(['.git', 'dist', 'node_modules', 'film', 'shots']); // media site-ului nu intră în pachete
const sha = (p) => createHash('sha256').update(readFileSync(p)).digest('hex');
const run = (c, a, o = {}) => execFileSync(c, a, { stdio: ['ignore', 'inherit', 'inherit'], ...o });

async function nodeVersion() {
  if (opt('--node')) return opt('--node');
  const idx = await (await fetch('https://nodejs.org/dist/index.json')).json();
  // cel mai recent Node.js STABIL: index.json conține și versiuni alpha/nightly (v27.0.0-alpha…), care nu au arhive pe toate platformele
  const stable = idx.map((x) => x.version).filter((v) => /^v\d+\.\d+\.\d+$/.test(v));
  const v = stable[0];
  if (!v || Number(v.slice(1).split('.')[0]) < 24) throw new Error(`Nu găsesc un Node.js stabil >= 24 (primul: ${v})`);
  return v;
}
async function fetchNode(nv, plat, ext, binInArchive, tmp) {
  const name = `node-${nv}-${plat}`, file = `${name}.${ext}`, base = `https://nodejs.org/dist/${nv}/`;
  const sums = await (await fetch(base + 'SHASUMS256.txt')).text();
  const line = sums.split('\n').find((l) => l.endsWith('  ' + file)); if (!line) throw new Error('Nu găsesc suma pentru ' + file);
  const buf = Buffer.from(await (await fetch(base + file)).arrayBuffer()), want = line.split(/\s+/)[0];
  if (createHash('sha256').update(buf).digest('hex') !== want) throw new Error('Sumă SHA-256 nepotrivită pentru ' + file);
  const arch = join(tmp, file); writeFileSync(arch, buf);
  const dest = join(tmp, name); mkdirSync(dest, { recursive: true });
  if (ext === 'zip') run('unzip', ['-q', '-o', arch, `${name}/${binInArchive}`, '-d', tmp]); else run('tar', ['-xf', arch, '-C', tmp, `${name}/${binInArchive}`]);
  return join(dest, binInArchive);
}
function copyKit(dest) { // copiere recursivă proprie: --out poate fi chiar în depozit (dist/), iar cpSync refuză să copieze un dosar în el însuși
  const walk = (from, to) => {
    mkdirSync(to, { recursive: true });
    for (const e of readdirSync(from, { withFileTypes: true })) {
      if (EXCLUDE.has(e.name) || e.isSymbolicLink()) continue;
      const a = join(from, e.name), b = join(to, e.name);
      if (e.isDirectory()) walk(a, b); else cpSync(a, b);
    }
  };
  walk(root, dest);
}

mkdirSync(out, { recursive: true });
const tmp = join(out, '.tmp'); rmSync(tmp, { recursive: true, force: true }); mkdirSync(tmp, { recursive: true });
const nv = local ? 'local' : await nodeVersion();
const results = [];
for (const [name, plat, ext, bin] of TARGETS) {
  const top = `PECETE-${version}-${name}`, stage = join(tmp, 'stage', top);
  rmSync(stage, { recursive: true, force: true }); mkdirSync(stage, { recursive: true });
  copyKit(stage);
  const nodeDir = join(stage, 'node'); mkdirSync(nodeDir, { recursive: true });
  const isWin = name.startsWith('windows'), src = local ? local : await fetchNode(nv, plat, ext, bin, tmp);
  cpSync(src, join(nodeDir, isWin ? 'node.exe' : 'node')); if (!isWin) chmodSync(join(nodeDir, 'node'), 0o755);
  if (isWin) writeFileSync(join(stage, 'PECETE.bat'), '@echo off\r\ncd /d "%~dp0"\r\n"%~dp0node\\node.exe" pecete.mjs gui\r\n');
  else {
    const sh = '#!/bin/sh\ncd "$(dirname "$0")" && exec ./node/node pecete.mjs gui\n';
    writeFileSync(join(stage, 'PECETE.sh'), sh, { mode: 0o755 });
    if (name.startsWith('macos')) writeFileSync(join(stage, 'PECETE.command'), sh, { mode: 0o755 });
  }
  writeFileSync(join(stage, 'RUNTIME.txt'), `Runtime inclus: Node.js ${nv} (${plat}), descărcat de pe nodejs.org și verificat cu SHA-256 din SHASUMS256.txt.\nPECETE ${version}\n`);
  run('node', ['pecete.mjs', 'manifest'], { cwd: stage }); // manifest propriu pachetului
  const archive = isWin ? `${top}.zip` : `${top}.tar.gz`;
  rmSync(join(out, archive), { force: true });
  if (isWin) run('zip', ['-q', '-r', '-X', join(out, archive), top], { cwd: join(tmp, 'stage') }); else run('tar', ['-czf', join(out, archive), '-C', join(tmp, 'stage'), top]);
  results.push(archive);
}
// sursa (arhiva kitului, fără runtime) – folosită și pe Android/Termux, iOS prin Codespaces, sau oriunde ai deja Node 24+
const srcTop = `PECETE-${version}-source`, sstage = join(tmp, 'stage', srcTop); rmSync(sstage, { recursive: true, force: true }); copyKit(sstage);
run('zip', ['-q', '-r', '-X', join(out, `${srcTop}.zip`), srcTop], { cwd: join(tmp, 'stage') }); results.push(`${srcTop}.zip`);
writeFileSync(join(out, 'SHA256SUMS'), results.sort().map((f) => `${sha(join(out, f))}  ${f}`).join('\n') + '\n');
rmSync(tmp, { recursive: true, force: true });
console.log(`Gata: ${results.length} arhive în ${out} (Node: ${nv})`);
for (const f of results) console.log(' ', f, Math.round(statSync(join(out, f)).size / 1024) + ' KB');
