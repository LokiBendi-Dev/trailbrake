//! Prints what happens, and counts the checks that fail.

use std::sync::atomic::{AtomicU32, Ordering};
use tb_types::Source;

/// How many drives the simulation broke off with a fault. Not every check asks for it.
pub static FAULTS: AtomicU32 = AtomicU32::new(0);

pub struct Report {
    checks: u32,
    failed: u32,
}

impl Report {
    pub fn new() -> Report {
        Report { checks: 0, failed: 0 }
    }

    pub fn title(&mut self, text: &str) {
        println!("{text}");
    }

    pub fn line(&mut self, text: &str) {
        println!("{text}");
    }

    pub fn check(&mut self, holds: bool, text: &str) {
        self.checks += 1;
        if !holds {
            self.failed += 1;
            println!("  FAIL  {text}");
        }
    }

    /// Whether every check held, and no drive had a fault.
    pub fn finish(&mut self) -> bool {
        let faults = FAULTS.load(Ordering::Relaxed);
        if faults > 0 {
            self.check(false, &format!("the simulation never fails, and did in {faults} drives"));
        }
        println!("{} checks, {} failed", self.checks, self.failed);
        self.failed == 0
    }
}

pub fn name_of(source: Source) -> &'static str {
    match source {
        Source::Gamepad => "stick   ",
        Source::Keyboard => "keyboard",
        Source::Mouse => "mouse   ",
        Source::Wheel => "wheel   ",
    }
}
