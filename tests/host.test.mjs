// SPDX-License-Identifier: Apache-2.0
// Gazda acceptată de interfață: doar localhost, plus (opțional, în Codespaces) adresa portului redirecționat propriu.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { request } from 'node:http';
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

function start(env) {
  return new Promise((resolve, reject) => {
    const p = spawn(process.execPath, ['pecete.mjs', 'gui', '--no-open', '--port', '0'], { env: { ...process.env, PECETE_HOME: mkdtempSync(join(tmpdir(), 'pec-')), ...env } });
    let buf = ''; p.stdout.on('data', (d) => { buf += d; const m = buf.match(/127\.0\.0\.1:(\d+)\/\?k=([0-9a-f]+)/); if (m) resolve({ p, port: Number(m[1]), k: m[2] }); });
    p.on('error', reject); setTimeout(() => reject(new Error('timeout')), 8000);
  });
}
const get = (port, host, path = '/') => new Promise((resolve, reject) => { const r = request({ host: '127.0.0.1', port, path, headers: { host } }, (res) => { res.resume(); resolve(res.statusCode); }); r.on('error', reject); r.end(); });

test('fără Codespaces: doar localhost', async () => {
  const { p, port } = await start({ CODESPACE_NAME: '', GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN: '' });
  try { assert.equal(await get(port, 'evil.example.com'), 403); assert.equal(await get(port, `demo-${port}.app.github.dev`), 403); assert.equal(await get(port, `127.0.0.1:${port}`), 403 /* localhost, dar fără cheie/cookie */); } finally { p.kill(); }
});
test('în Codespaces: doar propria adresă redirecționată e acceptată', async () => {
  const { p, port, k } = await start({ CODESPACE_NAME: 'demo-cs', GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN: 'app.github.dev' });
  try {
    assert.equal(await get(port, `demo-cs-${port}.app.github.dev`, `/?k=${k}`), 302); // gazda proprie + cheia de lansare: acceptat
    assert.equal(await get(port, `demo-cs-${port}.app.github.dev`), 403); // fără cookie de sesiune: refuzat
    assert.equal(await get(port, 'other-' + port + '.app.github.dev'), 403);
    assert.equal(await get(port, 'evil.example.com'), 403);
  } finally { p.kill(); }
});
