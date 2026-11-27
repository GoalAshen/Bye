use crate::plans::Plan;
use std::time::Duration;

/// Max trial: 11.9914 days.
pub const MAX_TRIAL_DAYS: f64 = 11.9914;

pub fn trial_len() -> Duration { Duration::from_secs_f64(MAX_TRIAL_DAYS * 86_400.0) }

/// Plan the user effectively has right now.
/// `subscribed`: paid plan, if any. `trial_start`/`now`: unix seconds.
pub fn effective_plan(subscribed: Option<Plan>, trial_start: Option<u64>, now: u64) -> Plan {
    if let Some(p) = subscribed { return p; }
    match trial_start {
        Some(t) if now.saturating_sub(t) < trial_len().as_secs() => Plan::Max,
        _ => Plan::Free,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trial_expires_to_free() {
        assert_eq!(effective_plan(None, Some(0), 1_000), Plan::Max);
        assert_eq!(effective_plan(None, Some(0), 1_036_057), Plan::Free);
        assert_eq!(effective_plan(Some(Plan::Lite), Some(0), 9_999_999), Plan::Lite);
        assert_eq!(effective_plan(None, None, 5), Plan::Free);
    }
}
