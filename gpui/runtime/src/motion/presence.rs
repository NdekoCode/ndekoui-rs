use std::rc::Rc;

use gpui::{App, Bounds, IntoElement, Pixels, Point, Size, Styled, Window, relative};
use ndekoui_core::motion::{
    PresenceMotion, PresencePhase, PresenceReading, PresenceState, PresenceStep,
};

use super::carry::{Mover, watch};
use super::pose::{Courses, HEIGHT, Pose, Run, WIDTH};
use crate::look::Look;
use crate::state::{CopyValue, use_hook};
use crate::time::now_ms;

/// Draws without a measure after which a size moves without one: nothing watches the element.
const MOST_WAITS: u8 = 3;

pub(super) type OnLeft = Rc<dyn Fn()>;

/// What a list tells one of its rows. Handed to `use_row_presence`.
#[derive(Clone)]
pub struct PresenceRow {
    pub(super) is_present: bool,
    pub(super) starts_at_rest: bool,
    pub(super) on_left: OnLeft,
    pub(super) pops: bool,
}

impl PresenceRow {
    /// Out of the layout, in the place it had.
    pub(super) fn is_popped(&self) -> bool {
        self.pops && !self.is_present
    }
}

impl PartialEq for PresenceRow {
    fn eq(&self, other: &Self) -> bool {
        let same_presence = self.is_present == other.is_present;
        let same_start = self.starts_at_rest == other.starts_at_rest;
        let same_pop = self.pops == other.pops;
        same_presence && same_start && same_pop
    }
}

/// The natural size is read on two unseen draws: out of the layout, then in its place with a
/// margin that takes back the room it adds.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Measure {
    Outside,
    InPlace,
}

struct Moves {
    state: PresenceState,
    motion: PresenceMotion,
    run: Option<Run>,
    run_phase: PresencePhase,
    measure: Option<Measure>,
    natural: Option<Size<Pixels>>,
    waits: u8,
    place: Option<Bounds<Pixels>>,
    is_row: bool,
    is_popped: bool,
    pop_shift: Option<Point<Pixels>>,
}

impl Moves {
    fn first(state: PresenceState, motion: PresenceMotion) -> Self {
        Self {
            state,
            motion,
            run: None,
            run_phase: PresencePhase::Absent,
            measure: None,
            natural: None,
            waits: 0,
            place: None,
            is_row: false,
            is_popped: false,
            pop_shift: None,
        }
    }

    fn follow(&mut self, is_shown: bool, now: f64) {
        let drawn = self.pose_at(now);
        let toggled = self.state.toggled(is_shown, &self.motion);
        self.enter(toggled);
        loop {
            let last = self.state;
            let next = self.next_state(now);
            self.enter(next);
            self.start_run(drawn, now);
            if self.state == last {
                return;
            }
        }
    }

    fn enter(&mut self, next: PresenceState) {
        let mut next = next;
        if self.is_row {
            next = next.in_list();
        }
        let was_absent = self.state.phase == PresencePhase::Absent;
        let appears = was_absent && next.phase == PresencePhase::Appearing;
        if appears {
            self.natural = None;
            self.place = None;
            self.waits = 0;
        }
        let is_appearing = next.phase == PresencePhase::Appearing;
        if !is_appearing {
            self.measure = None;
        }
        self.state = next;
    }

    fn next_state(&mut self, now: f64) -> PresenceState {
        match self.state.step(&self.motion) {
            PresenceStep::Rest => self.state,
            PresenceStep::Read(reading) => self.after_reading(reading),
            PresenceStep::Wait(_) => self.after_wait(now),
        }
    }

    fn after_wait(&self, now: f64) -> PresenceState {
        let is_started = self.run_phase == self.state.phase;
        let is_over = self.run.is_some_and(|run| run.is_over(now));
        if is_started && is_over {
            return self.state.settled();
        }
        self.state
    }

