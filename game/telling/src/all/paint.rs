//! The paint of every car: on the road, on the map and beside the names.

use view::{Livery, ZONES};

/// How the colours lie on the eight zones of `view::Livery`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pattern {
    /// Two stripes over the car.
    Stripes,
    /// Nose and tail, and a slanted band in the third colour.
    Ends,
    /// Low along the sides, and the slanted band.
    Low,
    /// One wide band over the bonnet, the roof and the tail.
    Band,
    /// All behind the slanted band, and the roof, with stripes in the third colour.
    Back,
    /// The slanted band and the stripes, and low along the sides the third colour.
    Slash,
}

struct Scheme {
    /// Of dots and names, too. In linear light, as the others.
    main: [f32; 3],
    second: [f32; 3],
    third: [f32; 3],
    pattern: Pattern,
}

const BLACK: [f32; 3] = [0.016, 0.016, 0.018];
const WHITE: [f32; 3] = [0.740, 0.740, 0.720];
const SILVER: [f32; 3] = [0.400, 0.410, 0.430];

const fn scheme(main: [f32; 3], second: [f32; 3], third: [f32; 3], pattern: Pattern) -> Scheme {
    Scheme { main, second, third, pattern }
}

/// In the order of `settings::LIVERIES`. None is that of a real team or sponsor. After the first one, each is that of the
/// car with this number, less 1.
const SCHEMES: [Scheme; 13] = [
    scheme([0.780, 0.245, 0.007], BLACK, BLACK, Pattern::Stripes),
    scheme([0.020, 0.090, 0.500], WHITE, WHITE, Pattern::Low),
    scheme([0.600, 0.016, 0.020], BLACK, SILVER, Pattern::Ends),
    scheme(WHITE, [0.200, 0.030, 0.260], SILVER, Pattern::Back),
    scheme([0.010, 0.170, 0.060], [0.330, 0.560, 0.050], BLACK, Pattern::Low),
    scheme([0.780, 0.560, 0.020], [0.010, 0.080, 0.100], BLACK, Pattern::Band),
    scheme([0.022, 0.022, 0.026], [0.330, 0.560, 0.050], SILVER, Pattern::Slash),
    scheme([0.090, 0.420, 0.640], [0.040, 0.042, 0.050], WHITE, Pattern::Ends),
    scheme([0.200, 0.030, 0.260], SILVER, BLACK, Pattern::Back),
    scheme([0.300, 0.310, 0.330], [0.000, 0.300, 0.270], BLACK, Pattern::Slash),
    scheme([0.330, 0.560, 0.050], BLACK, BLACK, Pattern::Band),
    scheme([0.620, 0.120, 0.260], [0.090, 0.012, 0.080], WHITE, Pattern::Back),
    scheme([0.180, 0.080, 0.030], [0.740, 0.640, 0.440], [0.780, 0.245, 0.007], Pattern::Ends),
];
/// Whose main colour no opponent has by its number.
const SPARE: usize = 0;

fn livery_of(scheme: &Scheme) -> Livery {
    let Scheme { main, second, third, pattern } = *scheme;
    let mut zones = [main; ZONES];
    // By the zones: 1 stripes, 2 between them, 3 low, 4 nose, 5 tail, 6 slanted band, 7 roof.
    let (seconds, thirds): (&[usize], &[usize]) = match pattern {
        Pattern::Stripes => (&[1], &[]),
        Pattern::Ends => (&[4, 5], &[6]),
        Pattern::Low => (&[3, 6], &[]),
        Pattern::Band => (&[1, 2, 7], &[]),
        Pattern::Back => (&[2, 5, 6, 7], &[1]),
        Pattern::Slash => (&[1, 6], &[3]),
    };
    for zone in seconds {
        zones[*zone] = second;
    }
    for zone in thirds {
        zones[*zone] = third;
    }
    zones
}

/// Which car has which livery. The player's car has the one that they chose, and every other the one of its number. Whoever
/// would have the player's gets the first one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Paints {
    /// The number of the player's car, if they drive among others.
    player: Option<usize>,
    chosen: usize,
}

