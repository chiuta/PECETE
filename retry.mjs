// SPDX-License-Identifier: Apache-2.0
// Clasifică un eșec de workflow: reîncercăm doar ce arată a problemă trecătoare (rețea, limită, indisponibilitate).
const NET = [/ECONNRESET/i, /ETIMEDOUT/i, /EAI_AGAIN/i, /ENOTFOUND/i, /socket hang up/i, /TLS handshake timeout/i, /Could not resolve host/i, /Connection (timed out|reset|refused)/i, /\b50[234]\b.{0,30}(Bad Gateway|Service Unavailable|Gateway Time-?out)/i, /Bad Gateway|Service Unavailable|Gateway Time-?out/i, /Unable to (download|connect)/i, /network (error|is unreachable)/i, /The operation was canceled/i, /Received request to deprovision/i, /runner.*(lost communication|shutdown)/i];
const RATE = [/rate limit/i, /\b429\b/, /too many requests/i, /secondary rate/i, /abuse detection/i];
const CODE = [/error: (could not compile|aborting due to)/i, /compilation (failed|error)/i, /FAILURE: Build failed/i, /BUILD FAILED/i, /SyntaxError|TypeError|ReferenceError/, /npm ERR! (code E(?!AI_AGAIN|CONNRESET|TIMEDOUT))/, /test(s)? failed/i, /\bnot found: .*(keystore|secret)/i, /Bad credentials|Invalid (signature|credentials)|401|403|unauthori[sz]ed|forbidden/i, /missing secret|secret .* (is )?(not set|empty)/i, /Process completed with exit code (?!1\b)\d+/];
export function classifyFailure(log) {
  const s = String(log || '').slice(-60000);
  if (!s.trim()) return { kind: 'unknown', retryable: false, reason: 'jurnal gol: nu pot spune dacă e trecător' };
  const code = CODE.find((r) => r.test(s)); if (code) return { kind: 'code', retryable: false, reason: 'pare eroare reală (cod, credențiale sau configurare): ' + (code.exec(s)?.[0] || '').slice(0, 80) };
  const rate = RATE.find((r) => r.test(s)); if (rate) return { kind: 'rate', retryable: true, reason: 'limită de cereri: ' + (rate.exec(s)?.[0] || '') };
  const net = NET.find((r) => r.test(s)); if (net) return { kind: 'network', retryable: true, reason: 'problemă de rețea sau de infrastructură: ' + (net.exec(s)?.[0] || '').slice(0, 80) };
  return { kind: 'unknown', retryable: false, reason: 'cauză neclară: citește jurnalul workflow-ului' };
}
/** Memorie de reîncercări, ca să nu repornim la nesfârșit. */
export function canRetry(tries, key, { max = 2, now = Date.now(), minGapMs = 10 * 60 * 1000 } = {}) {
  const t = tries[key] || { n: 0, at: 0 };
  if (t.n >= max) return { ok: false, why: `s-au făcut deja ${t.n} reîncercări` };
  if (now - t.at < minGapMs) return { ok: false, why: 'ultima reîncercare e prea recentă' };
  return { ok: true };
}