    fn after_reading(&mut self, reading: PresenceReading) -> PresenceState {
        let moves_size = self.motion.moves_height() || self.motion.moves_width();
        if !moves_size {
            return self.state.unmeasured();
        }
        let is_appearing = self.state.phase == PresencePhase::Appearing;
        let is_unread = self.natural.is_none();
        if is_appearing && is_unread {
            self.measure = Some(Measure::Outside);
        }
        let is_measuring = self.measure.is_some();
        if is_appearing && is_measuring {
            self.waits += 1;
            if self.waits <= MOST_WAITS {
                return self.state;
            }
            self.measure = None;
        }
        let size = match reading {
            PresenceReading::ContentHeight | PresenceReading::ContentWidth => self.natural,
            PresenceReading::Height | PresenceReading::Width => self.place.map(|place| place.size),
        };
        let Some(size) = size else {
            return self.state.unmeasured();
        };
        self.natural = Some(size);
        let reads_width = matches!(
            reading,
            PresenceReading::ContentWidth | PresenceReading::Width
        );
        let mut length = size.height;
        if reads_width {
            length = size.width;
        }
        self.state.measured(f64::from(length))
    }

    /// Starts the move of a phase that has just begun, from what is drawn at that moment.
    fn start_run(&mut self, drawn: Pose, now: f64) {
        let phase = self.state.phase;
        let is_started = self.run_phase == phase;
        if is_started {
            return;
        }
        let was_unseen = matches!(
            self.run_phase,
            PresencePhase::Absent | PresencePhase::Appearing
        );
        self.run_phase = phase;
        let motion = &self.motion;
        let (target, transition, delay) = match phase {
            PresencePhase::Entering => (&motion.animate, &motion.transition, motion.delay),
            PresencePhase::Leaving => (&motion.exit, &motion.exit_transition, motion.exit_delay),
            _ => {
                self.run = None;
                return;
            }
        };
        let mut from = drawn;
        let starts_unseen = was_unseen && phase == PresencePhase::Entering;
        if starts_unseen {
            from = Pose::of(&motion.initial, self.natural);
        }
        let drawn_size = self.place.map(|place| place.size);
        for (channel, length) in [
            (HEIGHT, drawn_size.map(|size| size.height)),
            (WIDTH, drawn_size.map(|size| size.width)),
        ] {
            let is_unset = from.get(channel).is_none();
            if is_unset {
                from.set(channel, length.map(f64::from));
            }
        }
        let mut to = Pose::of(target, self.natural);
        let changes_at_rest = !target.rest_css.is_empty();
        if changes_at_rest {
            let first = Pose::of(&motion.initial, None);
            to.clips = to.clips || first.clips;
        }
        self.run = Some(Run {
            from,
            to,
            courses: Courses::of(target, transition, delay),
            started_at: now,
        });
    }

    fn pose_at(&self, now: f64) -> Pose {
        if let Some(run) = &self.run {
            return run.pose_at(now);
        }
        match self.state.phase {
            PresencePhase::Absent => Pose::default(),
            PresencePhase::Appearing => Pose::of(&self.motion.initial, self.natural),
            PresencePhase::Left => Pose::of(&self.motion.exit, self.natural),
            _ => Pose::at_rest(&self.motion.animate),
        }
    }

    fn share_at(&self, now: f64) -> f64 {
        let share = self.run.map_or(1.0, |run| run.share_at(now));
        match self.state.phase {
            PresencePhase::Absent | PresencePhase::Appearing | PresencePhase::Left => 0.0,
            PresencePhase::Leaving => 1.0 - share,
            _ => share,
        }
    }

    fn look_at(&self, now: f64) -> Look {
        if let Some(measure) = self.measure {
            return self.measuring_look(measure);
        }
        let mut look = self.pose_at(now).look();
        let popped = self.place.filter(|_| self.is_popped);
        if let Some(place) = popped {
            look = look.absolute();
            let moves_height = self.motion.moves_height();
            if !moves_height {
                look = look.h(place.size.height);
            }
            let moves_width = self.motion.moves_width();
            if !moves_width {
                look = look.w(place.size.width);
            }
        }
        look
    }

