//! A list that keeps its newest content in view, as use-stick-to-bottom
//! 1.1.6 holds a chat to its bottom. While the list is at its bottom, each
//! time its content grows it scrolls down to the new bottom, at once or
//! with a spring. It lets go when the reader scrolls up, turns the wheel up
//! or selects text in it, and takes hold again once they scroll back down
//! near the bottom.
//!
//! The flavours read the element that scrolls and its events, and hand them
//! to [`StickState`], which moves the element through [`ScrollElement`]
//! and says what the list shows. A scroll to the bottom is a [`ScrollRun`],
//! which the flavour plays one animation frame at a time.
//!
//! Ported from `use-stick-to-bottom` 1.1.6 (`dist/useStickToBottom.js`),
//! MIT License, Copyright (c) 2024 - present StackBlitz.
//! THIRD_PARTY_NOTICES.md holds the full notice.

/// How far above its bottom, in pixels, the list still counts as at it.
pub const NEAR_BOTTOM_OFFSET: f64 = 70.0;

/// How long, in milliseconds, a spring that follows the growing content
/// keeps following it once it reached the bottom.
pub const RETAIN_DURATION: f64 = 350.0;

/// A frame at 60 frames a second, in milliseconds: the spring takes one
/// step of its speed per such frame.
pub const FRAME_DURATION: f64 = 1000.0 / 60.0;

/// How long a scroll that a resize asks for waits, in milliseconds:
/// use-stick-to-bottom passes `wait: true`, which it counts as 1.
const RESIZE_WAIT: f64 = 1.0;

/// The spring that scrolls the list down, as use-stick-to-bottom's
/// `damping`, `stiffness` and `mass`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollSpring {
    /// How much of its speed the spring keeps from one step to the next,
    /// from 0 to 1.
    pub damping: f64,
    /// How hard the distance left pulls the spring.
    pub stiffness: f64,
    /// The weight of the scroll: a heavier one is slower.
    pub mass: f64,
}

impl ScrollSpring {
    /// use-stick-to-bottom's spring, the one a smooth scroll takes.
    pub const DEFAULT: Self = Self {
        damping: 0.7,
        stiffness: 0.05,
        mass: 1.25,
    };

    /// The speed after one step, from the speed before it and the distance
    /// left to the bottom.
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

/// How a scroll to the bottom moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScrollBehaviour {
    /// Jumps to the bottom, as `"instant"`.
    Instant,
    /// Springs to the bottom.
    Spring(ScrollSpring),
}

impl ScrollBehaviour {
    /// The default spring, as `"smooth"`.
    pub const SMOOTH: Self = Self::Spring(ScrollSpring::DEFAULT);
}

impl Default for ScrollBehaviour {
    fn default() -> Self {
        Self::SMOOTH
    }
}

/// The behaviours of the scrolls the list starts by itself when its
/// content grows, as use-stick-to-bottom's `initial` and `resize` options.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StickBehaviours {
    /// The scroll down to the content's first height.
    pub initial: ScrollBehaviour,
    /// The scroll down to each later height.
    pub resize: ScrollBehaviour,
}

/// What the element that scrolls reads at one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMetrics {
    /// Its `scrollTop`.
    pub scroll_top: f64,
    /// Its `scrollHeight`.
    pub scroll_height: f64,
    /// Its `clientHeight`.
    pub client_height: f64,
}

impl ScrollMetrics {
    /// The `scrollTop` of the bottom, a pixel short of the end, as
    /// use-stick-to-bottom's `targetScrollTop`. It is below zero when the
    /// content is shorter than the element.
    pub fn target_scroll_top(&self) -> f64 {
        let last_pixel = self.scroll_height - 1.0;
        last_pixel - self.client_height
    }

    /// The `scrollTop` a scroll to the bottom aims at, as
    /// `calculatedTargetScrollTop`: the target, never above the top.
    pub fn calculated_target_scroll_top(&self) -> f64 {
        let target = self.target_scroll_top();
        target.max(0.0)
    }

    /// How far the element is above the bottom it aims at.
    pub fn scroll_difference(&self) -> f64 {
        let target = self.calculated_target_scroll_top();
        target - self.scroll_top
    }

    /// Whether the element is close enough to its bottom to count as at it.
    pub fn is_near_bottom(&self) -> bool {
        let difference = self.scroll_difference();
        difference <= NEAR_BOTTOM_OFFSET
    }
}

