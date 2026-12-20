pub const TYPING_START_AFTER_MS: f64 = 400.0;

pub const TYPING_CHARACTER_MS: f64 = 42.0;

pub const IN_VIEW_AMOUNT: f64 = 0.3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoplayState {
    pub is_enabled: bool,
    pub is_taken_over: bool,
    pub should_reduce_motion: bool,
    pub is_in_view: bool,
    pub is_visible: bool,
    pub is_gate_open: bool,
}

impl AutoplayState {
    pub fn is_autoplaying(&self) -> bool {
        let is_not_taken_over = !self.is_taken_over;
        let allows_motion = !self.should_reduce_motion;
        let is_running = self.is_enabled && is_not_taken_over;
        is_running && allows_motion
    }

    pub fn is_its_turn(&self) -> bool {
        let is_on_screen = self.is_in_view && self.is_visible;
        is_on_screen && self.is_gate_open
    }

    pub fn should_play(&self) -> bool {
        let is_autoplaying = self.is_autoplaying();
        let is_its_turn = self.is_its_turn();
        is_autoplaying && is_its_turn
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PendingStep {
    pub remaining: f64,
    pub scheduled_at: f64,
}

impl PendingStep {
    pub fn wait_of(saved: Option<PendingStep>, delay: f64) -> f64 {
        let Some(saved) = saved else {
            return delay;
        };
        saved.remaining
    }

    pub fn scheduled(remaining: f64, now: f64) -> Self {
        Self {
            remaining,
            scheduled_at: now,
        }
    }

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypingOptions {
    pub start_after: f64,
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

#[derive(Clone, Debug, PartialEq)]
pub struct TypedStep {
    pub after: f64,
    pub typed: String,
}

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