    fn measuring_look(&self, measure: Measure) -> Look {
        let look = Look::new().opacity(0.0);
        let moves_height = self.motion.moves_height();
        let moves_width = self.motion.moves_width();
        let taken = self.natural.unwrap_or_default();
        if measure == Measure::Outside {
            let look = look.absolute();
            if moves_width {
                return look;
            }
            return look.w(relative(1.0));
        }
        match (moves_height, moves_width) {
            (true, true) => look.mb(-taken.height).mr(-taken.width),
            (false, true) => look.mr(-taken.width),
            _ => look.mb(-taken.height),
        }
    }

    fn placed(&mut self, bounds: Bounds<Pixels>) -> Point<Pixels> {
        match self.measure {
            Some(Measure::Outside) => {
                self.natural = Some(bounds.size);
                self.measure = Some(Measure::InPlace);
                return Point::default();
            }
            Some(Measure::InPlace) => {
                self.natural = Some(bounds.size);
                self.measure = None;
                return Point::default();
            }
            None => {}
        }
        if !self.is_popped {
            self.place = Some(bounds);
            self.pop_shift = None;
            return Point::default();
        }
        let Some(place) = self.place else {
            return Point::default();
        };
        let pop_shift = place.origin - bounds.origin;
        *self.pop_shift.get_or_insert(pop_shift)
    }

    fn is_moving(&self) -> bool {
        let is_measuring = self.measure.is_some();
        is_measuring || self.run.is_some()
    }
}

/// Lets an element play its exit before it goes.
///
/// `look()` goes on the element, and `.carried(presence)` closes its chain: it measures the
/// lengths that grow to `Auto` and holds a popped row in the place it had. A plain
/// `.child(presence.probe())` measures too, without the hold.
#[derive(Clone, Copy, PartialEq)]
pub struct Presence {
    moves: CopyValue<Moves>,
}

impl Presence {
    pub fn is_mounted(&self) -> bool {
        self.moves.with(|moves| moves.state.is_mounted())
    }

    pub fn look(&self) -> Look {
        self.moves.with(|moves| moves.look_at(now_ms()))
    }

    /// How present the element is, from 0 to 1, for what a look cannot tell: a stroke that draws
    /// itself, a bar that fills.
    pub fn share(&self) -> f64 {
        self.moves.with(|moves| moves.share_at(now_ms()))
    }

    pub fn probe(&self) -> impl IntoElement + use<> {
        watch(*self)
    }
}

impl Mover for Presence {
    fn placed(&self, bounds: Bounds<Pixels>, _: &mut Window, _: &mut App) -> Point<Pixels> {
        self.moves.with_mut(|moves| moves.placed(bounds))
    }
}

#[track_caller]
pub fn use_presence(
    window: &mut Window,
    cx: &mut App,
    is_shown: bool,
    motion: PresenceMotion,
) -> Presence {
    let first = PresenceState::first(is_shown);
    let presence = use_moves(window, cx, first, motion);
    presence.moves.with_mut(|moves| {
        moves.motion = motion;
        moves.follow(is_shown, now_ms());
    });
    ask_frame(&presence, window);
    presence
}

#[track_caller]
pub fn use_row_presence(
    window: &mut Window,
    cx: &mut App,
    row: PresenceRow,
    motion: PresenceMotion,
) -> Presence {
    let first = PresenceState::first_in_list(row.starts_at_rest);
    let presence = use_moves(window, cx, first, motion);
    let has_just_left = presence.moves.with_mut(|moves| {
        let had_left = moves.state.phase == PresencePhase::Left;
        moves.motion = motion;
        moves.is_row = true;
        moves.is_popped = row.is_popped();
        moves.follow(row.is_present, now_ms());
        let has_left = moves.state.phase == PresencePhase::Left;
        has_left && !had_left
    });
    if has_just_left {
        (row.on_left)();
        window.request_animation_frame();
    }
    ask_frame(&presence, window);
    presence
}

#[track_caller]
fn use_moves(
    window: &mut Window,
    cx: &mut App,
    first: PresenceState,
    motion: PresenceMotion,
) -> Presence {
    let moves = use_hook(window, cx, || CopyValue::new(Moves::first(first, motion)));
    Presence { moves }
}

fn ask_frame(presence: &Presence, window: &Window) {
    let is_moving = presence.moves.with(Moves::is_moving);
    if is_moving {
        window.request_animation_frame();
    }
}
