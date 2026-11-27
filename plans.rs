#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Plan { Free, Lite, Pro, Max }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feature {
    ControlDevice, BasicParenting, HardBlocker, UrgeBlocker, BasicAnimations,
    EntertainingLiveLimited, EntertainingLiveFull, SkinChoose,
    LiveWidgets, FullParenting, UnlimitedSkins,
}

impl Feature {
    /// Lowest plan that includes the feature.
    pub fn min_plan(self) -> Plan {
        use Feature::*;
        match self {
            ControlDevice | BasicParenting | HardBlocker | UrgeBlocker
            | BasicAnimations | EntertainingLiveLimited => Plan::Free,
            EntertainingLiveFull | SkinChoose => Plan::Lite,
            LiveWidgets | FullParenting => Plan::Pro,
            UnlimitedSkins => Plan::Max,
        }
    }
}

impl Plan {
    pub fn has(self, f: Feature) -> bool { self >= f.min_plan() }

    /// Number of Buddy skins unlocked (None = all).
    pub fn skin_slots(self) -> Option<u32> {
        match self { Plan::Free => Some(1), Plan::Lite => Some(5), Plan::Pro => Some(15), Plan::Max => None }
    }
}

/// Launch pricing in USD cents. Yearly = 10 months (2 months free).
#[derive(Clone, Copy, Debug)]
pub struct Price { pub monthly_cents: u32, pub yearly_cents: u32 }

pub fn price(plan: Plan) -> Option<Price> {
    match plan {
        Plan::Free => None,
        Plan::Lite => Some(Price { monthly_cents: 299, yearly_cents: 2990 }),
        Plan::Pro => Some(Price { monthly_cents: 599, yearly_cents: 5990 }),
        Plan::Max => Some(Price { monthly_cents: 1199, yearly_cents: 11990 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tiers_are_cumulative() {
        assert!(Plan::Free.has(Feature::HardBlocker));
        assert!(!Plan::Free.has(Feature::SkinChoose));
        assert!(Plan::Lite.has(Feature::EntertainingLiveFull));
        assert!(!Plan::Lite.has(Feature::FullParenting));
        assert!(Plan::Pro.has(Feature::LiveWidgets));
        assert!(!Plan::Pro.has(Feature::UnlimitedSkins));
        assert!(Plan::Max.has(Feature::UnlimitedSkins));
    }
}
