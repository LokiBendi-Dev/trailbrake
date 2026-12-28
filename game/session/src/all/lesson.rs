//! An exercise out of a recording: a piece of a lap or a drive that somebody watches.
//!
//! The recording is driven again without a picture, and `Practice` hears of it as if it were driven now. Where the watched
//! moments come by, its button is pressed. So the rules are those of a drive, and the state at the start is that of the
//! recorded drive, to the last bit.

use exercise::{Forgotten, Refusal};
use replay::{CarFile, FileHash, Jump, Played, Player, Recording};
use tb_types::{RawInput, Snapshot};

use super::course::Course;
use super::hands::Hands;
use super::notes::Note;
use super::practice::{Practice, PracticeNote};
use super::runner::Prepared;

/// A moment of a recorded drive, as a path shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// `Sample::snapshot` at a whole tick.
    pub snapshot: Snapshot,
    /// Recordings don't say it.
    pub is_automatic: bool,
}

/// A path is good to a millimetre. In m.
const SAME_PLACE: f64 = 0.05;
/// How often `is_wanted` is asked, in ticks.
const ASKS_EVERY: u64 = 1000;

impl Spot {
    /// The count of ticks begins anew with each reset, so the place counts too.
    fn is_at(&self, seen: &Snapshot) -> bool {
        seen.tick == self.snapshot.tick && (seen.body.position - self.snapshot.body.position).length() < SAME_PLACE
    }
}

/// Why a piece of a recording can't be practised.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLesson {
    /// This recording doesn't have that moment.
    NotThere,
    OtherTrack,
    /// It was driven with another car than the present one.
    OtherCar,
    Refused(Refusal),
    Forgotten(Forgotten),
    /// Nobody wants it any more.
    GivenUp,
}

/// An exercise that is ready to begin, with the car and the setup of that drive.
pub struct Lesson {
    pub(super) car: Prepared,
    pub(super) practice: Practice,
    /// The samples of the first drive.
    pub(super) first: Vec<Note>,
}

impl Lesson {
    /// The piece goes `from` one moment `to` a later one. `suits` says whether a car's file is one of the present car. This
    /// takes about 15 s for an hour of driving.
    pub fn find<C: Course>(
        recording: Recording,
        track: FileHash,
        course: C,
        (from, to): (&Spot, &Spot),
        suits: impl Fn(&CarFile) -> bool,
        is_wanted: impl Fn() -> bool,
    ) -> Result<Lesson, NoLesson> {
        let mut file = recording.header().car.clone();
        let laps = course.laps().cloned();
        let Ok(mut player) = Player::new(recording, track, course) else { return Err(NoLesson::OtherTrack) };
        let mut practice = Practice::new(laps.as_ref(), player.state());
        let mut hands = Hands::new(&sim::info(player.car()));
        let mut notes = Vec::new();
        let mut is_begun = false;
        // The first reason counts, but the search goes on: two runs from the start can be the same for a while, and attempts of
        // an exercise come by there again.
        let mut why = NoLesson::NotThere;
        let mut blame = |reason| if why == NoLesson::NotThere { why = reason };
        loop {
            let (state, before) = (*player.state(), *player.latest());
            let Some(played) = player.advance() else { break };
            if player.ticks() % ASKS_EVERY == 0 && !is_wanted() {
                return Err(NoLesson::GivenUp);
            }
            if played != Played::Tick(Ok(())) {
                if let Played::Jump(Jump::Reload(next)) = played {
                    file = next;
                }
                hands = Hands::new(&sim::info(player.car()));
                practice.put(&mut notes);
                notes.clear();
                if is_begun {
                    blame(NoLesson::Forgotten(Forgotten::Put));
                }
                is_begun = false;
                continue;
            }
            let seen = *player.latest();
            practice.keep(&state, &seen.control);
            hands.copy(&seen.control, &before);
            // Changes of the automatic aren't in the recording, so they are looked for at the end.
            let raw = RawInput { aids: seen.control.aids, is_automatic: from.is_automatic, ..RawInput::NONE };
            practice.see(&seen, &raw, &mut notes);
            if is_begun {
                if let Some(Note::Practice(PracticeNote::Forgotten(reason))) = notes.last() {
                    blame(NoLesson::Forgotten(*reason));
                    is_begun = false;
                    continue;
                }
                if !to.is_at(&seen) {
                    continue;
                }
                if to.is_automatic != from.is_automatic {
                    return Err(NoLesson::Forgotten(Forgotten::Changed));
                }
                if !practice.press(&seen, &raw, &hands, &mut notes) {
                    // Also if it is so soon that a press would be ignored.
                    return Err(NoLesson::Refused(Refusal::TooClose));
                }
                notes.retain(|note| matches!(note, Note::Piece { .. }));
                let Some(car) = Prepared::of(player.car().clone(), Some(file)) else { return Err(NoLesson::OtherCar) };
                return Ok(Lesson { car, practice, first: notes });
            }
            if from.is_at(&seen) {
                if !suits(&file) {
                    blame(NoLesson::OtherCar);
                    continue;
                }
                notes.clear();
                practice.press(&seen, &raw, &hands, &mut notes);
                match notes.last() {
                    Some(Note::Practice(PracticeNote::Refused(reason))) => blame(NoLesson::Refused(*reason)),
                    _ => is_begun = true,
                }
            }
        }
        Err(why)
    }
}
