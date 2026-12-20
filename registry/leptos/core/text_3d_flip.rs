use leptos::attr::custom::custom_attribute;
use leptos::html::Span;
use leptos::prelude::*;
use ndekoui_leptos::motion::use_ancestor_activity;
use ndekoui_leptos::{cn, js_sin, use_prefers_reduced_motion};

/// The way the letters turn.
#[allow(dead_code, reason = "an app uses only some of the directions")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Text3DFlipDirection {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

/// The letter that turns first; the others follow from there.
#[allow(dead_code, reason = "an app uses only some of the orders")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Text3DFlipStaggerFrom {
    #[default]
    First,
    Last,
    Center,
    Random,
    /// The letter at this place, spaces left out.
    Index(usize),
}

/// How the two faces of a letter turn, and around what.
struct Turn {
    front: &'static str,
    back: &'static str,
    origin: &'static str,
}

/// A letter, and its place among the letters of the text.
#[derive(Clone, Copy)]
struct Letter {
    character: char,
    index: usize,
}

/// How long a face takes to turn, and how long it waits, in seconds.
struct Timing {
    duration: f64,
    delay: f64,
}

/// How the letters of a text turn.
#[derive(Clone, Copy)]
struct Flip {
    direction: Text3DFlipDirection,
    stagger_from: Text3DFlipStaggerFrom,
    stagger: f64,
    duration: f64,
    is_flipped: Signal<bool>,
    should_reduce_motion: Signal<bool>,
}

/// Which face of a letter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Face {
    Front,
    Back,
}

/// Each letter is the front of a small cube: the axis sits half a line (or
/// half a letter) behind the text, so the face that leaves and the face that
/// arrives turn together like one block.
const VERTICAL_ORIGIN: &str = "50% 50% -0.5lh";

const HORIZONTAL_ORIGIN: &str = "50% 50% -0.3em";

const RESTING: &str = "none";

const EASE_OUT_STRONG: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

const RETURN_SPEED: f64 = 0.7;

const RETURN_STAGGER: f64 = 0.6;

const FADE_MS: u32 = 150;

const FACE_CLASS: &str = "col-start-1 row-start-1 backface-hidden";

const MILLISECONDS_PER_SECOND: f64 = 1000.0;

fn turn_of(direction: Text3DFlipDirection) -> Turn {
    match direction {
        Text3DFlipDirection::Up => Turn {
            front: "rotateX(90deg)",
            back: "rotateX(-90deg)",
            origin: VERTICAL_ORIGIN,
        },
        Text3DFlipDirection::Down => Turn {
            front: "rotateX(-90deg)",
            back: "rotateX(90deg)",
            origin: VERTICAL_ORIGIN,
        },
        Text3DFlipDirection::Left => Turn {
            front: "rotateY(-90deg)",
            back: "rotateY(90deg)",
            origin: HORIZONTAL_ORIGIN,
        },
        Text3DFlipDirection::Right => Turn {
            front: "rotateY(90deg)",
            back: "rotateY(-90deg)",
            origin: HORIZONTAL_ORIGIN,
        },
    }
}

/// The words of the text, each letter with its place, spaces left out.
fn words_of(text: &str) -> Vec<Vec<Letter>> {
    let mut words = Vec::new();
    let mut index = 0;
    for part in text.split(' ') {
        let mut letters = Vec::new();
        for character in part.chars() {
            letters.push(Letter { character, index });
            index += 1;
        }
        words.push(letters);
    }
    words
}

/// A fixed shuffle, so the server and the browser agree on the order.
fn shuffled_rank_of(index: usize, last_index: f64) -> f64 {
    let position = index as f64 + 1.0;
    let angle = position * 12.9898;
    let wave = js_sin(angle) * 43758.5453;
    let fraction = wave - wave.floor();
    let spread = last_index.max(0.0);
    fraction * spread
}

/// How many letters turn before the one at `index`.
fn rank_of(index: usize, count: usize, from: Text3DFlipStaggerFrom) -> f64 {
    let place = index as f64;
    let last_index = count as f64 - 1.0;
    match from {
        Text3DFlipStaggerFrom::First => place,
        Text3DFlipStaggerFrom::Last => last_index - place,
        Text3DFlipStaggerFrom::Center => {
            let middle = last_index / 2.0;
            (place - middle).abs()
        }
        Text3DFlipStaggerFrom::Random => shuffled_rank_of(index, last_index),
        Text3DFlipStaggerFrom::Index(first) => {
            let distance = index.abs_diff(first);
            distance as f64
        }
    }
}

/// The letters turn back faster than they turned.
fn timing_of(rank: f64, is_flipped: bool, flip: &Flip) -> Timing {
    if is_flipped {
        return Timing {
            duration: flip.duration,
            delay: rank * flip.stagger,
        };
    }
    let return_stagger = flip.stagger * RETURN_STAGGER;
    Timing {
        duration: flip.duration * RETURN_SPEED,
        delay: rank * return_stagger,
    }
}

