// SPDX-License-Identifier: Apache-2.0
// Build incremental: ține minte ultimul commit semnat pentru fiecare aplicație și spune ce s-a schimbat.
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname } from 'node:path';
export class BuildCache {
  constructor(path) { this.path = path; this.d = {}; try { this.d = JSON.parse(readFileSync(path, 'utf8')); } catch {} }
  save() { mkdirSync(dirname(this.path), { recursive: true }); writeFileSync(this.path, JSON.stringify(this.d, null, 1)); }
  get(repo) { return this.d[repo] || null; }
  mark(repo, sha, extra = {}, now = Date.now()) { if (!/^[0-9a-f]{7,64}$/.test(sha || '')) throw new Error('SHA invalid'); this.d[repo] = { sha, at: new Date(now).toISOString(), ...extra }; this.save(); }
  forget(repo) { delete this.d[repo]; this.save(); }
  /** heads: { repo: sha|null }, opts.force: ignoră memoria. */
  plan(heads, { force = false, settingsHash = '' } = {}) {
    return Object.entries(heads).map(([repo, sha]) => {
      const prev = this.get(repo);
      if (!sha) return { repo, changed: true, reason: 'nu am putut citi commitul curent: se tratează ca schimbat', sha: null };
      if (force) return { repo, changed: true, reason: 'forțat', sha };
      if (!prev) return { repo, changed: true, reason: 'nesemnată încă', sha };
      if (prev.sha !== sha) return { repo, changed: true, reason: `cod nou față de ${prev.sha.slice(0, 7)} (${(prev.at || '').slice(0, 10)})`, sha };
      if (settingsHash && prev.settings && prev.settings !== settingsHash) return { repo, changed: true, reason: 'setările de semnare s-au schimbat', sha };
      return { repo, changed: false, reason: `neschimbată din ${(prev.at || '').slice(0, 10)}`, sha };
    });
  }
}
