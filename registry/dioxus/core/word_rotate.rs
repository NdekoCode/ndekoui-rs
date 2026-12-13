use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::effect::{Timer, start_interval};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;
use ndekoui_dioxus::visibility::use_document_visible;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};

/// The way the drum turns: `Up` brings the next phrase from below.
pub use ndekoui_dioxus::motion::WordRollDirection as WordRotateDirection;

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

const ROOT_CLASS: &str = "inline-flex items-baseline";

/// Where the script takes the mark of the drum it watches.
const MARK_SLOT: &str = "__MARK__";

/// What tells the script the drum goes away.
const CLOSE: &str = "close";

/// Sends whether any part of the drum is on screen, as motion's
/// `useInView` reads it, each time that changes. The script runs in the
/// page, since Dioxus desktop and mobile run Rust outside the webview.
const WATCH: &str = r#"
await new Promise(requestAnimationFrame);
const element = document.querySelector(`[data-ndekoui-word-rotate="__MARK__"]`);
if (!element) {
  return;
}
let isInView = false;
function follow(entries) {
  const latest = entries.at(-1);
  if (!latest) {
    return;
  }
  const isIntersecting = latest.isIntersecting;
  if (isIntersecting === isInView) {
    return;
  }
  isInView = isIntersecting;
  dioxus.send(isInView);
}
const observer = new IntersectionObserver(follow);
observer.observe(element);
await dioxus.recv();
observer.disconnect();
"#;

/// The number of the next drum watched.
static NEXT_DRUM: AtomicU64 = AtomicU64::new(0);

/// The phrase the drum faces, and its place in the list.
#[derive(Clone, PartialEq)]
struct ShownWord {
    index: usize,
    text: String,
}

/// Whether the drum is on screen: write `"data-ndekoui-word-rotate":
/// in_view.mark()` on its root and hand the root's `onmounted` event to
/// `on_mounted`.
#[derive(Clone, Copy)]
struct InView {
    number: u64,
    is_mounted: Signal<bool>,
    is_in_view: Signal<bool>,
}

impl InView {
    /// The value of the root's mark. It comes once the root has mounted, so
    /// the server render matches React's.
    fn mark(&self) -> Option<String> {
        let is_mounted = self.is_mounted;
        let has_mounted = is_mounted();
        if !has_mounted {
            return None;
        }
        let number = self.number;
        Some(number.to_string())
    }

    fn on_mounted(&self, _event: MountedEvent) {
        let mut is_mounted = self.is_mounted;
        is_mounted.set(true);
    }

    /// `false` until the root first shows, then it follows the root in and
    /// out of the window, as on the server.
    fn is_in_view(&self) -> bool {
        let is_in_view = self.is_in_view;
        is_in_view()
    }
}

fn next_drum_number() -> u64 {
    NEXT_DRUM.fetch_add(1, Ordering::Relaxed)
}

async fn listen(mut is_in_view: Signal<bool>, mut script: Eval) {
    loop {
        let received = script.recv::<bool>().await;
        match received {
            Ok(in_view) => is_in_view.set(in_view),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// `useInView` on the drum's root: watched once the root has mounted.
fn use_in_view() -> InView {
    let number = use_hook(next_drum_number);
    let is_mounted = use_signal(|| false);
    let is_in_view = use_signal(|| false);
    let watching = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        let is_watching = watching.peek().is_some();
        if !has_mounted || is_watching {
            return;
        }
        let mark = number.to_string();
        let source = WATCH.replace(MARK_SLOT, &mark);
        let script = document::eval(&source);
        let mut kept = watching;
        kept.set(Some(script));
        spawn(listen(is_in_view, script));
    });
    use_drop(move || {
        let script = *watching.peek();
        if let Some(script) = script {
            let _ = script.send(CLOSE);
        }
    });
    InView {
        number,
        is_mounted,
        is_in_view,
    }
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

/// What the running timer was started for: its interval and the number of
/// phrases, or nothing while the drum holds.
fn turn_key_of(is_turning: bool, interval_ms: u64, count: usize) -> Option<(u64, usize)> {
    if !is_turning {
        return None;
    }
    Some((interval_ms, count))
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
    words: Vec<String>,
    /// How long each phrase stays before the next one turns in, in seconds.
    #[props(default = DEFAULT_INTERVAL)]
    interval: f64,
    /// The way the drum turns. `Up` brings the next phrase from below.
    #[props(default)]
    direction: WordRotateDirection,
    /// Holds the drum on its phrase, for example under reduced motion.
    #[props(default)]
    paused: bool,
    /// Holds the drum while the pointer is over it.
    #[props(default = true)]
    pause_on_hover: bool,
    /// Called with the place of each new phrase.
    on_index_change: Option<EventHandler<usize>>,
    /// The sentence read by screen readers instead of the phrases.
    #[props(into)]
    accessible_text: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let in_view = use_in_view();
    let is_document_visible = use_document_visible();
    let mut index = use_signal(|| 0_usize);
    let mut is_hovered = use_signal(|| false);
    let mut turn_key = use_hook(|| CopyValue::new(None::<(u64, usize)>));
    let mut timer = use_hook(|| CopyValue::new(None::<Timer>));
    let count = words.len();
    let current_index = current_index_of(index(), count);
    let has_several_words = count > 1;
    let is_held_by_pointer = pause_on_hover && is_hovered();
    let is_on_screen = in_view.is_in_view() && is_document_visible();
    let is_held = paused || is_held_by_pointer;
    let is_turning = has_several_words && is_on_screen && !is_held;
    let interval_ms = interval_ms_of(interval);
    let key = turn_key_of(is_turning, interval_ms, count);
    let has_new_key = *turn_key.peek() != key;
    if has_new_key {
        let stopped = timer.write().take();
        if let Some(stopped) = stopped {
            stopped.clear();
        }
        turn_key.set(key);
        if key.is_some() {
            let turn_to_next = move || {
                let next = next_index_of(*index.peek(), count);
                index.set(next);
                if let Some(on_index_change) = on_index_change {
                    on_index_change.call(next);
                }
            };
            let started = start_interval(turn_to_next, interval_ms);
            timer.set(Some(started));
        }
    }
    let text = word_at(&words, current_index);
    let shown = ShownWord {
        index: current_index,
        text,
    };
    let swap = use_swap(&shown, key_of_shown);
    let rows = swap.rows();
    let motion = motion_of(direction, should_reduce_motion());
    if count == 0 {
        return rsx! {};
    }
    let spoken_text = spoken_text_of(&words, accessible_text);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);

    rsx! {
        span {
            class: root_class,
            "data-ndekoui-word-rotate": in_view.mark(),
            onmounted: move |event| in_view.on_mounted(event),
            onpointerenter: move |_| is_hovered.set(true),
            onpointerleave: move |_| is_hovered.set(false),
            span { class: "sr-only", "{spoken_text}" }
            AnimatedSize {
                r#as: AnimatedSizeAs::Span,
                axis: SizeAxis::Width,
                aria_hidden: "true",
                content_class: "relative [perspective:4em]",
                for row in rows {
                    DrumFace {
                        key: "{row.key}",
                        presence: row.presence,
                        motion,
                        word: row.item.text,
                    }
                }
            }
        }
    }
}

/// One phrase on the drum, turning in and away.
#[component]
fn DrumFace(presence: PresenceRow, motion: PresenceMotion, word: String) -> Element {
    let presence = use_row_presence(presence, motion);

    rsx! {
        span {
            class: "block whitespace-nowrap",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{word}"
        }
    }
}
