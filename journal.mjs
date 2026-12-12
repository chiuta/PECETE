// SPDX-License-Identifier: Apache-2.0
// Jurnal de audit (JSON pe linii, fără secrete) și notificări (desktop, ntfy, webhook).
import { appendFileSync, readFileSync, statSync, renameSync, mkdirSync } from 'node:fs';
import { dirname } from 'node:path';
import { spawn } from 'node:child_process';
import { secure } from './secure.mjs';
const SECRET = /pass|secret|token|key|jks|json|b64/i;
export class Journal {
  constructor(path) { this.path = path; }
  add(type, data = {}) {
    try {
      mkdirSync(dirname(this.path), { recursive: true });
      try { if (statSync(this.path).size > 5e6) renameSync(this.path, this.path + '.1'); } catch {}
      const safe = Object.fromEntries(Object.entries(data).filter(([k]) => !SECRET.test(k)).map(([k, v]) => [k, typeof v === 'string' ? v.slice(0, 300) : v]));
      appendFileSync(this.path, JSON.stringify({ t: new Date().toISOString(), type, ...safe }) + '\n'); secure(this.path);
    } catch {}
  }
  tail(n = 200) { try { return readFileSync(this.path, 'utf8').trim().split('\n').slice(-n).map((l) => JSON.parse(l)); } catch { return []; } }
  raw() { try { return readFileSync(this.path, 'utf8'); } catch { return ''; } }
}
/** cfg: {desktop:bool, ntfy:{url,topic}|null}. Nu aruncă niciodată. */
export async function notify(cfg, title, message) {
  const res = { desktop: false, ntfy: false };
  try {
    if (cfg?.desktop) {
      const [c, ...a] = process.platform === 'darwin' ? ['osascript', '-e', `display notification ${JSON.stringify(message)} with title ${JSON.stringify(title)}`]
        : process.platform === 'win32' ? ['powershell', '-NoProfile', '-Command', `[reflection.assembly]::loadwithpartialname('System.Windows.Forms')|Out-Null;$n=New-Object System.Windows.Forms.NotifyIcon;$n.Icon=[System.Drawing.SystemIcons]::Information;$n.Visible=$true;$n.ShowBalloonTip(8000,'${title.replace(/'/g, '')}','${message.replace(/'/g, '')}',[System.Windows.Forms.ToolTipIcon]::Warning)`]
        : ['notify-send', title, message];
      spawn(c, a, { stdio: 'ignore', detached: true }).on('error', () => {}).unref(); res.desktop = true;
    }
  } catch {}
  try {
    if (cfg?.ntfy?.url && cfg?.ntfy?.topic && /^https?:\/\//.test(cfg.ntfy.url) && /^[\w-]{1,64}$/.test(cfg.ntfy.topic)) {
      const r = await fetch(`${cfg.ntfy.url.replace(/\/$/, '')}/${cfg.ntfy.topic}`, { method: 'POST', body: message, headers: { Title: title.replace(/[^\x20-\x7E]/g, '?'), Priority: 'high' }, signal: AbortSignal.timeout(8000) });
      res.ntfy = r.ok;
    }
  } catch {}
  return res;
}
