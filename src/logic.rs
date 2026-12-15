//! Decisions, free of Windows calls so they can be unit tested.

/// What the icons' sharpness depends on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Displays {
    pub primary_dpi: u32,
    /// Scaling of every monitor, in Windows' order.
    pub all_dpi: Vec<u32>,
}

/// The displays the icons were last refreshed for; None means a refresh is due.
#[derive(Default)]
pub struct Tracker(Option<Displays>);

impl Tracker {
    pub fn refreshed(&mut self, now: Displays) { self.0 = Some(now); }
    pub fn invalidate(&mut self) { self.0 = None; }
    /// Notes displays seen in passing. A quick unplug and replug ends in the old state,
    /// but the taskbar was disturbed on the way, so any difference makes a refresh due.
    pub fn observe(&mut self, now: &Displays) {
        if self.0.as_ref() != Some(now) { self.invalidate(); }
    }
    pub fn due(&self) -> bool { self.0.is_none() }
}

/// What opening the program should offer.
#[derive(PartialEq, Eq, Debug)]
pub enum Offer { Install, Update, Start, Remove }

pub fn offer(installed: bool, same_file: bool, running: bool) -> Offer {
    match (installed, same_file, running) {
        (false, ..) => Offer::Install,
        (true, false, _) => Offer::Update,
        (true, true, false) => Offer::Start,
        (true, true, true) => Offer::Remove,
    }
}

/// Wait before retry number `failures` (1-based): 5 s doubling to 5 min.
pub fn retry_delay_ms(failures: u32) -> u32 {
    5_000u32.saturating_mul(1 << failures.saturating_sub(1).min(10)).min(300_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn laptop() -> Displays { Displays { primary_dpi: 120, all_dpi: vec![120] } }
    fn docked() -> Displays { Displays { primary_dpi: 96, all_dpi: vec![120, 96] } }

    #[test]
    fn refreshes_at_start_and_on_real_changes_only() {
        let mut t = Tracker::default();
        assert!(t.due());
        t.refreshed(docked());
        t.observe(&docked());
        assert!(!t.due());
        t.observe(&laptop());
        assert!(t.due());
    }

    #[test]
    fn quick_unplug_and_replug_still_refreshes() {
        let mut t = Tracker::default();
        t.refreshed(docked());
        t.observe(&laptop());
        t.observe(&docked());
        assert!(t.due());
    }

    #[test]
    fn rescaling_a_secondary_monitor_refreshes() {
        let mut t = Tracker::default();
        t.refreshed(docked());
        t.observe(&Displays { primary_dpi: 96, all_dpi: vec![144, 96] });
        assert!(t.due());
    }

    #[test]
    fn opening_the_program_offers_what_is_useful() {
        assert_eq!(offer(false, false, false), Offer::Install);
        assert_eq!(offer(true, false, true), Offer::Update);
        assert_eq!(offer(true, true, false), Offer::Start);
        assert_eq!(offer(true, true, true), Offer::Remove);
    }

    #[test]
    fn retry_backs_off_and_is_capped() {
        assert_eq!(retry_delay_ms(1), 5_000);
        assert_eq!(retry_delay_ms(2), 10_000);
        assert_eq!(retry_delay_ms(7), 300_000);
        assert_eq!(retry_delay_ms(u32::MAX), 300_000);
    }
}
