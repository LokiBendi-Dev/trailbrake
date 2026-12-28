//! Exercises from the player's own AI agent, which come as files. `coach` has their form, and docs/PRACTICE-AGENT.md the
//! reasons.
//!
//! A plan's start is worked out while the player drives on. During an exercise it then begins after the present attempt, and
//! at any other time it waits for the player's button.

use super::{new_tyres, Coming, Game, Search, Wished};
use crate::files::{making, stem, Making};
use crate::notice::LONG;
use crate::practice;
use crate::recording;
use crate::starts::{Ground, Usual};
use crate::{complain, say};
use coach::{Exercise, Folder, Now, Part, Plan, Report, Start, State};
use exercise::Outcome;
use laps::{Film, Opening, Playing};
use pages::Wanted;
use session::{Beginning, Lesson, NewTyres, NoLesson, PracticeNow, Spot};
use settings::Setting;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tb_types::DT;

const RACES: &str = "The player is in a race or online, where there are no exercises.";

/// What the player reads of an exercise.
#[derive(Clone)]
pub struct Told {
    /// The name of the plan, for the report.
    plan: String,
    pub title: String,
    pub note: Option<String>,
    made_for: MadeFor,
}

/// The names of the track and the car, and the car's number, which changes with its file.
type MadeFor = (String, String, u64);

impl Told {
    pub fn text(&self) -> String {
        self.note.as_ref().map_or(self.title.clone(), |note| format!("{}. {note}", self.title))
    }
}

/// So long a notice stays, in s.
pub(super) fn reading_time(text: &str) -> f64 {
    LONG.max(0.07 * text.chars().count() as f64)
}

enum Task {
    /// The lap is on its way from the disk, and the times are those of the piece in s.
    Opening { opening: Opening, lap: String, from: f64, to: f64 },
    Recorded(Search),
    Driven { making: Making<Result<Lesson, String>>, _wish: Wished },
}

pub(super) struct Agent {
    folder: Folder,
    /// It waits until the car and the track are there.
    plan: Option<(String, Plan)>,
    job: Option<(Told, Task)>,
    /// It waits for the player.
    ready: Option<(Told, Lesson)>,
    running: Option<(Told, Report)>,
}

impl Agent {
    pub(super) fn new() -> Agent {
        Agent { folder: Folder::new(), plan: None, job: None, ready: None, running: None }
    }

    fn say(&mut self, plan: &str, state: State, reason: Option<String>) {
        say(&format!("Agent: {plan} is {}{}", state.name(), reason.as_ref().map_or(String::new(), |reason| format!(": {reason}"))));
        self.folder.report(plan, Report::new(state, reason));
    }

    /// The exercise that runs is over, if it is one of the agent's.
    pub(super) fn end(&mut self, reason: &str) {
        if let Some((told, mut report)) = self.running.take() {
            say(&format!("Agent: {} is over", told.plan));
            (report.state, report.reason) = (State::Over, Some(String::from(reason)));
            self.folder.report(&told.plan, report);
        }
    }

    pub(super) fn begin(&mut self, told: Told, first: &Outcome, now: &Beginning) {
        say(&format!("Agent: {} is running", told.plan));
        let part = Part {
            first_time: first.mark.ticks as f64 * DT,
            speed: now.start.speed,
            offset: now.start.place.offset,
            gear: now.start.gear,
            attempts: Vec::new(),
        };
        let report = Report { state: State::Running, reason: None, parts: vec![part] };
        self.folder.report(&told.plan, report.clone());
        self.running = Some((told, report));
    }

    pub(super) fn hear(&mut self, outcome: &Outcome) {
        let Some((told, report)) = &mut self.running else { return };
        let Some(part) = report.parts.last_mut() else { return };
        part.attempts.push(practice::attempt_of(outcome));
        if part.attempts.len() > coach::MOST_ATTEMPTS {
            part.attempts.remove(0);
        }
        self.folder.report(&told.plan, report.clone());
    }

    /// What hasn't begun and what the session hasn't got yet comes to nothing.
    fn forget(&mut self, state: State, reason: &str) {
        let plan = self.plan.take().map(|(name, _)| name);
        let job = self.job.take().map(|(told, _)| told.plan);
        let ready = self.ready.take().map(|(told, _)| told.plan);
        for name in [plan, job, ready].into_iter().flatten() {
            self.say(&name, state, Some(String::from(reason)));
        }
    }

