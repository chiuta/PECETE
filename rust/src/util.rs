// SPDX-License-Identifier: Apache-2.0
//! Utilitare comune: erori, octeți aleatorii, drepturi de fișier, date calendaristice.
use std::fmt;
use std::path::{Path, PathBuf};

/// Eroare cu mesaj în română, afișabil direct utilizatorului.
#[derive(Debug, Clone)]
pub struct Eroare(pub String);
impl fmt::Display for Eroare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Eroare {}
pub type R<T> = Result<T, Eroare>;
pub fn err<T>(m: impl Into<String>) -> R<T> {
    Result::Err(Eroare(m.into()))
}
impl From<std::io::Error> for Eroare {
    fn from(e: std::io::Error) -> Self {
        Eroare(e.to_string())
    }
}
impl From<serde_json::Error> for Eroare {
    fn from(e: serde_json::Error) -> Self {
        Eroare(format!("JSON invalid: {e}"))
    }
}

pub fn rand_bytes<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("sursa de numere aleatorii a sistemului nu răspunde");
    b
}
pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
pub fn rand_hex<const N: usize>() -> String {
    hex(&rand_bytes::<N>())
}

/// Numere aleatorii uniforme în `0..n` (fără părtinire de modulo).
pub fn rand_below(n: usize) -> usize {
    let n = n as u64;
    let lim = u64::MAX - (u64::MAX % n);
    loop {
        let v = u64::from_le_bytes(rand_bytes::<8>());
        if v < lim {
            return (v % n) as usize;
        }
    }
}

/// Egalitate în timp constant pentru jetoane.
pub fn safe_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// Restrânge accesul la un fișier secret: 0600 pe Unix, icacls pe Windows.
pub fn secure(p: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o600));
    }
    #[cfg(windows)]
    {
        if let Ok(u) = std::env::var("USERNAME") {
            let _ = std::process::Command::new("icacls")
                .arg(p)
                .args(["/inheritance:r", "/grant:r"])
                .arg(format!("{u}:F"))
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status();
        }
    }
}

/// Scriere atomică: fișier temporar cu nume aleatoriu în același dosar (creat direct cu drepturi 0600 pentru secrete),
/// `sync_all`, apoi redenumire. Pentru secrete, eșecul restrângerii drepturilor este eroare.
pub fn write_atomic(p: &Path, data: &[u8], secret: bool) -> R<()> {
    use std::io::Write;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut t = p.as_os_str().to_owned();
    t.push(format!(".{}.tmp", rand_hex::<6>()));
    let t = PathBuf::from(t);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        if secret {
            o.mode(0o600);
        }
    }
    let res = (|| -> R<()> {
        let mut f = o.open(&t)?;
        f.write_all(data)?;
        f.sync_all()?;
        drop(f);
        if secret {
            secure(&t);
        }
        std::fs::rename(&t, p)?;
        Ok(())
    })();
    if res.is_err() {
        let _ = std::fs::remove_file(&t);
    }
    res
}

pub fn home() -> PathBuf {
    if let Some(h) = std::env::var_os("PECETE_HOME") {
        return PathBuf::from(h);
    }
    let base = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(".pecete")
}

// ---------- date calendaristice (AAAA-LL-ZZ), fără fus orar ----------
pub const DAY_MS: i64 = 86_400_000;
pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
pub fn iso_ms(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .unwrap_or_default()
}
pub fn parse_iso_ms(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.timestamp_millis())
}
pub fn iso_day(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}
pub fn day_num(s: &str) -> Option<i64> {
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .map(|d| {
            d.signed_duration_since(chrono::NaiveDate::from_ymd_opt(1970, 1, 1).unwrap())
                .num_days()
        })
}
pub fn add_days(s: &str, n: i64) -> String {
    match day_num(s) {
        Some(d) => iso_day((d + n) * DAY_MS),
        None => s.to_string(),
    }
}
/// 0 = duminică … 6 = sâmbătă, ca în JavaScript.
pub fn dow(s: &str) -> u32 {
    use chrono::Datelike;
    chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
        .map(|d| d.weekday().num_days_from_sunday())
        .unwrap_or(0)
}
pub fn week_key(s: &str) -> String {
    let d = (dow(s) + 6) % 7;
    add_days(s, -(d as i64))
}
pub fn default_tz() -> String {
    iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".into())
}
/// Ziua calendaristică în fusul orar ales: „luni–joi” se socotește local, nu în UTC.
pub fn local_day(ms: i64, tz: &str) -> String {
    use chrono::TimeZone;
    match tz.parse::<chrono_tz::Tz>() {
        Ok(z) => z
            .timestamp_millis_opt(ms)
            .single()
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_else(|| iso_day(ms)),
        Err(_) => iso_day(ms),
    }
}
