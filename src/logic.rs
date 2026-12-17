//! Decisions, free of Windows calls so they can be unit tested.

/// Wait before refresh number `done + 1` after the last sign that the taskbar may be blurred.
/// The second pass is for monitors that are still waking up during the first. The late ones are for
/// the network, sound and battery icons, which can still be blurred after the first two.
pub fn next_pass_ms(done: u32) -> Option<u32> {
    match done {
        0 => Some(1_500),
        1 => Some(4_000),
        2 => Some(15_000),
        3 => Some(40_000),
        _ => None,
    }
}

/// WM_POWERBROADCAST: the system resumed, or a screen state notice says "on" (1).
pub fn is_wake(event: u32, screen_state: Option<u32>) -> bool {
    const RESUME_SUSPEND: u32 = 0x7;
    const RESUME_AUTOMATIC: u32 = 0x12;
    const SETTING_CHANGE: u32 = 0x8013;
    match event {
        RESUME_SUSPEND | RESUME_AUTOMATIC => true,
        SETTING_CHANGE => screen_state == Some(1),
        _ => false,
    }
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

    #[test]
    fn refreshes_early_and_late_then_rests() {
        let at: Vec<u32> = (0..).map_while(next_pass_ms).scan(0, |t, ms| { *t += ms; Some(*t) }).collect();
        assert_eq!(at, [1_500, 5_500, 20_500, 60_500]);
        assert_eq!(next_pass_ms(u32::MAX), None);
    }

    #[test]
    fn waking_is_recognised_but_going_dark_is_not() {
        assert!(is_wake(0x12, None));
        assert!(is_wake(0x7, None));
        assert!(is_wake(0x8013, Some(1)));
        assert!(!is_wake(0x8013, Some(0)));
        assert!(!is_wake(0x8013, Some(2)));
        assert!(!is_wake(0x8013, None));
        assert!(!is_wake(0x4, None));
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
