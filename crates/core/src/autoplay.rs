//! A piece's own demonstration, played step by step while it is on screen,
//! as ndekoui's `useAutoplay`: the rules both flavours share.
//!
//! - when it plays: [`AutoplayState`];
//! - how a step that was waiting holds its place off screen and takes up
//!   again where it stopped: [`PendingStep`];
//! - the steps that type a text one character at a time: [`typing_texts`].

/// How long the piece waits before it plays once its first step, when
/// its options name no other wait.
pub const TYPING_START_AFTER_MS: f64 = 400.0;

/// How long the piece waits between two typed characters, when its options
/// name no other wait.
pub const TYPING_CHARACTER_MS: f64 = 42.0;

/// The share of the piece that must be on screen for it to play, as
/// motion's `useInView` with `amount: 0.3`.
pub const IN_VIEW_AMOUNT: f64 = 0.3;

/// What decides whether the piece plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoplayState {
    /// The caller lets it play.
    pub is_enabled: bool,
    /// A person pressed, typed or moved the keyboard focus inside it.
    pub is_taken_over: bool,
    /// The page asks for reduced motion.
    pub should_reduce_motion: bool,
    /// Enough of it is on screen.
    pub is_in_view: bool,
    /// The page's tab shows.
    pub is_visible: bool,
    /// The page lets it play now, when several pieces play in turn.
    pub is_gate_open: bool,
}

impl AutoplayState {
    /// Whether the demonstration still runs: enabled, not taken over, and
    /// the page does not ask for reduced motion. A piece shows its
    /// demonstration's cues, such as a caret, while it is true.
    pub fn is_autoplaying(&self) -> bool {
        let is_not_taken_over = !self.is_taken_over;
        let allows_motion = !self.should_reduce_motion;
        let is_running = self.is_enabled && is_not_taken_over;
        is_running && allows_motion
    }

    /// Whether the piece's turn has come: on screen, in a tab that shows,
    /// under an open gate.
    pub fn is_its_turn(&self) -> bool {
        let is_on_screen = self.is_in_view && self.is_visible;
        is_on_screen && self.is_gate_open
    }

    /// Whether the next step's timer runs now.
    pub fn should_play(&self) -> bool {
        let is_autoplaying = self.is_autoplaying();
        let is_its_turn = self.is_its_turn();
        is_autoplaying && is_its_turn
    }
}

/// The step the piece waits to play: how long was left when it was
/// scheduled, and when that was, in milliseconds of the page's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingStep {
    pub remaining: f64,
    pub scheduled_at: f64,
}

impl PendingStep {
    /// The wait before the next step: what was left of a step that held its
    /// place, else the step's own `delay`.
    pub fn wait_of(saved: Option<PendingStep>, delay: f64) -> f64 {
        let Some(saved) = saved else {
            return delay;
        };
        saved.remaining
    }

    /// The step scheduled `now` after a wait of `remaining`.
    pub fn scheduled(remaining: f64, now: f64) -> Self {
        Self {
            remaining,
            scheduled_at: now,
        }
    }

    /// The step held `now`: what is left of its wait, never below zero.
    /// It keeps when it was scheduled, as ndekoui does.
    pub fn held_at(self, now: f64) -> Self {
        let spent = now - self.scheduled_at;
        let left = self.remaining - spent;
        let remaining = left.max(0.0);
        Self {
            remaining,
            scheduled_at: self.scheduled_at,
        }
    }
}

/// The waits of typing steps, as ndekoui's `TypingOptions`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypingOptions {
    /// Milliseconds before the first character.
    pub start_after: f64,
    /// Milliseconds between two characters.
    pub character_ms: f64,
}

impl Default for TypingOptions {
    fn default() -> Self {
        Self {
            start_after: TYPING_START_AFTER_MS,
            character_ms: TYPING_CHARACTER_MS,
        }
    }
}

/// A typing step: its wait, and the text typed so far once it plays.
#[derive(Clone, Debug, PartialEq)]
pub struct TypedStep {
    pub after: f64,
    pub typed: String,
}

/// One step per character of `text`, so a field fills the way a person
/// types into it, as ndekoui's `typingSteps`. A character is a Unicode
/// scalar value, as `Array.from` splits a string.
pub fn typing_texts(text: &str, options: TypingOptions) -> Vec<TypedStep> {
    let mut steps = Vec::new();
    let mut typed = String::new();
    for (index, character) in text.chars().enumerate() {
        typed.push(character);
        let after = delay_of_character(index, options);
        let step = TypedStep {
            after,
            typed: typed.clone(),
        };
        steps.push(step);
    }
    steps
}

fn delay_of_character(index: usize, options: TypingOptions) -> f64 {
    let is_first = index == 0;
    if is_first {
        return options.start_after;
    }
    options.character_ms
}