impl Paints {
    /// `chosen` is the place of the player's in `settings::LIVERIES`.
    pub fn new(player: Option<usize>, chosen: usize) -> Paints {
        Paints { player, chosen: chosen.min(SCHEMES.len() - 1) }
    }

    fn scheme(&self, number: usize) -> &'static Scheme {
        let by_number = 1 + number % (SCHEMES.len() - 1);
        &SCHEMES[match self.player {
            Some(player) if player == number => self.chosen,
            Some(_) if by_number == self.chosen => SPARE,
            _ => by_number,
        }]
    }

    /// Of the car with this number, which keeps it for the race.
    pub fn livery(&self, number: usize) -> Livery {
        livery_of(self.scheme(number))
    }

    /// The main one of its livery, for a dot or beside its name.
    pub fn colour(&self, number: usize) -> [f32; 3] {
        self.scheme(number).main
    }

    /// The name of a car's livery, as in the settings.
    pub fn name(&self, number: Option<usize>) -> &'static str {
        let scheme = number.map_or(&SCHEMES[self.chosen], |number| self.scheme(number));
        let at = SCHEMES.iter().position(|other| other.main == scheme.main);
        at.and_then(|at| settings::LIVERIES.get(at)).copied().unwrap_or("unknown")
    }

    /// The one that the player chose, for a car that is alone, a ghost or a kept lap.
    pub fn players(&self) -> Livery {
        livery_of(&SCHEMES[self.chosen])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apart(one: [f32; 3], other: [f32; 3]) -> f32 {
        (0..3).map(|i| (one[i] - other[i]).abs()).sum()
    }

    /// On a server the player may have any number, and may choose any livery.
    #[test]
    fn no_two_cars_have_the_same_paint() {
        for chosen in 0..SCHEMES.len() {
            for player in (0..12).map(Some).chain([None]) {
                let paints = Paints::new(player, chosen);
                for one in 0..12 {
                    for two in 0..one {
                        assert!(apart(paints.colour(one), paints.colour(two)) > 0.1, "{chosen}, {player:?}: {one} and {two}");
                    }
                    assert!(paints.livery(one)[0] == paints.colour(one));
                }
                if let Some(player) = player {
                    assert!(paints.livery(player) == paints.players() && paints.colour(player) == SCHEMES[chosen].main);
                }
            }
        }
    }

    /// Only whoever would have the player's livery has another one than by its number.
    #[test]
    fn a_choice_changes_one_opponent_at_most() {
        let by_number = Paints::new(None, 4);
        for chosen in 0..SCHEMES.len() {
            let paints = Paints::new(Some(2), chosen);
            let others = (0..12).filter(|number| *number != 2);
            let changed: Vec<usize> = others.filter(|number| paints.livery(*number) != by_number.livery(*number)).collect();
            assert!(changed == if chosen == 0 || chosen == 3 { vec![] } else { vec![chosen - 1] }, "{chosen}: {changed:?}");
        }
    }

    #[test]
    fn each_name_has_a_livery_whose_pattern_can_be_seen() {
        assert!(SCHEMES.len() == settings::LIVERIES.len());
        // As the car was before there was a choice.
        assert!(Paints::new(None, 0).players() == view::usual());
        for (scheme, name) in SCHEMES.iter().zip(settings::LIVERIES) {
            assert!(apart(scheme.main, scheme.second) > 0.25, "{name}");
            let [red, green, blue] = scheme.main;
            let is_named_so = match name {
                "Red" | "Pink" => red > 2.0 * green && red > 2.0 * blue && (blue > 0.1) == (name == "Pink"),
                "Orange" | "Brown" => red > green && green > blue && (red > 0.5) == (name == "Orange"),
                "Yellow" => red > green && green > 0.5 && blue < 0.1,
                "Green" | "Lime" => green > red && green > blue && (green > 0.4) == (name == "Lime"),
                "Blue" | "Sky blue" => blue > green && green > red && (green > 0.3) == (name == "Sky blue"),
                "Purple" => blue > red && red > 2.0 * green,
                "White" => blue > 0.6,
                "Grey" => blue > 0.2 && blue - red < 0.05,
                "Black" => red.max(green).max(blue) < 0.05,
                _ => false,
            };
            assert!(is_named_so, "{name}: {:?}", scheme.main);
        }
    }
}
