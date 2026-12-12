// SPDX-License-Identifier: Apache-2.0
// Restrânge accesul la un fișier secret: chmod 600 pe Linux/macOS, icacls pe Windows (ACL).
import { chmodSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
export function secure(p) {
  try { chmodSync(p, 0o600); } catch {}
  if (process.platform === 'win32' && process.env.USERNAME) {
    try { spawnSync('icacls', [p, '/inheritance:r', '/grant:r', `${process.env.USERNAME}:F`], { stdio: 'ignore', timeout: 10000 }); } catch {}
  }
}
