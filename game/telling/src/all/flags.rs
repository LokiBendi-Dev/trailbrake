//! What the rules of a race tell the driver: flags, and what the judge decides.

use hud::{Banner, BannerKind};
use race::{penalty_for, Flag, Kind, Outing, Ruling};
use session::RulesNow;

/// The distance to a yellow flag's car is told in steps of so many m.
const STEP: f64 = 50.0;

/// What the driver is shown first, if there is anything. On the roof, they have to read how to get up.
pub fn banner_of(rules: &RulesNow, has_rolled_over: bool) -> Option<Banner> {
    if has_rolled_over {
        return None;
    }
    let (kind, text) = match rules.flag {
        _ if rules.is_wrong_way => (BannerKind::WrongWay, String::from("Wrong way")),
        Flag::Yellow { ahead } => (BannerKind::Yellow, format!("Yellow: car in {:.0} m", (ahead / STEP).ceil().max(1.0) * STEP)),
        Flag::Blue => (BannerKind::Blue, String::from("Blue: let them past")),
        Flag::None => return None,
    };
    Some(Banner { kind, text })
}

/// What the judge has decided, and with penalties what it costs.
pub fn ruling_text(ruling: &Ruling, has_penalties: bool) -> String {
    match ruling.kind {
        // A jump can have gained less than a tenth, which costs nothing.
        Kind::Gain { seconds } if has_penalties && penalty_for(seconds) > 0 => {
            format!("You gained {seconds:.1} s off the road: {} s penalty", penalty_for(seconds))
        }
        Kind::Gain { seconds } => format!("You gained {seconds:.1} s off the road"),
        // Races don't ask the judge for this yet.
        Kind::Hit { .. } => String::from("You hit somebody from behind"),
    }
}

/// What to say of a time off the road that has no ruling. While it lasts, nothing is said. `time` is the race's,
/// in ticks. On the roof, the driver has to read how to get up.
pub fn outing_text(outing: Outing, time: u64, has_rolled_over: bool) -> Option<&'static str> {
    match outing {
        _ if has_rolled_over => None,
        Outing::Cleared { at } if time.saturating_sub(at) < 2_000 => Some("No penalty"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_flag_is_told_with_its_distance() {
        let told = |flag: Flag, is_wrong_way: bool| {
            banner_of(&RulesNow { flag, is_wrong_way, ..RulesNow::NONE }, false).map(|banner| (banner.kind, banner.text))
        };
        for (ahead, metres) in [(0.0, 50), (50.0, 50), (51.0, 100), (299.0, 300)] {
            assert!(told(Flag::Yellow { ahead }, false) == Some((BannerKind::Yellow, format!("Yellow: car in {metres} m"))));
        }
        assert!(told(Flag::Blue, false).is_some_and(|(kind, _)| kind == BannerKind::Blue));
        assert!(told(Flag::Yellow { ahead: 90.0 }, true).is_some_and(|(kind, _)| kind == BannerKind::WrongWay));
        assert!(told(Flag::None, false).is_none());
        // The notice that says how to get up needs the place.
        let rules = RulesNow { flag: Flag::Blue, is_wrong_way: true, ..RulesNow::NONE };
        assert!(banner_of(&rules, true).is_none());
    }

    #[test]
    fn what_the_judge_decides_has_tenths() {
        let told = |seconds: f64, has_penalties: bool| {
            ruling_text(&Ruling { number: 1, time: 0, car: 0, kind: Kind::Gain { seconds } }, has_penalties)
        };
        assert!(told(1.26, false) == "You gained 1.3 s off the road");
        assert!(told(1.26, true) == "You gained 1.3 s off the road: 3 s penalty");
        assert!(told(0.03, true) == "You gained 0.0 s off the road");
    }

    #[test]
    fn being_off_the_road_is_told_only_once_it_is_judged() {
        let clear = Some("No penalty");
        let cleared = |time: u64| outing_text(Outing::Cleared { at: 5_000 }, time, false);
        for outing in [Outing::None, Outing::Off, Outing::Back { since: 5_000 }] {
            assert!(outing_text(outing, 5_000, false).is_none());
        }
        assert!([cleared(5_000), cleared(6_999), cleared(7_000)] == [clear, clear, None]);
        assert!(outing_text(Outing::Cleared { at: 5_000 }, 5_000, true).is_none());
    }
}