/// `Math.round` of the seconds in milliseconds: a half goes up.
fn milliseconds_of(seconds: f64) -> f64 {
    let milliseconds = seconds * MILLISECONDS_PER_SECOND;
    let lifted = milliseconds + 0.5;
    lifted.floor()
}

/// The transform of a face: at rest while it shows, else turned away.
fn transform_of(face: Face, turn: &Turn, is_flipped: bool) -> &'static str {
    match (face, is_flipped) {
        (Face::Front, true) => turn.front,
        (Face::Back, false) => turn.back,
        _ => RESTING,
    }
}

fn turning_style_of(face: Face, letter: Letter, count: usize, flip: &Flip) -> String {
    let is_flipped = flip.is_flipped.get();
    let turn = turn_of(flip.direction);
    let rank = rank_of(letter.index, count, flip.stagger_from);
    let timing = timing_of(rank, is_flipped, flip);
    let transform = transform_of(face, &turn, is_flipped);
    let origin = turn.origin;
    let duration_ms = milliseconds_of(timing.duration);
    let delay_ms = milliseconds_of(timing.delay);
    format!(
        "transform:{transform};transform-origin:{origin};transition:transform {duration_ms}ms {EASE_OUT_STRONG} {delay_ms}ms"
    )
}

/// Under reduced motion, one face fades into the other.
fn fading_style_of(face: Face, flip: &Flip) -> String {
    let is_back = face == Face::Back;
    let is_shown = flip.is_flipped.get() == is_back;
    let opacity = u8::from(is_shown);
    format!("opacity:{opacity};transition:opacity {FADE_MS}ms {EASE_OUT_STRONG}")
}

fn face_style_of(face: Face, letter: Letter, count: usize, flip: &Flip) -> String {
    if flip.should_reduce_motion.get() {
        return fading_style_of(face, flip);
    }
    turning_style_of(face, letter, count, flip)
}

fn leading_space_of(word_index: usize) -> Option<&'static str> {
    if word_index == 0 {
        return None;
    }
    Some(" ")
}

/// A text whose letters turn like small cubes when the link or button
/// around it is hovered, or focused with the keyboard, or when `flipped`
/// says so. Screen readers hear the text once. Under reduced motion one
/// face fades into the other.
#[component]
pub fn Text3DFlip(
    /// The text to show.
    #[prop(into)]
    text: Signal<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Classes of the face that shows at rest.
    #[prop(into, optional)]
    text_class: MaybeProp<String>,
    /// Classes of the face that shows once the letters have turned.
    #[prop(into, optional)]
    back_class: MaybeProp<String>,
    /// The way the letters turn.
    #[prop(optional)]
    direction: Text3DFlipDirection,
    /// The letter that turns first.
    #[prop(optional)]
    stagger_from: Text3DFlipStaggerFrom,
    /// How long each letter waits after the one before, in seconds.
    #[prop(default = 0.03)]
    stagger: f64,
    /// How long a letter takes to turn, in seconds.
    #[prop(default = 0.5)]
    duration: f64,
    /// Turns the letters from outside. Left out, the link or button around
    /// the text turns them.
    #[prop(into, optional)]
    flipped: MaybeProp<bool>,
) -> impl IntoView {
    let face = NodeRef::<Span>::new();
    let is_listening = Signal::derive(move || flipped.get().is_none());
    let activity = use_ancestor_activity(face, is_listening);
    let is_flipped = Memo::new(move |_| {
        let is_hovered = activity.is_hovered.get();
        let is_focused = activity.is_focused.get();
        let is_active = is_hovered || is_focused;
        flipped.get().unwrap_or(is_active)
    });
    let flip = Flip {
        direction,
        stagger_from,
        stagger,
        duration,
        is_flipped: is_flipped.into(),
        should_reduce_motion: use_prefers_reduced_motion(),
    };
    let front_class = Memo::new(move |_| {
        let caller_class = text_class.get().unwrap_or_default();
        cn(&[FACE_CLASS, &caller_class])
    });
    let turned_class = Memo::new(move |_| {
        let caller_class = back_class.get().unwrap_or_default();
        cn(&[FACE_CLASS, &caller_class])
    });
    let words = move || {
        let words = text.with(|text| words_of(text));
        let count = words.iter().map(Vec::len).sum();
        let mut views = Vec::new();
        for (word_index, word) in words.into_iter().enumerate() {
            let mut letters = Vec::new();
            for letter in word {
                letters.push(view! {
                    <span class="inline-grid [perspective:4em]">
                        <span
                            class=front_class
                            style=move || face_style_of(Face::Front, letter, count, &flip)
                        >
                            {letter.character.to_string()}
                        </span>
                        <span
                            class=turned_class
                            style=move || face_style_of(Face::Back, letter, count, &flip)
                        >
                            {letter.character.to_string()}
                        </span>
                    </span>
                });
            }
            views.push(view! {
                {leading_space_of(word_index)}
                <span class="whitespace-nowrap">{letters}</span>
            });
        }
        views
    };

    view! {
        <span {..custom_attribute("class", move || class.get())}>
            <span class="sr-only">{move || text.get()}</span>
            <span node_ref=face aria-hidden="true">
                {words}
            </span>
        </span>
    }
}
