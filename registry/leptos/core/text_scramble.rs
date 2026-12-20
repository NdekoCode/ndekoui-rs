use leptos::attr::custom::custom_attribute;
use leptos::html::Span;
use leptos::prelude::*;
use leptos::web_sys::PointerEvent;
use ndekoui_leptos::effect::{Timer, start_interval, start_timeout};
use ndekoui_leptos::motion::use_ancestor_activity;
use ndekoui_leptos::seeded::hash_of;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::use_seen;

const DEFAULT_CHARACTERS: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

const TOUCH: &str = "touch";

/// The element `TextScramble` draws, as its `as` prop.
#[allow(dead_code, reason = "an app draws only some of the elements")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextScrambleAs {
    #[default]
    P,
    Span,
}

/// A run of the scramble, and what it reads.
#[derive(Clone, Copy)]
struct Scramble {
    text: Signal<String>,
    shown: RwSignal<String>,
    characters: StoredValue<Vec<char>>,
    duration: f64,
    speed: f64,
    should_reduce_motion: Signal<bool>,
    on_complete: Option<Callback<()>>,
    step: StoredValue<u32>,
    timer: StoredValue<Option<Timer>>,
}

impl Scramble {
    /// Scrambles the text and settles it from its first letter to its last.
    /// A run under way goes on.
    fn start(self) {
        let is_running = self.timer.with_value(Option::is_some);
        if is_running {
            return;
        }
        if self.should_reduce_motion.get_untracked() {
            self.tell_complete();
            return;
        }
        self.step.set_value(0);
        let interval_ms = self.speed * MILLISECONDS_PER_SECOND;
        let timer = start_interval(move || self.draw(), interval_ms as u64);
        self.timer.set_value(Some(timer));
    }

    fn draw(self) {
        let steps = self.duration / self.speed;
        let step = f64::from(self.step.get_value());
        let progress = step / steps;
        let scrambled = self.text.with_untracked(|text| {
            self.characters
                .with_value(|characters| scrambled_text_of(text, progress, characters))
        });
        self.shown.set(scrambled);
        self.step.update_value(|step| *step += 1);
        let next_step = step + 1.0;
        if next_step > steps {
            self.finish();
        }
    }

    fn finish(self) {
        self.stop();
        let text = self.text.get_untracked();
        self.shown.set(text);
        self.tell_complete();
    }

    fn stop(self) {
        let timer = self.timer.try_update_value(Option::take);
        if let Some(timer) = timer.flatten() {
            timer.clear();
        }
    }

    fn tell_complete(self) {
        if let Some(on_complete) = self.on_complete {
            on_complete.run(());
        }
    }
}

/// A character of the set, drawn from the time and the place it goes to.
fn random_character_of(characters: &[char], index: usize) -> Option<char> {
    let seed = format!("{index}-{}", now_ms());
    let hash = hash_of(&seed) as usize;
    let place = hash.checked_rem(characters.len())?;
    characters.get(place).copied()
}

/// The text with its first letters settled, as far as `progress` goes, and
/// the others drawn from the set. Spaces stay.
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

/// The words of the text, each letter with its place in the text.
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

/// Each character keeps the width of its final letter, so the line never
/// shifts while it scrambles.
fn stable_letters(text: &str, shown: RwSignal<String>) -> impl IntoView + use<> {
    let mut words = Vec::new();
    for (word_index, word) in words_of(text).into_iter().enumerate() {
        let mut cells = Vec::new();
        for (index, character) in word {
            let shown_character = move || {
                let shown = shown.with(|shown| shown.chars().nth(index));
                shown.unwrap_or(character).to_string()
            };
            cells.push(view! {
                <span class="inline-grid">
                    <span class="invisible col-start-1 row-start-1">{character.to_string()}</span>
                    <span class="col-start-1 row-start-1 text-center">{shown_character}</span>
                </span>
            });
        }
        words.push(view! {
            {leading_space_of(word_index)}
            <span class="whitespace-nowrap">{cells}</span>
        });
    }
    words
}

/// A text whose letters run through random characters, then settle from the
/// first to the last. Screen readers hear the whole text. Under reduced
/// motion the text shows at once.
#[component]
pub fn TextScramble(
    /// The text to show.
    #[prop(into)]
    text: Signal<String>,
    /// How long the text takes to settle, in seconds.
    #[prop(default = 0.8)]
    duration: f64,
    /// How long each random character shows, in seconds.
    #[prop(default = 0.04)]
    speed: f64,
    /// The characters the letters run through.
    #[prop(into, default = DEFAULT_CHARACTERS.to_string())]
    character_set: String,
    /// `Span` keeps the markup valid inside a button or a link.
    #[prop(optional)]
    r#as: TextScrambleAs,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Scrambles the text each time it turns true.
    #[prop(into, default = Signal::stored(true))]
    trigger: Signal<bool>,
    /// Waits for the text to be on screen.
    #[prop(optional)]
    start_on_view: bool,
    /// Scrambles the text again when the link or button around it is
    /// hovered, or focused with the keyboard.
    #[prop(optional)]
    replay_on_hover: bool,
    /// How long the text waits before it scrambles, in seconds.
    #[prop(optional)]
    delay: f64,
    /// Keeps the width of each final letter, so the line never shifts.
    #[prop(optional)]
    stable_width: bool,
    /// Called once the text has settled.
    #[prop(into, optional)]
    on_scramble_complete: Option<Callback<()>>,
    /// Called when a mouse or a pen comes over the text.
    #[prop(into, optional)]
    on_hover_start: Option<Callback<()>>,
) -> impl IntoView {
    let face = NodeRef::<Span>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_seen = use_seen(face);
    let shown = RwSignal::new(text.get_untracked());
    let scramble = Scramble {
        text,
        shown,
        characters: StoredValue::new(character_set.chars().collect()),
        duration,
        speed,
        should_reduce_motion,
        on_complete: on_scramble_complete,
        step: StoredValue::new(0),
        timer: StoredValue::new(None),
    };
    let should_start = Memo::new(move |_| {
        let is_waiting_for_view = start_on_view && !is_seen.get();
        trigger.get() && !is_waiting_for_view
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| shown.set(text.get()));
    Effect::new(move |_| {
        if !should_start.get() {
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
    let activity = use_ancestor_activity(face, Signal::stored(replay_on_hover));
    Effect::new(move |_| {
        if activity.is_hovered.get() {
            scramble.start();
        }
    });
    Effect::new(move |_| {
        if activity.is_focused.get() {
            scramble.start();
        }
    });
    on_cleanup(move || scramble.stop());

    let hover = move |event: PointerEvent| {
        let is_touch = event.pointer_type() == TOUCH;
        if is_touch {
            return;
        }
        if let Some(on_hover_start) = on_hover_start {
            on_hover_start.run(());
        }
    };
    let letters = move || {
        if stable_width {
            return text.with(|text| stable_letters(text, shown)).into_any();
        }
        let shown_text = move || shown.get();
        shown_text.into_any()
    };
    let content = view! {
        <span class="sr-only">{move || text.get()}</span>
        <span node_ref=face aria-hidden="true">
            {letters}
        </span>
    };
    let root_class = move || class.get();

    match r#as {
        TextScrambleAs::Span => view! {
            <span {..custom_attribute("class", root_class)} on:pointerenter=hover>
                {content}
            </span>
        }
        .into_any(),
        TextScrambleAs::P => view! {
            <p {..custom_attribute("class", root_class)} on:pointerenter=hover>
                {content}
            </p>
        }
        .into_any(),
    }
}
