use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub const MAX_DAILY_LIMIT_MINS: u32 = 180; // hard ceiling: 3 hours

/// Daily screen limit. Once locked it can only change with a trusted-person unlock.
#[derive(Debug)]
pub struct ScreenLimit { limit_mins: u32, used_secs: u64, locked: bool }

#[derive(Debug, PartialEq)]
pub enum LimitError { Locked, TooHigh }

impl ScreenLimit {
    pub fn new() -> Self { Self { limit_mins: MAX_DAILY_LIMIT_MINS, used_secs: 0, locked: false } }
    /// Sets and locks the limit.
    pub fn set(&mut self, mins: u32) -> Result<(), LimitError> {
        if self.locked { return Err(LimitError::Locked); }
        if mins > MAX_DAILY_LIMIT_MINS { return Err(LimitError::TooHigh); }
        self.limit_mins = mins; self.locked = true; Ok(())
    }
    pub fn restore(limit_mins: u32, used_secs: u64, locked: bool) -> Self {
        Self { limit_mins: limit_mins.min(MAX_DAILY_LIMIT_MINS), used_secs, locked }
    }
    pub fn limit_mins(&self) -> u32 { self.limit_mins }
    pub fn used_secs(&self) -> u64 { self.used_secs }
    pub fn is_locked(&self) -> bool { self.locked }
    pub fn add_usage(&mut self, secs: u64) { self.used_secs += secs; }
    pub fn reset_day(&mut self) { self.used_secs = 0; }
    pub fn is_blocked(&self) -> bool { self.used_secs >= self.limit_mins as u64 * 60 }
    /// Unlock via trusted person; limit can be set again afterwards.
    pub fn unlock(&mut self, ok: bool) { if ok { self.locked = false; } }
}

/// Trusted-person unlock. A one-time code is shown only to the trusted contact
/// (sent by the cloud service). The device stores only a salted hash.
/// NOTE: DefaultHasher is a placeholder; swap for HMAC-SHA256 before release.
pub struct TrustedUnlock { salt: u64, code_hash: u64 }

fn h(salt: u64, code: &str) -> u64 { let mut s = DefaultHasher::new(); salt.hash(&mut s); code.hash(&mut s); s.finish() }

impl TrustedUnlock {
    pub fn new(salt: u64, code: &str) -> Self { Self { salt, code_hash: h(salt, code) } }
    pub fn from_parts(salt: u64, code_hash: u64) -> Self { Self { salt, code_hash } }
    pub fn parts(&self) -> (u64, u64) { (self.salt, self.code_hash) }
    pub fn verify(&self, attempt: &str) -> bool { h(self.salt, attempt) == self.code_hash }
}

/// Urge blocker: user must type a 100-word paragraph by hand. The paragraph is
/// fresh each time (AI-generated in production; local fallback below) so old
/// text can't be reused. The UI must reject paste events.
pub struct UrgeChallenge { text: String }

const WORDS: &[&str] = &["calm","river","focus","morning","window","gentle","pause","breathe","garden","steady",
 "choose","today","simple","quiet","strong","patient","light","walk","water","listen","kind","slow","open","clear",
 "mind","habit","small","step","build","rest","grow","still","bright","path","trust","learn","hope","present","home","time"];

impl UrgeChallenge {
    pub fn from_ai(text: &str) -> Option<Self> {
        let t = normalize(text);
        if t.split(' ').count() == 100 { Some(Self { text: t }) } else { None }
    }
    /// Offline fallback; `seed` should be time or random.
    pub fn fallback(seed: u64) -> Self {
        let mut x = seed | 1;
        let words: Vec<&str> = (0..100).map(|_| {
            x ^= x << 13; x ^= x >> 7; x ^= x << 17;
            WORDS[(x % WORDS.len() as u64) as usize]
        }).collect();
        Self { text: words.join(" ") }
    }
    pub fn text(&self) -> &str { &self.text }
    pub fn verify(&self, typed: &str) -> bool { normalize(typed) == self.text }
}

fn normalize(s: &str) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn limit_locks_and_caps() {
        let mut l = ScreenLimit::new();
        assert_eq!(l.set(300), Err(LimitError::TooHigh));
        assert!(l.set(120).is_ok());
        assert_eq!(l.set(60), Err(LimitError::Locked));
        l.add_usage(7200);
        assert!(l.is_blocked());
        l.unlock(true);
        assert!(l.set(60).is_ok());
    }
    #[test]
    fn urge_challenge() {
        let c = UrgeChallenge::fallback(42);
        assert_eq!(c.text().split(' ').count(), 100);
        let t = c.text().to_string();
        assert!(c.verify(&t));
        assert!(!c.verify("nope"));
        assert!(UrgeChallenge::from_ai("too short").is_none());
    }
    #[test]
    fn trusted_code() {
        let u = TrustedUnlock::new(7, "482913");
        assert!(u.verify("482913"));
        assert!(!u.verify("000000"));
    }
}