    /// The session had it, and won't begin it any more.
    pub(super) fn drop_coming(&mut self, coming: Coming, state: State, reason: &str) {
        if let Coming::Agent { told, .. } = coming {
            self.say(&told.plan, state, Some(String::from(reason)));
        }
    }
}

impl Game<'_> {
    /// Once per frame, after the notes.
    pub(super) fn follow_agent(&mut self, seconds: f64) {
        let now = Now {
            time: recording::seconds_since_1970(),
            program: self.label.program.clone(),
            track: self.label.track_name.clone(),
            car: String::from(stem(self.options.garage.path(self.car))),
            is_agent_on: self.settings.present().is_on(Setting::Agent),
            running: self.agent.running.as_ref().map(|(told, _)| (told.plan.clone(), 1)),
        };
        if let Some(plan) = self.agent.folder.pass(&self.store, seconds, &now) {
            // One that the session has already still begins if this one can't be done.
            self.agent.forget(State::Replaced, "A newer one came.");
            self.agent.plan = Some(plan);
        }
        if let Some(message) = self.agent.folder.failed() {
            complain(&message);
        }
        if !now.is_agent_on {
            self.agent.forget(State::Refused, "The player has switched the agent off.");
        }
        if !self.is_changing() {
            let is_old = |told: &Told| told.made_for != (now.track.clone(), now.car.clone(), self.laps.last_car().number);
            let is_old = self.agent.job.as_ref().map(|(told, _)| told).into_iter().chain(self.agents_exercise()).any(is_old);
            if is_old {
                self.agent.forget(State::Refused, "The player has changed the car or the track.");
            }
            if let Some((name, plan)) = self.agent.plan.take() {
                self.take_plan(name, plan, &now);
            }
        }
        self.take_job();
    }

    fn has_no_exercises(&self) -> bool {
        self.is_race || self.is_show || self.is_online
    }

    fn take_plan(&mut self, name: String, plan: Plan, now: &Now) {
        if let Some(message) = &plan.message {
            self.notice_long(message.clone());
        }
        let Some(exercise) = plan.exercises.first() else { return self.agent.say(&name, State::Shown, None) };
        let refused = if (&plan.track, &plan.car) != (&now.track, &now.car) {
            Some(format!("The player has {} on {} now. They can change it on the start screen.", now.car, now.track))
        } else if self.has_no_exercises() {
            Some(String::from(RACES))
        } else {
            plan.not_yet().map(String::from)
        };
        if refused.is_some() {
            return self.agent.say(&name, State::Refused, refused);
        }
        let made_for = (plan.track, plan.car, self.laps.last_car().number);
        let told = Told { plan: name, title: exercise.title.clone(), note: exercise.note.clone(), made_for };
        match self.task_of(exercise) {
            Ok(task) => {
                self.agent.say(&told.plan, State::Waiting, None);
                self.agent.job = Some((told, task));
            }
            Err(why) => self.agent.say(&told.plan, State::Refused, Some(why)),
        }
    }

    fn task_of(&mut self, exercise: &Exercise) -> Result<Task, String> {
        if let Start::Piece { lap, from, to } = &exercise.start {
            match self.laps.list().lines.iter().find(|line| line.name == *lap) {
                None => return Err(format!("There is no lap {lap} of this track and car.")),
                Some(line) if !line.is_current => {
                    return Err(String::from("The driving, the car or the track has changed since that lap. Set a start by its place."))
                }
                Some(_) => {}
            }
            return match self.laps.film(&self.store, lap) {
                Ok(film) => self.piece_of(film, lap, *from, *to),
                Err(opening) => Ok(Task::Opening { opening, lap: lap.clone(), from: *from, to: *to }),
            };
        }
        let (Some(track), Some(track_path)) = (self.painter.track().clone(), self.options.track.clone()) else {
            return Err(String::from("There is no track."));
        };
        let dressed = self.setups.dressed();
        let ground = Ground { track, track_path, car_path: String::from(self.options.garage.path(self.car)), car: dressed.text };
        let usual = Usual {
            bare_car: dressed.own,
            aids: self.aids(),
            is_automatic: self.settings.present().is_on(Setting::Automatic),
            has_cold_tyres: new_tyres(self.settings.present()) == NewTyres::Cold,
        };
        let (is_wanted, exercise) = (Arc::new(AtomicBool::new(true)), exercise.clone());
        let _wish = Wished(is_wanted.clone());
        let making = making(move || ground.of_plan(&exercise, &usual, || is_wanted.load(Ordering::Relaxed)));
        Ok(Task::Driven { making, _wish })
    }

    fn piece_of(&self, film: Film, lap: &str, from: f64, to: f64) -> Result<Task, String> {
        let mut playing = Playing::new(film);
        let length = playing.length() * DT;
        if to > length {
            return Err(format!("That lap is only {length:.3} s long."));
        }
        let mut spot = |seconds: f64| {
            playing.leap((seconds / DT).round());
            let seen = playing.around().1;
            Spot { snapshot: seen.snapshot, is_automatic: seen.is_automatic }
        };
        let wanted = Wanted { lap: Some(String::from(lap)), from: spot(from), to: spot(to) };
        self.search_for(wanted).map(Task::Recorded).ok_or_else(|| String::from("There is no track."))
    }

    /// Goes on with what is being made, and gives it to the session or to the player once it is there.
    fn take_job(&mut self) {
        let Some((told, task)) = self.agent.job.take() else { return };
        let made = match task {
            Task::Opening { mut opening, lap, from, to } => match opening.take() {
                None if opening.put_off().is_some() => Err(String::from("The disk is busy. Try it again.")),
                None => {
                    self.agent.job = Some((told, Task::Opening { opening, lap, from, to }));
                    return;
                }
                Some(Err(why)) => Err(format!("That lap can't be read: {why}")),
                Some(Ok(film)) => match self.piece_of(film, &lap, from, to) {
                    Ok(task) => {
                        self.agent.job = Some((told, task));
                        return;
                    }
                    Err(why) => Err(why),
                },
            },
            Task::Recorded(search) if !search.making.is_done() => {
                self.agent.job = Some((told, Task::Recorded(search)));
                return;
            }
            Task::Recorded(search) => search.making.take().and_then(|found| {
                found.map_err(|why| match why {
                    NoLesson::NotThere => String::from("The recording of that lap is gone. Set a start by its place."),
                    why => format!("{} ({why:?})", practice::why_not(why)),
                })
            }),
            Task::Driven { making, _wish } if !making.is_done() => {
                self.agent.job = Some((told, Task::Driven { making, _wish }));
                return;
            }
            Task::Driven { making, .. } => making.take().and_then(|made| made),
        };
        match made {
            Ok(_) if self.has_no_exercises() => self.agent.say(&told.plan, State::Refused, Some(String::from(RACES))),
            Ok(lesson) if matches!(self.practice, PracticeNow::On(_)) => {
                let car = lesson.file().cloned();
                let lesson = self.number(lesson, Coming::Agent { told, car, is_next: true });
                self.session.practise_next(lesson);
            }
            Ok(lesson) => {
                let text = format!("Your agent has an exercise for you: {}. Begin it in the pause or on the start screen.", told.title);
                self.notice_long(text);
                self.agent.ready = Some((told, lesson));
            }
            Err(why) => self.agent.say(&told.plan, State::Refused, Some(why)),
        }
    }

    /// The exercise that waits for the player's button.
    pub fn agents_exercise(&self) -> Option<&Told> {
        self.agent.ready.as_ref().map(|(told, _)| told)
    }

    /// The agent's exercise that runs.
    pub fn agents_present(&self) -> Option<&Told> {
        self.agent.running.as_ref().map(|(told, _)| told)
    }

    /// The player's button. False if there is none any more.
    pub fn begin_agents_exercise(&mut self) -> bool {
        let Some((told, lesson)) = self.agent.ready.take() else { return false };
        let car = lesson.file().cloned();
        let lesson = self.number(lesson, Coming::Agent { told, car, is_next: false });
        self.session.practise_lesson(lesson);
        true
    }

    /// Before the game ends.
    pub(super) fn close_agent(&mut self) {
        self.agent.end("The player closed the game.");
        for (_, coming) in std::mem::take(&mut self.coming) {
            self.agent.drop_coming(coming, State::Missed, "The player closed the game before it began.");
        }
        self.agent.forget(State::Missed, "The player closed the game before it began.");
        self.agent.folder.close(&self.store);
    }

    /// It stays long enough to be read.
    pub(super) fn notice_long(&mut self, text: String) {
        let seconds = reading_time(&text);
        self.notice.show(self.painter.hud(), text, seconds);
    }
}
