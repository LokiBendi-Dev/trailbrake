//! The cars of this run, each with a number: first those that come with the game, and then the files that the command
//! line names.

use crate::files::stem;
use settings::CARS;

/// The one that the computer's drivers have against a car that nobody has practised with, and that stands in for one that
/// can't be read.
pub const COMMON: usize = 0;

pub struct Cars {
    paths: Vec<String>,
    /// Whether the present track has a practised line for it, so that the computer's drivers can drive it.
    are_practised: Vec<bool>,
    /// Of `--car`.
    given: Option<usize>,
    /// Of `--compare`, in turn.
    compared: Vec<usize>,
}

impl Cars {
    /// `folder` is the content's for cars.
    pub fn new(folder: &str, given: Option<String>, compared: Vec<String>) -> Cars {
        let paths = CARS.iter().map(|car| format!("{folder}/{}.car", car.file)).collect();
        let mut cars = Cars { paths, are_practised: Vec::new(), given: None, compared: Vec::new() };
        cars.given = given.map(|path| cars.number_of(path));
        cars.compared = compared.into_iter().map(|path| cars.number_of(path)).collect();
        cars.are_practised = vec![false; cars.paths.len()];
        cars
    }

    /// To another track. `is_practised` says whether it has a line for the car with this path.
    pub fn go_to(&mut self, is_practised: impl Fn(&str) -> bool) {
        self.are_practised = self.paths.iter().map(|path| is_practised(path)).collect();
    }

    /// A file that is there already doesn't get another number.
    fn number_of(&mut self, path: String) -> usize {
        match self.paths.iter().position(|known| *known == path) {
            Some(number) => number,
            None => {
                self.paths.push(path);
                self.paths.len() - 1
            }
        }
    }

    pub fn count(&self) -> usize {
        self.paths.len()
    }

    /// Of `--car`.
    pub fn given(&self) -> Option<usize> {
        self.given
    }

    pub fn path(&self, number: usize) -> &str {
        self.paths.get(number).map_or("", |path| path)
    }

    /// The file's name, which also its folders have.
    pub fn stem(&self, number: usize) -> &str {
        stem(self.path(number))
    }

    /// For the page where the player chooses one.
    pub fn name(&self, number: usize) -> &str {
        CARS.get(number).map_or(self.stem(number), |car| car.name)
    }

    pub fn about(&self, number: usize) -> &str {
        CARS.get(number).map_or("From the command line, for this run only.", |car| car.about)
    }

    /// Whether the settings can name it.
    pub fn is_shipped(&self, number: usize) -> bool {
        number < CARS.len()
    }

    /// The one that the computer's drivers have against this car: the same if they have practised with it on this track, or
    /// else the common one. `None` if they haven't practised with that either.
    pub fn rivals_of(&self, number: usize) -> Option<usize> {
        [number, COMMON].into_iter().find(|car| self.are_practised.get(*car) == Some(&true))
    }

    /// The one that a server means by this name. Of two, it is the one that comes with the game.
    pub fn named(&self, name: &str) -> Option<usize> {
        // Those come first.
        (0..self.count()).find(|number| self.stem(*number) == name)
    }

    /// The one that F5 goes on to: the next one of `--compare`, or else back to `base`, which the player has chosen.
    pub fn after(&self, number: usize, base: usize) -> usize {
        let next = self.compared.iter().position(|car| *car == number).map_or(0, |at| at + 1);
        self.compared.get(next).copied().unwrap_or(base)
    }

