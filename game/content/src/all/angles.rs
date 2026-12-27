//! The driver's cameras, by their number in the settings.

use view::Angle;

/// In the order of `Setting::Camera`.
pub const ANGLES: [Angle; 4] = [Angle::Chase, Angle::Cockpit, Angle::Bonnet, Angle::Top];

#[cfg(test)]
mod tests {
    use super::*;
    use menu::{Answer, Kind};
    use settings::{Names, Settings, Sheet, Values};
    use tb_types::PadKind;

    /// The settings know the cameras by their number.
    #[test]
    fn the_cameras_are_in_the_order_of_the_settings() {
        let mut settings = Settings::new(Values::standard());
        let names = Names::of(settings.present().controls(), PadKind::Xbox, |_| None);
        let mut sheet = Sheet::new();
        let mut labels = Vec::new();
        for tab in 0..sheet.page(&settings, &names).tabs.len() {
            sheet.answer(&Answer::Tab(tab), &mut settings, false);
            for item in sheet.page(&settings, &names).items {
                if let (Kind::Choice { options, .. }, "Camera") = (item.kind, item.label.as_str()) {
                    labels = options;
                }
            }
        }
        let expected = ANGLES.map(|angle| match angle {
            Angle::Chase => "Behind the car",
            Angle::Cockpit => "In the cockpit",
            Angle::Bonnet => "On the bonnet",
            Angle::Top => "From above",
            _ => "Another",
        });
        assert!(labels == expected);
    }
}
