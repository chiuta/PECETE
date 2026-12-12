import assert from 'node:assert'; import { scoop, homebrew, aur, obtainium, altstore, coverage, CHANNELS } from '../channels.mjs';
const A = { repo: 'chiuta/BRAZDA', tag: 'v1.2.0', desc: 'Decodare Voyager', license: 'Apache-2.0', date: '2026-12-12', sums: { 'brazda-win-x64.zip': 'a'.repeat(64), 'brazda-macos.dmg': 'b'.repeat(64), 'brazda-linux-x86_64.tar.gz': 'c'.repeat(64) },
  assets: ['brazda-win-x64.zip', 'brazda-macos.dmg', 'brazda-linux-x86_64.tar.gz', 'brazda.apk', 'brazda.ipa', 'SHA256SUMS', 'SHA256SUMS.sig'].map((n) => ({ name: n, url: `https://github.com/chiuta/BRAZDA/releases/download/v1.2.0/${n}`, size: 100 })) };
const s = scoop(A); const sj = JSON.parse(s.content); assert.equal(sj.version, '1.2.0'); assert.equal(sj.architecture['64bit'].hash, 'a'.repeat(64)); assert.equal(s.file, 'bucket/brazda.json'); assert.ok(sj.autoupdate.architecture['64bit'].url.includes('$version'));
const h = homebrew(A); assert.ok(h.content.includes('sha256 "' + 'b'.repeat(64)) && h.content.includes('#{version}')); assert.ok(h.warn);
const au = aur(A); assert.ok(au.content.includes("sha256sums=('" + 'c'.repeat(64)) && au.content.includes('${pkgver}'));
const ob = obtainium([A, { ...A, repo: 'x/y', assets: [] }]); assert.equal(ob.count, 1); assert.equal(JSON.parse(ob.content).apps[0].url, 'https://github.com/chiuta/BRAZDA');
const al = altstore([A]); assert.equal(JSON.parse(al.content).apps[0].versions[0].version, '1.2.0');
const noHash = scoop({ ...A, sums: {} }); assert.ok(noHash.missingHash);
const cv = coverage([A, { repo: 'x/solo', tag: '', assets: [] }]); assert.ok(cv[0].independent >= 4); assert.equal(cv[0].risk, 'acoperit'); assert.equal(cv[1].risk, 'doar magazine');
assert.ok(CHANNELS.length >= 8); console.log('channels: OK');
