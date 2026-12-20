pub const NEAR_BOTTOM_OFFSET: f64 = 70.0;

pub const RETAIN_DURATION: f64 = 350.0;

pub const FRAME_DURATION: f64 = 1000.0 / 60.0;

const RESIZE_WAIT: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollSpring {
    pub damping: f64,
    pub stiffness: f64,
    pub mass: f64,
}

impl ScrollSpring {
    pub const DEFAULT: Self = Self {
        damping: 0.7,
        stiffness: 0.05,
        mass: 1.25,
    };

    pub fn velocity_after(&self, velocity: f64, distance: f64) -> f64 {
        let kept = self.damping * velocity;
        let pull = self.stiffness * distance;
        let force = kept + pull;
        force / self.mass
    }
}

impl Default for ScrollSpring {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollBehaviour {
    Instant,
    Spring(ScrollSpring),
}

impl ScrollBehaviour {
    pub const SMOOTH: Self = Self::Spring(ScrollSpring::DEFAULT);
}

impl Default for ScrollBehaviour {
    fn default() -> Self {
        Self::SMOOTH
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StickBehaviours {
    pub initial: ScrollBehaviour,
    pub resize: ScrollBehaviour,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMetrics {
    pub scroll_top: f64,
    pub scroll_height: f64,
    pub client_height: f64,
}

impl ScrollMetrics {
    pub fn target_scroll_top(&self) -> f64 {
        let last_pixel = self.scroll_height - 1.0;
        last_pixel - self.client_height
    }

    pub fn calculated_target_scroll_top(&self) -> f64 {
        let target = self.target_scroll_top();
        target.max(0.0)
    }

    pub fn scroll_difference(&self) -> f64 {
        let target = self.calculated_target_scroll_top();
        target - self.scroll_top
    }

    pub fn is_near_bottom(&self) -> bool {
        let difference = self.scroll_difference();
        difference <= NEAR_BOTTOM_OFFSET
    }
}

pub trait ScrollElement {
    fn metrics(&self) -> ScrollMetrics;

    fn jump_to(&mut self, scroll_top: f64) -> f64;
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ScrollRequest {
    behaviour: ScrollBehaviour,
    wait: f64,
    joins_playing: bool,
    preserves_hold: bool,
    ignores_escapes: bool,
    duration: Option<f64>,
}

impl ScrollRequest {
    fn to_bottom(behaviour: ScrollBehaviour) -> Self {
        Self {
            behaviour,
            wait: 0.0,
            joins_playing: false,
            preserves_hold: false,
            ignores_escapes: false,
            duration: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct PlayingScroll {
    behaviour: ScrollBehaviour,
    ignores_escapes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTime {
    pub now: f64,
    pub tick: f64,
    pub is_selecting: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunStep {
    Next,
    Done(bool),
    Again(ScrollRun),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollRun {
    behaviour: ScrollBehaviour,
    ignores_escapes: bool,
    wait_until: f64,
    follow_until: f64,
    start_target: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollNote {
    scroll_top: f64,
    last_scroll_top: f64,
    ignored: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resize {
    pub run: Option<ScrollRun>,
    pub difference: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StickState {
    is_at_bottom: bool,
    escaped_from_lock: bool,
    is_near_bottom: bool,
    resize_difference: f64,
    accumulated: f64,
    velocity: f64,
    last_scroll_top: Option<f64>,
    ignore_scroll_to_top: Option<f64>,
    playing: Option<PlayingScroll>,
    last_tick: Option<f64>,
    previous_height: Option<f64>,
}

fn is_set(value: Option<f64>) -> bool {
    value.is_some_and(|value| value != 0.0)
}

fn resize_behaviour_of(
    behaviours: StickBehaviours,
    previous_height: Option<f64>,
) -> ScrollBehaviour {
    let has_height = is_set(previous_height);
    if has_height {
        return behaviours.resize;
    }
    behaviours.initial
}

fn follow_duration_of(behaviour: ScrollBehaviour) -> Option<f64> {
    let is_instant = behaviour == ScrollBehaviour::Instant;
    if is_instant {
        return None;
    }
    Some(RETAIN_DURATION)
}

fn duration_left(follow_until: f64, now: f64) -> Option<f64> {
    let left = follow_until - now;
    let is_spent = left <= 0.0;
    if is_spent {
        return None;
    }
    Some(left)
}

impl StickState {
    pub fn new(starts_at_bottom: bool) -> Self {
        Self {
            is_at_bottom: starts_at_bottom,
            escaped_from_lock: false,
            is_near_bottom: false,
            resize_difference: 0.0,
            accumulated: 0.0,
            velocity: 0.0,
            last_scroll_top: None,
            ignore_scroll_to_top: None,
            playing: None,
            last_tick: None,
            previous_height: None,
        }
    }

    pub fn is_at_bottom(&self) -> bool {
        self.is_at_bottom || self.is_near_bottom
    }

    pub fn is_near_bottom(&self) -> bool {
        self.is_near_bottom
    }

    pub fn escaped_from_lock(&self) -> bool {
        self.escaped_from_lock
    }

    pub fn stop_scroll(&mut self) {
        self.escaped_from_lock = true;
        self.is_at_bottom = false;
    }

    pub fn scroll_to_bottom(
        &mut self,
        behaviour: ScrollBehaviour,
        now: f64,
        element: &impl ScrollElement,
    ) -> Option<ScrollRun> {
        let request = ScrollRequest::to_bottom(behaviour);
        self.start(request, now, element)
    }

    pub fn note_scroll(&mut self, element: &impl ScrollElement) -> ScrollNote {
        let metrics = element.metrics();
        let scroll_top = metrics.scroll_top;
        let ignored = self.ignore_scroll_to_top.take();
        let previous = self.last_scroll_top.replace(scroll_top);
        let mut last_scroll_top = previous.unwrap_or(scroll_top);
        let is_ignored_set = is_set(ignored);
        let ignored_top = ignored.unwrap_or(0.0);
        let is_ignored_below = ignored_top > scroll_top;
        if is_ignored_set && is_ignored_below {
            last_scroll_top = ignored_top;
        }
        self.is_near_bottom = metrics.is_near_bottom();
        ScrollNote {
            scroll_top,
            last_scroll_top,
            ignored,
        }
    }

    pub fn settle_scroll(
        &mut self,
        note: ScrollNote,
        is_selecting: bool,
        element: &mut impl ScrollElement,
    ) {
        let is_resizing = self.resize_difference != 0.0;
        let is_own_scroll = note.ignored == Some(note.scroll_top);
        if is_resizing || is_own_scroll {
            return;
        }
        if is_selecting {
            self.stop_scroll();
            return;
        }
        let is_scrolling_down = note.scroll_top > note.last_scroll_top;
        let is_scrolling_up = note.scroll_top < note.last_scroll_top;
        if self.ignores_escapes() {
            self.jump(element, note.last_scroll_top);
            return;
        }
        if is_scrolling_up {
            self.stop_scroll();
        }
        if is_scrolling_down {
            self.escaped_from_lock = false;
        }
        let metrics = element.metrics();
        let is_near_bottom = metrics.is_near_bottom();
        let is_held = !self.escaped_from_lock;
        if is_held && is_near_bottom {
            self.is_at_bottom = true;
        }
    }

    pub fn wheel(&mut self, delta_y: f64, element: &impl ScrollElement) {
        let is_turning_up = delta_y < 0.0;
        let metrics = element.metrics();
        let can_scroll = metrics.scroll_height > metrics.client_height;
        let ignores_escapes = self.ignores_escapes();
        if is_turning_up && can_scroll && !ignores_escapes {
            self.stop_scroll();
        }
    }

    pub fn resize(
        &mut self,
        height: f64,
        behaviours: StickBehaviours,
        now: f64,
        element: &mut impl ScrollElement,
    ) -> Resize {
        let previous_height = self.previous_height;
        let first_height = previous_height.unwrap_or(height);
        let difference = height - first_height;
        self.resize_difference = difference;
        let before = element.metrics();
        let bottom = before.target_scroll_top();
        let is_past_bottom = before.scroll_top > bottom;
        if is_past_bottom {
            self.jump(element, bottom);
        }
        let metrics = element.metrics();
        let is_near_bottom = metrics.is_near_bottom();
        self.is_near_bottom = is_near_bottom;
        let has_grown = difference >= 0.0;
        let mut run = None;
        if has_grown {
            let behaviour = resize_behaviour_of(behaviours, previous_height);
            let duration = follow_duration_of(behaviour);
            let request = ScrollRequest {
                behaviour,
                wait: RESIZE_WAIT,
                joins_playing: true,
                preserves_hold: true,
                ignores_escapes: false,
                duration,
            };
            run = self.start(request, now, element);
        } else if is_near_bottom {
            self.escaped_from_lock = false;
            self.is_at_bottom = true;
        }
        self.previous_height = Some(height);
        Resize { run, difference }
    }

    pub fn forget_resize(&mut self, difference: f64) {
        let is_last_resize = self.resize_difference == difference;
        if is_last_resize {
            self.resize_difference = 0.0;
        }
    }

    pub fn rest_after_run(&mut self) {
        let is_playing = self.playing.is_some();
        if is_playing {
            return;
        }
        self.last_tick = None;
        self.velocity = 0.0;
    }

    fn ignores_escapes(&self) -> bool {
        self.playing.is_some_and(|playing| playing.ignores_escapes)
    }

    fn plays(&self, behaviour: ScrollBehaviour) -> bool {
        self.playing
            .is_some_and(|playing| playing.behaviour == behaviour)
    }

    fn jump(&mut self, element: &mut impl ScrollElement, scroll_top: f64) -> f64 {
        let reached = element.jump_to(scroll_top);
        self.ignore_scroll_to_top = Some(reached);
        reached
    }

    fn start(
        &mut self,
        request: ScrollRequest,
        now: f64,
        element: &impl ScrollElement,
    ) -> Option<ScrollRun> {
        if !request.preserves_hold {
            self.is_at_bottom = true;
        }
        let wait_until = now + request.wait;
        let duration = request.duration.unwrap_or(0.0);
        let follow_until = wait_until + duration;
        let metrics = element.metrics();
        let start_target = metrics.calculated_target_scroll_top();
        if !request.joins_playing {
            self.playing = None;
        }
        let is_playing_already = self.plays(request.behaviour);
        if is_playing_already {
            return None;
        }
        let run = ScrollRun {
            behaviour: request.behaviour,
            ignores_escapes: request.ignores_escapes,
            wait_until,
            follow_until,
            start_target,
        };
        Some(run)
    }
}

impl ScrollRun {
    pub fn frame(
        &mut self,
        stick: &mut StickState,
        time: FrameTime,
        resize: ScrollBehaviour,
        element: &mut impl ScrollElement,
    ) -> RunStep {
        if !stick.is_at_bottom {
            stick.playing = None;
            return RunStep::Done(false);
        }
        let metrics = element.metrics();
        let scroll_top = metrics.scroll_top;
        let last_tick = stick.last_tick.unwrap_or(time.tick);
        let elapsed = time.tick - last_tick;
        let tick_delta = elapsed / FRAME_DURATION;
        let playing = PlayingScroll {
            behaviour: self.behaviour,
            ignores_escapes: self.ignores_escapes,
        };
        stick.playing.get_or_insert(playing);
        let is_playing = stick.plays(self.behaviour);
        if is_playing {
            stick.last_tick = Some(time.tick);
        }
        if time.is_selecting {
            return RunStep::Next;
        }
        let is_waiting = self.wait_until > time.now;
        if is_waiting {
            return RunStep::Next;
        }
        let target = metrics.calculated_target_scroll_top();
        let aim = self.start_target.min(target);
        let is_short = scroll_top < aim;
        if is_short {
            if is_playing {
                self.step(stick, scroll_top, target, tick_delta, element);
            }
            return RunStep::Next;
        }
        let is_following = self.follow_until > time.now;
        if is_following {
            self.start_target = target;
            return RunStep::Next;
        }
        stick.playing = None;
        let ended = element.metrics();
        let ended_target = ended.calculated_target_scroll_top();
        let is_still_short = ended.scroll_top < ended_target;
        if is_still_short {
            let duration = duration_left(self.follow_until, time.now);
            let request = ScrollRequest {
                duration,
                ignores_escapes: self.ignores_escapes,
                ..ScrollRequest::to_bottom(resize)
            };
            let next = stick.start(request, time.now, element);
            if let Some(next) = next {
                return RunStep::Again(next);
            }
        }
        RunStep::Done(stick.is_at_bottom)
    }

    fn step(
        &self,
        stick: &mut StickState,
        scroll_top: f64,
        target: f64,
        tick_delta: f64,
        element: &mut impl ScrollElement,
    ) {
        let ScrollBehaviour::Spring(spring) = self.behaviour else {
            stick.jump(element, target);
            return;
        };
        let distance = target - scroll_top;
        stick.velocity = spring.velocity_after(stick.velocity, distance);
        let travelled = stick.velocity * tick_delta;
        stick.accumulated += travelled;
        let next_top = scroll_top + stick.accumulated;
        let reached = stick.jump(element, next_top);
        let has_moved = reached != scroll_top;
        if has_moved {
            stick.accumulated = 0.0;
        }
    }
}
