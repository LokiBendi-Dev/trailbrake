//! The cars of this run, each with a number: first those that come with the game, and then the files that the command
//! line names.

use crate::files::stem;
use settings::CARS;

/// The one that the computer's drivers and the servers have so far.
pub const COMMON: usize = 0;

pub struct Cars {
    paths: Vec<String>,
    /// Of `--car`.
    given: Option<usize>,
    /// Of `--compare`, in turn.
    compared: Vec<usize>,
}

impl Cars {
    /// `folder` is the content's for cars.
    pub fn new(folder: &str, given: Option<String>, compared: Vec<String>) -> Cars {
        let paths = CARS.iter().map(|car| format!("{folder}/{}.car", car.file)).collect();
        let mut cars = Cars { paths, given: None, compared: Vec::new() };
        cars.given = given.map(|path| cars.number_of(path));
        cars.compared = compared.into_iter().map(|path| cars.number_of(path)).collect();
        cars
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
        Cars::new("content/cars", given, compared.iter().map(|path| String::from(*path)).collect())
    }

    #[test]
    fn a_file_has_one_number() {
        let cars = cars("content/cars/gt3.car", &["mine/fast.car", "content/cars/roadster.car", "mine/fast.car"]);
        assert!(cars.count() == 3 && cars.given() == Some(1) && cars.compared == [2, COMMON, 2]);
        assert!(cars.name(1) == "GT3" && cars.stem(1) == "gt3" && cars.name(2) == "fast");
        assert!(cars.is_shipped(1) && !cars.is_shipped(2));
        assert!(cars.path(COMMON) == crate::racing::opponents_car("content/cars"));
    }

    #[test]
    fn f5_goes_round_and_back_to_the_chosen_one() {
        let alone = cars("", &[]);
        assert!(alone.after(1, 1) == 1 && alone.after(0, 0) == 0);
        let cars = cars("mine/own.car", &["mine/a.car", "mine/b.car"]);
        assert!(cars.given() == Some(2));
        for base in [2, 1] {
            assert!(cars.after(base, base) == 3 && cars.after(3, base) == 4 && cars.after(4, base) == base);
        }
    }
}