    pub fn has_compared(&self) -> bool {
        !self.compared.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cars(given: &str, compared: &[&str]) -> Cars {
        let given = if given.is_empty() { None } else { Some(String::from(given)) };
        // The GT3 and one from elsewhere have a line.
        let is_practised = |path: &str| !path.contains("fast") && !path.contains("b.car");
        let mut cars = Cars::new("content/cars", given, compared.iter().map(|path| String::from(*path)).collect());
        cars.go_to(is_practised);
        cars
    }

    #[test]
    fn a_file_has_one_number() {
        let cars = cars("content/cars/gt3.car", &["mine/fast.car", "content/cars/roadster.car", "mine/fast.car"]);
        assert!(cars.count() == CARS.len() + 1 && cars.given() == Some(1) && cars.compared == [CARS.len(), COMMON, CARS.len()]);
        assert!(cars.name(1) == "GT3" && cars.stem(1) == "gt3" && cars.name(CARS.len()) == "fast");
        assert!(cars.is_shipped(1) && !cars.is_shipped(CARS.len()));
        // Another file may have the name of one that comes with the game.
        assert!(cars.named("gt3") == Some(1) && cars.named("roadster") == Some(0) && cars.named("fast") == Some(CARS.len()) && cars.named("slow").is_none());
    }

    /// The body that is made up and the sound tell a racing car by its grip in a slow turn, each with a limit of 10.8 m/s^2.
    /// A change to a car's tyres mustn't come near it.
    #[test]
    fn racing_cars_have_a_roof() {
        let texts = [include_str!("shipped/roadster.car"), include_str!("shipped/gt3.car"), include_str!("shipped/touring.car")];
        assert!(texts.len() == CARS.len());
        for (text, is_racing) in texts.iter().zip([false, true, true]) {
            let info = sim::info(&car_file::parse_car(text).unwrap());
            assert!(if is_racing { info.turning_grip > 11.8 } else { info.turning_grip < 9.8 });
            let shapes = view::generated(&info);
            let glass = shapes.pieces.iter().filter(|(part, _)| *part == view::Part::Glass).flat_map(|(_, shape)| &shape.vertices);
            let (back, front) = glass.fold((9.0_f32, -9.0_f32), |(back, front), vertex| (back.min(vertex.position[0]), front.max(vertex.position[0])));
            // Windows go all round below a roof, and an open car has only a windscreen.
            assert!((front - back > 1.5) == is_racing);
        }
    }

    /// The spinning setups that `short_drive` in its file refuses. Only a long check by hand drives the GT3 car's setups.
    #[test]
    fn a_loose_gt3_has_no_short_final_drive() {
        let garage = car_file::parse_garage(include_str!("shipped/gt3.car")).unwrap();
        let with = |final_ratio: f64| {
            let mut setup = car_file::Setup::new("Loose");
            for (value, number) in [
                (car_file::Value::FrontBar, 35000.0),
                (car_file::Value::RearBar, 22500.0),
                (car_file::Value::CoastRamp, 0.05),
                (car_file::Value::BrakeBias, 0.67),
                (car_file::Value::RearSpring, 120000.0),
                (car_file::Value::FinalRatio, final_ratio),
            ] {
                setup.values[value as usize] = Some(number);
            }
            garage.fit(&setup).values == setup.values
        };
        assert!(with(3.6) && !with(3.8) && !with(4.0));
    }

    /// It goes by the lines that are there, and not by which cars come with the game.
    #[test]
    fn the_opponents_have_a_car_that_they_have_practised_with() {
        let rivals = |lines: &'static [&str]| {
            let mut cars = Cars::new("content/cars", Some(String::from("mine/own.car")), Vec::new());
            // The track before had lines for all.
            cars.go_to(|_| true);
            cars.go_to(|path| lines.contains(&stem(path)));
            [0, 1, CARS.len()].map(|number| cars.rivals_of(number))
        };
        assert!(rivals(&["roadster", "gt3"]) == [Some(0), Some(1), Some(0)]);
        assert!(rivals(&["roadster", "own"]) == [Some(0), Some(0), Some(CARS.len())]);
        assert!(rivals(&["gt3"]) == [None, Some(1), None] && rivals(&[]) == [None; 3]);
    }

    #[test]
    fn f5_goes_round_and_back_to_the_chosen_one() {
        let alone = cars("", &[]);
        assert!(alone.after(1, 1) == 1 && alone.after(0, 0) == 0);
        let cars = cars("mine/own.car", &["mine/a.car", "mine/b.car"]);
        let own = CARS.len();
        assert!(cars.given() == Some(own));
        for base in [own, 1] {
            assert!(cars.after(base, base) == own + 1 && cars.after(own + 1, base) == own + 2 && cars.after(own + 2, base) == base);
        }
    }
}
