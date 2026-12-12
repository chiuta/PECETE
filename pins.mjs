// SPDX-License-Identifier: Apache-2.0
// Fixează acțiunile GitHub pe SHA-ul complet al commitului (un tag se poate muta; un SHA nu).
const USES = /^(\s*(?:-\s+)?uses:\s*)([A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_./-]+)?)@([A-Za-z0-9_.\/-]+)\s*(#.*)?$/;
/** gh(args) -> {code,out}. Returnează {content, pinned[], failed[]}. */
export async function pinWorkflow(content, gh, cache = new Map()) {
  const pinned = [], failed = [];
  const out = [];
  for (const line of String(content).split('\n')) {
    const m = USES.exec(line);
    if (!m || /^[0-9a-f]{40}$/.test(m[3])) { out.push(line); continue; }
    const [, pre, action, ref] = m; const [o, r] = action.split('/');
    const key = `${o}/${r}@${ref}`;
    if (!cache.has(key)) { const x = await gh(['api', `repos/${o}/${r}/commits/${ref}`, '-q', '.sha']); cache.set(key, x.code === 0 && /^[0-9a-f]{40}$/.test(x.out.trim()) ? x.out.trim() : null); }
    const sha = cache.get(key);
    if (sha) { out.push(`${pre}${action}@${sha} # ${ref}`); pinned.push(`${action}@${ref}`); }
    else { out.push(line); failed.push(`${action}@${ref}`); }
  }
  return { content: out.join('\n'), pinned, failed };
}
export const DEPENDABOT = `# Generat de PECETE: actualizează săptămânal acțiunile fixate pe SHA, ca să primești corecturile fără să le urmărești manual.
version: 2
updates:
  - package-ecosystem: github-actions
    directory: /
    schedule:
      interval: weekly
`;
