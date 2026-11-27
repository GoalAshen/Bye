#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AgePreset { Child5to9, Teen10to17 }

#[derive(Clone, Debug, PartialEq)]
pub enum ParentEvent { ScreenTimeHit, BlockedAccess(String), TamperAttempt }

pub trait Notifier { fn notify_parent(&self, ev: &ParentEvent); }

#[derive(Debug, Clone)]
pub struct ParentalPolicy {
    pub preset: AgePreset,
    pub daily_limit_mins: u32,
    pub blocked_categories: Vec<String>,
    pub blocked_apps: Vec<String>,
    pub blocked_sites: Vec<String>,
}

impl ParentalPolicy {
    pub fn from_preset(p: AgePreset) -> Self {
        let (mins, cats): (u32, &[&str]) = match p {
            AgePreset::Child5to9 => (90, &["adult", "gambling", "violence", "social", "chat"]),
            AgePreset::Teen10to17 => (180, &["adult", "gambling", "violence"]),
        };
        Self { preset: p, daily_limit_mins: mins,
            blocked_categories: cats.iter().map(|s| s.to_string()).collect(),
            blocked_apps: vec![], blocked_sites: vec![] }
    }
    /// Adult category can never be removed.
    pub fn unblock_category(&mut self, c: &str) -> bool {
        if c == "adult" { return false; }
        self.blocked_categories.retain(|x| x != c); true
    }
    pub fn is_blocked(&self, app: Option<&str>, site: Option<&str>, category: Option<&str>) -> bool {
        app.map_or(false, |a| self.blocked_apps.iter().any(|x| x == a))
            || site.map_or(false, |s| self.blocked_sites.iter().any(|x| s.ends_with(x.as_str())))
            || category.map_or(false, |c| self.blocked_categories.iter().any(|x| x == c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets() {
        let mut p = ParentalPolicy::from_preset(AgePreset::Child5to9);
        assert!(p.is_blocked(None, None, Some("adult")));
        assert!(!p.unblock_category("adult"));
        p.blocked_sites.push("badsite.com".into());
        assert!(p.is_blocked(None, Some("www.badsite.com"), None));
    }
}
