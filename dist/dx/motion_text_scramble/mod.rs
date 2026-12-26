use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::motion::use_ancestor_activity;
use ndekoui_dioxus::seeded::hash_of;
use ndekoui_dioxus::time::{Ticker, now_ms};
use ndekoui_dioxus::use_prefers_reduced_motion;

const DEFAULT_CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

const TOUCH: &str = "touch";

#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextScrambleAs {
    #[default]
    P,
    Span,
}

#[derive(Clone)]
struct ScramblePlan {
    text: String,
    characters: Vec<char>,
    duration: f64,
    speed: f64,
    should_reduce_motion: bool,
    on_complete: Option<EventHandler<()>>,
}

impl ScramblePlan {
    fn tell_complete(&self) {
        if let Some(on_complete) = self.on_complete {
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
        let mut running = self.is_running;
        running.set(true);
        spawn(self.play(plan));
    }

    async fn play(self, plan: ScramblePlan) {
        let mut shown = self.shown;
        let steps = plan.duration / plan.speed;
        let interval_ms = plan.speed * MILLISECONDS_PER_SECOND;
        let mut ticker = Ticker::every_ms(interval_ms as u64);
        let mut step = 0.0;
        while ticker.next().await {
            let progress = step / steps;
            let scrambled = scrambled_text_of(&plan.text, progress, &plan.characters);
            shown.set(Some(scrambled));
            step += 1.0;
            if step > steps {
                break;
            }
        }
        shown.set(None);
        let mut running = self.is_running;
        running.set(false);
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

fn leading_space_of(word_index: usize) -> Option<&'static str> {
    if word_index == 0 {
        return None;
    }
    Some(" ")
}

fn stable_letters(text: &str, shown: &str) -> Element {
    let shown: Vec<char> = shown.chars().collect();
    let shown_character = |index: usize, character: char| {
        let shown_character = shown.get(index);
        shown_character.copied().unwrap_or(character)
    };

    rsx! {
        for (word_index, word) in words_of(text).into_iter().enumerate() {
            {leading_space_of(word_index)}
            span { class: "whitespace-nowrap",
                for (index, character) in word {
                    span { key: "{index}", class: "inline-grid",
                        span { class: "invisible col-start-1 row-start-1", "{character}" }
                        span { class: "col-start-1 row-start-1 text-center",
                            "{shown_character(index, character)}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn TextScramble(
    #[props(into)] text: String,
    #[props(default = 0.8)] duration: f64,
    #[props(default = 0.04)] speed: f64,
    #[props(into, default = DEFAULT_CHARACTERS.to_string())] character_set: String,
    #[props(default)] r#as: TextScrambleAs,
    #[props(into)] class: Option<String>,
    #[props(default = true)] trigger: bool,
    #[props(default)] start_on_view: bool,
    #[props(default)] replay_on_hover: bool,
    #[props(default)] delay: f64,
    #[props(default)] stable_width: bool,
    on_scramble_complete: Option<EventHandler<()>>,
    on_hover_start: Option<EventHandler<()>>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_seen = use_signal(|| false);
    let shown = use_signal(|| None::<String>);
    let is_running = use_hook(|| CopyValue::new(false));
    let current_plan = ScramblePlan {
        text: text.clone(),
        characters: character_set.chars().collect(),
        duration,
        speed,
        should_reduce_motion: should_reduce_motion(),
        on_complete: on_scramble_complete,
    };
    let mut plan = use_hook(|| CopyValue::new(current_plan.clone()));
    plan.set(current_plan);
    let scramble = Scramble {
        plan,
        shown,
        is_running,
    };
    let is_waiting_for_view = start_on_view && !is_seen();
    let should_start = trigger && !is_waiting_for_view;
    let start = use_reactive((&should_start, &delay), move |(should_start, delay)| {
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
    use_cleanup_effect(start);
    let activity = use_ancestor_activity(replay_on_hover);
    use_effect(move || {
        let is_hovered = activity.is_hovered;
        if is_hovered() {
            scramble.start();
        }
    });
    use_effect(move || {
        let is_focused = activity.is_focused;
        if is_focused() {
            scramble.start();
        }
    });

    let hover = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        if let Some(on_hover_start) = on_hover_start {
            on_hover_start.call(());
        }
    };
    let see = move |event: VisibleEvent| {
        let is_visible = event.is_intersecting().unwrap_or(false);
        let is_first_time = is_visible && !*is_seen.peek();
        if is_first_time {
            is_seen.set(true);
        }
    };
    let shown_text = shown().unwrap_or_else(|| text.clone());
    let mut letters = rsx! { "{shown_text}" };
    if stable_width {
        letters = stable_letters(&text, &shown_text);
    }
    let content = rsx! {
        span { class: "sr-only", "{text}" }
        span {
            "aria-hidden": "true",
            "data-ndekoui-ancestor": activity.mark(),
            onmounted: move |event| activity.on_mounted(event),
            onvisible: see,
            {letters}
        }
    };

    match r#as {
        TextScrambleAs::Span => rsx! {
            span { class, onpointerenter: hover, {content} }
        },
        TextScrambleAs::P => rsx! {
            p { class, onpointerenter: hover, {content} }
        },
    }
}
