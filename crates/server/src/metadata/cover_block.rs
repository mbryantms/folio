//! Process-wide memo of provider cover hosts that answer with a bot
//! challenge instead of image bytes.
//!
//! GCD's image CDN (`files1.comics.org`) has at times answered every
//! non-browser request with a Cloudflare managed challenge (`403` +
//! `cf-mitigated: challenge`), which only a browser running Cloudflare's
//! script can pass — Folio does **not** attempt that. Without a memo,
//! every candidate cover hash, every "Apply cover" and every variant
//! download would re-hit the CDN, wait for the 403 and log it.
//!
//! The first challenged response for a host marks it blocked for
//! [`BLOCK_TTL`]; until then [`blocked_host`] short-circuits every cover
//! fetch to that host (no network, no retry) and the caller degrades:
//! the phash matcher treats the candidate as cover-less, the apply
//! records `cover_skipped_reason = "cover_unavailable: …"`, and variant
//! rows keep their `source_url` without local bytes. The memo expires so
//! a host that lifts its challenge is picked up again without a restart.
//! Exactly one `info` line is logged per host per window.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// How long a challenged host stays blocked before the next real probe.
pub const BLOCK_TTL: Duration = Duration::from_secs(3600);

fn memo() -> &'static Mutex<HashMap<String, Instant>> {
    static MEMO: std::sync::OnceLock<Mutex<HashMap<String, Instant>>> = std::sync::OnceLock::new();
    MEMO.get_or_init(|| Mutex::new(HashMap::new()))
}

/// GCD's image host. API v2 signs its cover URLs
/// (`…/888998.jpg?verify=<time>-<token>`); the signature is short-lived and
/// different on every response.
const GCD_COVER_HOST: &str = "files1.comics.org";

/// The lasting form of a cover URL, for anything that is stored or used as
/// a key: GCD's `verify` signature is dropped, every other URL is returned
/// unchanged. Fetch with the URL as received, remember this one.
pub fn stable_url(url: &str) -> std::borrow::Cow<'_, str> {
    if !url.contains("verify=") {
        return url.into();
    }
    match url::Url::parse(url) {
        Ok(mut u) if u.host_str() == Some(GCD_COVER_HOST) => {
            u.set_query(None);
            String::from(u).into()
        }
        _ => url.into(),
    }
}

/// How long GCD's cover signature is trusted to be valid. GCD doesn't
/// publish the lifetime its CDN enforces.
const SIGNATURE_FRESH_SECS: i64 = 600;

/// Seconds since a GCD cover URL was signed (`verify=<unix time>-<token>`).
fn signature_age_secs(url: &str) -> Option<i64> {
    let (_, rest) = url.split_once("verify=")?;
    let signed_at: i64 = rest.split(['-', '%']).next()?.parse().ok()?;
    Some(chrono::Utc::now().timestamp() - signed_at)
}

/// Memo key of a URL: its host, with a signed GCD URL apart from an
/// unsigned one, since the CDN may let the first through and not the other.
fn memo_key(url: &str) -> Option<(String, String)> {
    let host = url::Url::parse(url).ok()?.host_str()?.to_ascii_lowercase();
    let key = if host == GCD_COVER_HOST && url.contains("verify=") {
        format!("{host}#signed")
    } else {
        host.clone()
    };
    Some((host, key))
}

/// `Some(host)` when `url`'s host is currently known to challenge
/// non-browser requests.
pub fn blocked_host(url: &str) -> Option<String> {
    let (host, key) = memo_key(url)?;
    let mut map = memo().lock().unwrap_or_else(|e| e.into_inner());
    match map.get(&key) {
        Some(since) if since.elapsed() < BLOCK_TTL => Some(host),
        Some(_) => {
            map.remove(&key);
            None
        }
        None => None,
    }
}

/// Record that `url`'s host answered with a challenge. Logs once per window
/// (the first caller to mark it); concurrent fetches that were already
/// in flight just refresh nothing.
pub fn note_blocked(url: &str) {
    if signature_age_secs(url).is_some_and(|age| age > SIGNATURE_FRESH_SECS) {
        // The signature probably ran out; that says nothing about a fresh one.
        return;
    }
    let Some((host, key)) = memo_key(url) else {
        return;
    };
    let mut map = memo().lock().unwrap_or_else(|e| e.into_inner());
    let fresh = map
        .get(&key)
        .is_none_or(|since| since.elapsed() >= BLOCK_TTL);
    if fresh {
        map.insert(key, Instant::now());
        drop(map);
        tracing::info!(
            host = %host,
            ttl_secs = BLOCK_TTL.as_secs(),
            "cover host answered with a bot challenge; skipping cover downloads from it until the memo expires"
        );
    }
}

/// Test hook: forget every blocked host.
pub fn clear() {
    memo().lock().unwrap_or_else(|e| e.into_inner()).clear();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memo_blocks_by_host_case_insensitively() {
        note_blocked("https://Blocked-Test.Example/a.jpg");
        assert_eq!(
            blocked_host("https://blocked-test.example/img/1.jpg").as_deref(),
            Some("blocked-test.example")
        );
        assert!(blocked_host("https://other-host.example/img/1.jpg").is_none());
        assert!(blocked_host("not a url").is_none());
    }

    #[test]
    fn signed_gcd_covers_are_remembered_unsigned_and_blocked_apart() {
        let base = "https://files1.comics.org/img/gcd/covers_by_id/888/w400/888998.jpg";
        let signed = format!("{base}?verify=1798667586-1%2Fp1b%3D");
        assert_eq!(stable_url(&signed), base);
        assert_eq!(stable_url(base), base);
        // Another host's query string is part of the address.
        let other = "https://covers.example/1.jpg?verify=1";
        assert_eq!(stable_url(other), other);
        note_blocked(base);
        assert!(blocked_host(base).is_some());
        assert!(blocked_host(&signed).is_none());
        // Refused with an old signature: a fresh one may still work.
        note_blocked(&signed);
        assert!(blocked_host(&signed).is_none());
        let fresh = format!("{base}?verify={}-x", chrono::Utc::now().timestamp());
        note_blocked(&fresh);
        assert!(blocked_host(&signed).is_some());
    }
}
