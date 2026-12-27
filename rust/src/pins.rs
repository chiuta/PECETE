// SPDX-License-Identifier: Apache-2.0
//! Fixează acțiunile GitHub pe SHA-ul complet al commitului (un tag se poate muta; un SHA nu).
use fancy_regex::Regex;
use std::collections::HashMap;

pub const DEPENDABOT: &str = "# Generat de PECETE: actualizează săptămânal acțiunile fixate pe SHA, ca să primești corecturile fără să le urmărești manual.\nversion: 2\nupdates:\n  - package-ecosystem: github-actions\n    directory: /\n    schedule:\n      interval: weekly\n";

fn is_sha(s: &str) -> bool {
    s.len() == 40
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// `gh(args) -> (cod, ieșire)`. Întoarce (conținut, fixate, eșuate).
pub fn pin_workflow(
    content: &str,
    gh: &mut dyn FnMut(&[String]) -> (i32, String),
    cache: &mut HashMap<String, Option<String>>,
) -> (String, Vec<String>, Vec<String>) {
    let uses = Regex::new(r"^(\s*(?:-\s+)?uses:\s*)([A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(?:/[A-Za-z0-9_./-]+)?)@([A-Za-z0-9_./-]+)\s*(#.*)?$").unwrap();
    let (mut pinned, mut failed, mut out) = (vec![], vec![], vec![]);
    for line in content.split('\n') {
        let Some(m) = uses.captures(line).ok().flatten() else {
            out.push(line.to_string());
            continue;
        };
        let (pre, action, r) = (m[1].to_string(), m[2].to_string(), m[3].to_string());
        if is_sha(&r) {
            out.push(line.to_string());
            continue;
        }
        let mut parts = action.split('/');
        let (o, rp) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
        let key = format!("{o}/{rp}@{r}");
        if !cache.contains_key(&key) {
            let (code, o2) = gh(&[
                "api".into(),
                format!("repos/{o}/{rp}/commits/{r}"),
                "-q".into(),
                ".sha".into(),
            ]);
            cache.insert(
                key.clone(),
                if code == 0 && is_sha(o2.trim()) {
                    Some(o2.trim().to_string())
                } else {
                    None
                },
            );
        }
        match &cache[&key] {
            Some(sha) => {
                out.push(format!("{pre}{action}@{sha} # {r}"));
                pinned.push(format!("{action}@{r}"));
            }
            None => {
                out.push(line.to_string());
                failed.push(format!("{action}@{r}"));
            }
        }
    }
    (out.join("\n"), pinned, failed)
}
