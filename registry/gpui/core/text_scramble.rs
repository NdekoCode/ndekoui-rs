use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::motion::{Carry, InViewOptions, use_ancestor_activity, use_in_view_within};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::seeded::hash_of;
use ndekoui_gpui::time::{Ticker, now_ms};

const DEFAULT_CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextScrambleAs {
    #[default]
    P,
    Span,
}

#[derive(Clone)]
struct ScramblePlan {
    text: SharedString,
    characters: Vec<char>,
    duration: f64,
    speed: f64,
    should_reduce_motion: bool,
    on_complete: Option<EventHandler<()>>,
}

impl ScramblePlan {
    fn tell_complete(&self) {
        if let Some(on_complete) = &self.on_complete {
            on_complete.call(());
        }
    }
}

#[derive(Clone, Copy)]
struct Scramble {
    plan: CopyValue<ScramblePlan>,
    shown: Signal<Option<String>>,
    is_running: CopyValue<bool>,
}

impl Scramble {
    fn start(self) {
        let is_running = *self.is_running.peek();
        if is_running {
            return;
        }
        let plan = self.plan.peek().clone();
        if plan.should_reduce_motion {
            plan.tell_complete();
            return;
        }
        self.is_running.set(true);
        spawn(self.play(plan));
    }

    async fn play(self, plan: ScramblePlan) {
        let steps = plan.duration / plan.speed;
        let interval_ms = plan.speed * MILLISECONDS_PER_SECOND;
        let mut ticker = Ticker::every_ms(interval_ms as u64);
        let mut step = 0.0;
        while ticker.next().await {
            let progress = step / steps;
            let scrambled = scrambled_text_of(&plan.text, progress, &plan.characters);
            self.shown.set(Some(scrambled));
            step += 1.0;
            if step > steps {
                break;
            }
        }
        self.shown.set(None);
        self.is_running.set(false);
        plan.tell_complete();
    }
}

fn random_character_of(characters: &[char], index: usize) -> Option<char> {
    let seed = format!("{index}-{}", now_ms());
    let hash = hash_of(&seed) as usize;
    let place = hash.checked_rem(characters.len())?;
    characters.get(place).copied()
}

fn scrambled_text_of(text: &str, progress: f64, characters: &[char]) -> String {
    let count = text.chars().count();
    let settled_count = progress * count as f64;
    let mut scrambled = String::new();
    for (index, character) in text.chars().enumerate() {
        let is_space = character == ' ';
        let is_settled = settled_count > index as f64;
        let stays = is_space || is_settled;
        if stays {
            scrambled.push(character);
            continue;
        }
        let drawn = random_character_of(characters, index);
        scrambled.push(drawn.unwrap_or(character));
    }
    scrambled
}

fn words_of(text: &str) -> Vec<Vec<(usize, char)>> {
    let mut words = Vec::new();
    let mut word = Vec::new();
    for (index, character) in text.chars().enumerate() {
        if character == ' ' {
            words.push(word);
            word = Vec::new();
            continue;
        }
        word.push((index, character));
    }
    words.push(word);
    words
}

/// Each letter keeps the width of the settled one, so the line never moves.
fn stable_letters(text: &str, shown: &str) -> impl IntoElement {
    let shown: Vec<char> = shown.chars().collect();
    let mut row = div().flex().flex_wrap();
    for (word_index, word) in words_of(text).into_iter().enumerate() {
        if word_index > 0 {
            row = row.child(" ");
        }
        let mut letters = div().flex();
        for (index, character) in word {
            let shown_character = shown.get(index).copied().unwrap_or(character);
            let over = div()
                .absolute()
                .inset_0()
                .flex()
                .justify_center()
                .child(shown_character.to_string());
            let letter = div()
                .relative()
                .child(div().invisible().child(character.to_string()))
                .child(over);
            letters = letters.child(letter);
        }
        row = row.child(letters);
    }
    row
}

pub struct TextScramble {
    key: Key,
    text: SharedString,
    duration: f64,
    speed: f64,
    character_set: SharedString,
    r#as: TextScrambleAs,
    look: Look,
    trigger: bool,
    start_on_view: bool,
    replay_on_hover: bool,
    delay: f64,
    stable_width: bool,
    on_scramble_complete: Option<EventHandler<()>>,
    on_hover_start: Option<EventHandler<()>>,
}

component!(TextScramble);
ndekoui_gpui::default_new!(TextScramble);