/// The element that scrolls, as a flavour reads and moves it.
pub trait ScrollElement {
    /// What it reads now.
    fn metrics(&self) -> ScrollMetrics;

    /// Sets its `scrollTop` at once, whatever its CSS `scroll-behavior`,
    /// and returns the `scrollTop` it then reads.
    fn jump_to(&mut self, scroll_top: f64) -> f64;
}

/// A scroll to the bottom, as the options of `scrollToBottom`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ScrollRequest {
    behaviour: ScrollBehaviour,
    /// How long it waits before it moves, in milliseconds.
    wait: f64,
    /// Whether it joins the scroll that plays instead of replacing it, as
    /// `wait: true` does.
    joins_playing: bool,
    /// Whether it leaves the list's hold as it is.
    preserves_hold: bool,
    /// Whether the reader's scrolls cannot stop it.
    ignores_escapes: bool,
    /// How long it keeps following the bottom once there, in milliseconds.
    duration: Option<f64>,
}

impl ScrollRequest {
    /// A scroll to the bottom that a caller asks for, as `scrollToBottom`
    /// with only an animation.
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

/// The scroll that plays, as use-stick-to-bottom keeps it in
/// `state.animation`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PlayingScroll {
    behaviour: ScrollBehaviour,
    ignores_escapes: bool,
}

/// A moment of an animation frame, as a run reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameTime {
    /// The time on the wall clock, in milliseconds, as `Date.now()`.
    pub now: f64,
    /// The time of the frame, in milliseconds, as `performance.now()`.
    pub tick: f64,
    /// Whether the reader is selecting text in the list with the mouse.
    pub is_selecting: bool,
}

/// What a frame of a run asks for next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RunStep {
    /// Play the next frame.
    Next,
    /// The run is over: whether the list is at its bottom.
    Done(bool),
    /// The run is over short of the bottom: play this one next.
    Again(ScrollRun),
}

/// One scroll to the bottom, played a frame at a time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollRun {
    behaviour: ScrollBehaviour,
    ignores_escapes: bool,
    /// When it starts moving, on the wall clock.
    wait_until: f64,
    /// Until when it keeps following the bottom, on the wall clock.
    follow_until: f64,
    /// The bottom it aimed at when it started, or when it last followed.
    start_target: f64,
}

/// A scroll event, as the list noted it, to settle a millisecond later
/// once a resize that came with it had its say.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollNote {
    scroll_top: f64,
    last_scroll_top: f64,
    ignored: Option<f64>,
}

/// What a change of the content's height did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resize {
    /// The scroll to play, when the content grew while at the bottom and no
    /// scroll of the same behaviour plays yet.
    pub run: Option<ScrollRun>,
    /// The change of height, for [`StickState::forget_resize`].
    pub difference: f64,
}

/// The state of a list that sticks to its bottom, as use-stick-to-bottom
/// keeps it.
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

/// Whether a value JavaScript reads as a number is there and not zero, as
/// it tests `previousHeight` and `ignoreScrollToTop`.
fn is_set(value: Option<f64>) -> bool {
    value.is_some_and(|value| value != 0.0)
}

/// The behaviour of the scroll a resize starts: the initial one for the
/// content's first height, the resize one after.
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

/// How long a scroll that follows the content keeps following it: a jump
/// does not.
fn follow_duration_of(behaviour: ScrollBehaviour) -> Option<f64> {
    let is_instant = behaviour == ScrollBehaviour::Instant;
    if is_instant {
        return None;
    }
    Some(RETAIN_DURATION)
}

/// The time a run has left to follow the bottom, or `None` once it is
/// spent, as `Math.max(0, left) || undefined`.
fn duration_left(follow_until: f64, now: f64) -> Option<f64> {
    let left = follow_until - now;
    let is_spent = left <= 0.0;
    if is_spent {
        return None;
    }
    Some(left)
}

impl StickState {
    /// A list at its bottom, or not when `starts_at_bottom` is false, as
    /// use-stick-to-bottom starts unless `initial` is `false`.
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

    /// Whether the list shows its bottom: it holds to it, or it is near it,
    /// as use-stick-to-bottom's `isAtBottom`.
    pub fn is_at_bottom(&self) -> bool {
        self.is_at_bottom || self.is_near_bottom
    }

    /// Whether the list was near its bottom at its last scroll or resize.
    pub fn is_near_bottom(&self) -> bool {
        self.is_near_bottom
    }

