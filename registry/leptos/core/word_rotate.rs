use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_interval;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;
use ndekoui_leptos::visibility::{use_document_visible, use_in_view};

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

/// The way the drum turns: `Up` brings the next phrase from below.
pub use ndekoui_leptos::motion::WordRollDirection as WordRotateDirection;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const TURN_IN: Transition = Transition::tween(0.5, EASE_OUT_STRONG);

const TURN_OUT: Transition = Transition::tween(0.35, EASE_OUT_STRONG);

/// The leaving phrase fades out before it has turned away.
const TURN_OUT_FADE: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const FADE_OUT: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const FACING: &str = "translateY(0%) rotateX(0deg)";

const LOWER_SIDE: &str = "translateY(55%) rotateX(-70deg)";

const UPPER_SIDE: &str = "translateY(-55%) rotateX(70deg)";

const BLURRED: &str = "blur(4px)";

const SHARP: &str = "blur(0px)";

const LOWER: &[(&str, &str)] = &[("transform", LOWER_SIDE), ("filter", BLURRED)];

const UPPER: &[(&str, &str)] = &[("transform", UPPER_SIDE), ("filter", BLURRED)];

const SHOWN: Target = Target {
    opacity: Some(1.0),
    css: &[("transform", FACING), ("filter", SHARP)],
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// Under reduced motion, the phrases fade into each other in place.
const FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: FADE_IN,
    delay: 0.0,
    exit_transition: FADE_OUT,
    exit_delay: 0.0,
};

/// How long each phrase stays, in seconds, when `interval` is not given.
const DEFAULT_INTERVAL: f64 = 2.5;

/// The drum counts as on screen as soon as any part of it shows.
const ON_SCREEN_SHARE: f64 = 0.0;

const ROOT_CLASS: &str = "inline-flex items-baseline";

/// The phrase the drum faces, and its place in the list.
#[derive(Clone, PartialEq)]
struct ShownWord {
    index: usize,
    text: String,
}

fn key_of_shown(shown: &ShownWord) -> usize {
    shown.index
}

/// The side the next phrase turns in from.
fn arriving_side_of(direction: WordRotateDirection) -> &'static [(&'static str, &'static str)] {
    if direction == WordRotateDirection::Down {
        return UPPER;
    }
    LOWER
}

/// The side the last phrase turns away to.
fn leaving_side_of(direction: WordRotateDirection) -> &'static [(&'static str, &'static str)] {
    if direction == WordRotateDirection::Down {
        return LOWER;
    }
    UPPER
}

fn arriving_look_of(direction: WordRotateDirection) -> Target {
    let css = arriving_side_of(direction);
    Target {
        opacity: Some(0.0),
        css,
        ..Target::NONE
    }
}

fn leaving_look_of(direction: WordRotateDirection) -> Target {
    let css = leaving_side_of(direction);
    Target {
        opacity: Some(0.0),
        opacity_transition: Some(TURN_OUT_FADE),
        css,
        ..Target::NONE
    }
}

/// The phrases sit on a drum: the next one turns in from one side while
/// the last one turns away, or they fade under reduced motion.
fn motion_of(direction: WordRotateDirection, should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE;
    }
    let initial = arriving_look_of(direction);
    let exit = leaving_look_of(direction);
    PresenceMotion {
        initial,
        animate: SHOWN,
        exit,
        transition: TURN_IN,
        delay: 0.0,
        exit_transition: TURN_OUT,
        exit_delay: 0.0,
    }
}

/// The place of the phrase the drum faces: `index` wraps round the list.
fn current_index_of(index: usize, count: usize) -> usize {
    let slot_count = count.max(1);
    index % slot_count
}

fn next_index_of(index: usize, count: usize) -> usize {
    let current = current_index_of(index, count);
    let following = current + 1;
    following % count
}

fn word_at(words: &[String], index: usize) -> String {
    let word = words.get(index);
    word.cloned().unwrap_or_default()
}

fn interval_ms_of(seconds: f64) -> u64 {
    let milliseconds = seconds * 1000.0;
    milliseconds.round() as u64
}

/// The sentence screen readers hear: `accessible_text`, or every phrase.
fn spoken_text_of(words: &[String], accessible_text: Option<String>) -> String {
    if let Some(accessible_text) = accessible_text {
        return accessible_text;
    }
    words.join(", ")
}