impl TextScramble {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: SharedString::default(),
            duration: 0.8,
            speed: 0.04,
            character_set: SharedString::from(DEFAULT_CHARACTERS),
            r#as: TextScrambleAs::default(),
            look: Look::new(),
            trigger: true,
            start_on_view: false,
            replay_on_hover: false,
            delay: 0.0,
            stable_width: false,
            on_scramble_complete: None,
            on_hover_start: None,
        }
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn duration(mut self, duration: f64) -> Self {
        self.duration = duration;
        self
    }

    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }

    pub fn character_set(mut self, character_set: impl Into<SharedString>) -> Self {
        self.character_set = character_set.into();
        self
    }

    pub fn r#as(mut self, element: TextScrambleAs) -> Self {
        self.r#as = element;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn trigger(mut self, trigger: bool) -> Self {
        self.trigger = trigger;
        self
    }

    pub fn start_on_view(mut self, start_on_view: bool) -> Self {
        self.start_on_view = start_on_view;
        self
    }

    pub fn replay_on_hover(mut self, replay_on_hover: bool) -> Self {
        self.replay_on_hover = replay_on_hover;
        self
    }

    pub fn delay(mut self, delay: f64) -> Self {
        self.delay = delay;
        self
    }

    pub fn stable_width(mut self, stable_width: bool) -> Self {
        self.stable_width = stable_width;
        self
    }

    pub fn on_scramble_complete(mut self, handler: impl Fn(()) + 'static) -> Self {
        self.on_scramble_complete = Some(Callback::new(handler));
        self
    }

    pub fn on_hover_start(mut self, handler: impl Fn(()) + 'static) -> Self {
        self.on_hover_start = Some(Callback::new(handler));
        self
    }
}

impl RenderOnce for TextScramble {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let current_plan = ScramblePlan {
            text: self.text.clone(),
            characters: self.character_set.chars().collect(),
            duration: self.duration,
            speed: self.speed,
            should_reduce_motion: use_prefers_reduced_motion(cx),
            on_complete: self.on_scramble_complete,
        };
        let scramble = Scramble {
            plan: use_hook(window, cx, || CopyValue::new(current_plan.clone())),
            shown: use_signal(window, cx, || None),
            is_running: use_hook(window, cx, || CopyValue::new(false)),
        };
        scramble.plan.set(current_plan);
        let options = InViewOptions {
            once: true,
            ..InViewOptions::default()
        };
        let view = use_in_view_within(window, cx, options);
        let is_waiting_for_view = self.start_on_view && !view.is_in_view();
        let should_start = self.trigger && !is_waiting_for_view;
        let latest = (should_start, self.delay);
        let start = use_signal(window, cx, || latest);
        let is_same_start = *start.peek() == latest;
        if !is_same_start {
            start.set(latest);
        }
        use_cleanup_effect(window, cx, move || {
            let (should_start, delay) = start.get();
            if !should_start {
                return;
            }
            if delay <= 0.0 {
                scramble.start();
                return;
            }
            let delay_ms = delay * MILLISECONDS_PER_SECOND;
            let timeout = start_timeout(move || scramble.start(), delay_ms as u64);
            on_cleanup(move || timeout.clear());
        });
        let activity = use_ancestor_activity(window, cx, self.replay_on_hover);
        use_effect(window, cx, move || {
            if activity.is_hovered.get() {
                scramble.start();
            }
        });
        use_effect(window, cx, move || {
            if activity.is_focused.get() {
                scramble.start();
            }
        });
        let shown = scramble.shown.get();
        let shown_text = shown.unwrap_or_else(|| self.text.to_string());
        let letters = if self.stable_width {
            stable_letters(&self.text, &shown_text).into_any_element()
        } else {
            div().child(shown_text).into_any_element()
        };
        let mut role = Role::Paragraph;
        if self.r#as == TextScrambleAs::Span {
            role = Role::Label;
        }
        let on_hover_start = self.on_hover_start;
        let hover = move |is_over: &bool, _: &mut Window, _: &mut App| {
            let started = on_hover_start.as_ref().filter(|_| *is_over);
            if let Some(on_hover_start) = started {
                on_hover_start.call(());
            }
        };
        div()
            .id("text-scramble")
            .role(role)
            .aria_label(self.text)
            .on_hover(hover)
            .look(self.look)
            .child(letters)
            .carried(view)
            .carried(activity)
    }
}