    /// Whether the reader scrolled away from the bottom.
    pub fn escaped_from_lock(&self) -> bool {
        self.escaped_from_lock
    }

    /// Lets go of the bottom, as `stopScroll`.
    pub fn stop_scroll(&mut self) {
        self.escaped_from_lock = true;
        self.is_at_bottom = false;
    }

    /// Starts a scroll to the bottom that the reader or the app asks for,
    /// as `scrollToBottom(animation)`: the list holds to its bottom again,
    /// and the scroll replaces the one that plays.
    pub fn scroll_to_bottom(
        &mut self,
        behaviour: ScrollBehaviour,
        now: f64,
        element: &impl ScrollElement,
    ) -> Option<ScrollRun> {
        let request = ScrollRequest::to_bottom(behaviour);
        self.start(request, now, element)
    }

    /// Notes a scroll event of the element, as `handleScroll` does at once.
    /// The flavour settles it a millisecond later with
    /// [`StickState::settle_scroll`].
    pub fn note_scroll(&mut self, element: &impl ScrollElement) -> ScrollNote {
        let metrics = element.metrics();
        let scroll_top = metrics.scroll_top;
        let ignored = self.ignore_scroll_to_top.take();
        let previous = self.last_scroll_top.replace(scroll_top);
        let mut last_scroll_top = previous.unwrap_or(scroll_top);
        // The reader's scroll up can come in the same event as the list's
        // own scroll down: it then counts from where the list went.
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

    /// Settles a scroll event a millisecond after it: the reader scrolling
    /// up or selecting lets go of the bottom, and scrolling down near it
    /// takes hold again. The list's own scrolls and the scrolls a resize
    /// causes change nothing.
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

    /// A wheel turn whose nearest scrolling element is the list's, as
    /// `handleWheel`: turning up lets go of the bottom at once, so the
    /// scroll that plays never fights the wheel.
    pub fn wheel(&mut self, delta_y: f64, element: &impl ScrollElement) {
        let is_turning_up = delta_y < 0.0;
        let metrics = element.metrics();
        let can_scroll = metrics.scroll_height > metrics.client_height;
        let ignores_escapes = self.ignores_escapes();
        if is_turning_up && can_scroll && !ignores_escapes {
            self.stop_scroll();
        }
    }

    /// The content's new height, as the resize observer of
    /// use-stick-to-bottom reads it. Content that grows while the list
    /// holds to its bottom scrolls down with it; content that shrinks near
    /// the bottom takes hold again. The flavour calls
    /// [`StickState::forget_resize`] a frame and a millisecond later.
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
        // The browser can scroll past the bottom: bring it back.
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

    /// Forgets a resize once the scroll events it caused are settled,
    /// unless another resize came since.
    pub fn forget_resize(&mut self, difference: f64) {
        let is_last_resize = self.resize_difference == difference;
        if is_last_resize {
            self.resize_difference = 0.0;
        }
    }

    /// A frame after a run ended: when no scroll plays, the next spring
    /// starts from rest.
    pub fn rest_after_run(&mut self) {
        let is_playing = self.playing.is_some();
        if is_playing {
            return;
        }
        self.last_tick = None;
        self.velocity = 0.0;
    }

    /// Whether the scroll that plays cannot be stopped by the reader.
    fn ignores_escapes(&self) -> bool {
        self.playing.is_some_and(|playing| playing.ignores_escapes)
    }

    /// Whether the scroll that plays has this behaviour.
    fn plays(&self, behaviour: ScrollBehaviour) -> bool {
        self.playing
            .is_some_and(|playing| playing.behaviour == behaviour)
    }

    /// Moves the element, and notes where it went so its scroll event
    /// counts as the list's own.
    fn jump(&mut self, element: &mut impl ScrollElement, scroll_top: f64) -> f64 {
        let reached = element.jump_to(scroll_top);
        self.ignore_scroll_to_top = Some(reached);
        reached
    }

    /// Starts a scroll, as `scrollToBottom`, unless one of the same
    /// behaviour plays and the request joins it.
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
    /// Plays one animation frame of the run, as a frame of
    /// use-stick-to-bottom's `next`. `resize` is the behaviour of the
    /// scroll that takes over when the run ends short of the bottom.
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

    /// Moves the element one step closer to the bottom: at once, or by the
    /// spring's speed over the frame.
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
        // A move smaller than the element can take adds up until it can.
        let has_moved = reached != scroll_top;
        if has_moved {
            stick.accumulated = 0.0;
        }
    }
}