/// Phrases on a drum that turns on a timer: the next one turns in from one
/// side while the last one turns away, and the sentence around them slides
/// to the new width. The drum holds under the pointer, off screen and in a
/// hidden tab. Screen readers hear every phrase once, and under reduced
/// motion the phrases fade into each other in place.
#[component]
pub fn WordRotate(
    /// The phrases, in the order the drum shows them.
    #[prop(into)]
    words: Signal<Vec<String>>,
    /// How long each phrase stays before the next one turns in, in seconds.
    #[prop(into, default = Signal::stored(DEFAULT_INTERVAL))]
    interval: Signal<f64>,
    /// The way the drum turns. `Up` brings the next phrase from below.
    #[prop(into, optional)]
    direction: Signal<WordRotateDirection>,
    /// Holds the drum on its phrase, for example under reduced motion.
    #[prop(into, optional)]
    paused: Signal<bool>,
    /// Holds the drum while the pointer is over it.
    #[prop(into, default = Signal::stored(true))]
    pause_on_hover: Signal<bool>,
    /// Called with the place of each new phrase.
    #[prop(into, optional)]
    on_index_change: Option<Callback<usize>>,
    /// The sentence read by screen readers instead of the phrases.
    #[prop(into, optional)]
    accessible_text: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_in_view = use_in_view(root, ON_SCREEN_SHARE);
    let is_document_visible = use_document_visible();
    let index = RwSignal::new(0_usize);
    let is_hovered = RwSignal::new(false);
    let count = Memo::new(move |_| words.with(Vec::len));
    let current_index = Memo::new(move |_| current_index_of(index.get(), count.get()));
    let is_turning = Memo::new(move |_| {
        let has_several_words = count.get() > 1;
        let is_held_by_pointer = pause_on_hover.get() && is_hovered.get();
        let is_on_screen = is_in_view.get() && is_document_visible.get();
        let is_held = paused.get() || is_held_by_pointer;
        has_several_words && is_on_screen && !is_held
    });
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !is_turning.get() {
            return;
        }
        let interval_ms = interval_ms_of(interval.get());
        let turn_to_next = move || {
            let next = next_index_of(index.get_untracked(), count.get_untracked());
            index.set(next);
            if let Some(on_index_change) = on_index_change {
                on_index_change.run(next);
            }
        };
        let timer = start_interval(turn_to_next, interval_ms);
        on_cleanup(move || timer.clear());
    });
    let shown = Memo::new(move |_| {
        let index = current_index.get();
        let text = words.with(|words| word_at(words, index));
        ShownWord { index, text }
    });
    let swap = use_swap(shown, key_of_shown);
    let motion = Signal::derive(move || {
        let turn_direction = direction.get();
        let reduces_motion = should_reduce_motion.get();
        motion_of(turn_direction, reduces_motion)
    });
    let has_words = move || count.get() > 0;
    let root_class = move || {
        let caller_class = class.get().unwrap_or_default();
        cn(&[ROOT_CLASS, &caller_class])
    };
    let spoken_text = move || {
        let accessible = accessible_text.get();
        words.with(|words| spoken_text_of(words, accessible))
    };

    view! {
        <Show when=has_words>
            <span
                node_ref=root
                on:pointerenter=move |_| is_hovered.set(true)
                on:pointerleave=move |_| is_hovered.set(false)
                class=root_class
            >
                <span class="sr-only">{spoken_text}</span>
                <AnimatedSize
                    r#as=AnimatedSizeAs::Span
                    axis=SizeAxis::Width
                    aria_hidden="true"
                    content_class="relative [perspective:4em]"
                >
                    <For each=move || swap.rows() key=|row| row.key let:row>
                        <DrumFace presence=row.presence motion=motion word=row.item.text />
                    </For>
                </AnimatedSize>
            </span>
        </Show>
    }
}

/// One phrase on the drum, turning in and away.
#[component]
fn DrumFace(presence: PresenceRow, motion: Signal<PresenceMotion>, word: String) -> impl IntoView {
    let presence = use_row_presence(presence, motion);

    view! {
        <span
            class="block whitespace-nowrap"
            style=move || presence.style()
            node_ref=presence.node()
        >
            {word}
        </span>
    }
}
