#![allow(dead_code, reason = "each chart uses only some of the path pieces")]

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::time::Frames;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

/// The stroke of a line: 2px whatever the width of the plot, with round joins and ends.
pub const LINE_STROKE: &str = "fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

/// How long a shape takes to glide to its new outline, in milliseconds.
const MORPH_MS: f64 = 300.0;

/// What is there on mount does not fade in: only a shape that replaced another one does.
const SWAP_FADE: &str =
    "transition-opacity duration-200 ease-(--ease-out-strong) starting:opacity-0";

fn swap_fade_of(has_changed: bool) -> &'static str {
    if has_changed {
        return SWAP_FADE;
    }
    ""
}

/// A piece of a path: a figure that glides, or the text between two figures.
#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Figure(f64),
    Text(String),
}

fn starts_figure(character: char, next: Option<char>) -> bool {
    let is_digit = character.is_ascii_digit();
    let next_is_digit = next.is_some_and(|next| next.is_ascii_digit() || next == '.');
    let is_signed = character == '-' && next_is_digit;
    let is_point = character == '.' && next.is_some_and(|next| next.is_ascii_digit());
    is_digit || is_signed || is_point
}

/// The figures of a path and the text around them, in order.
fn pieces_of(path: &str) -> Vec<Piece> {
    let characters: Vec<char> = path.chars().collect();
    let mut pieces = Vec::new();
    let mut text = String::new();
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        let next = characters.get(index + 1).copied();
        if !starts_figure(character, next) {
            text.push(character);
            index += 1;
            continue;
        }
        if !text.is_empty() {
            let finished = std::mem::take(&mut text);
            pieces.push(Piece::Text(finished));
        }
        let start = index;
        index += 1;
        while index < characters.len() {
            let is_figure_part = characters[index].is_ascii_digit() || characters[index] == '.';
            if !is_figure_part {
                break;
            }
            index += 1;
        }
        let figure: String = characters[start..index].iter().collect();
        let value = figure.parse::<f64>().unwrap_or(0.0);
        pieces.push(Piece::Figure(value));
    }
    if !text.is_empty() {
        pieces.push(Piece::Text(text));
    }
    pieces
}

fn same_shape(from: &[Piece], to: &[Piece]) -> bool {
    if from.len() != to.len() {
        return false;
    }
    from.iter().zip(to).all(|pair| match pair {
        (Piece::Figure(_), Piece::Figure(_)) => true,
        (Piece::Text(left), Piece::Text(right)) => left == right,
        _ => false,
    })
}

/// The outline `amount` of the way from one path to the other.
fn mixed(from: &[Piece], to: &[Piece], amount: f64) -> String {
    let mut path = String::new();
    for pair in from.iter().zip(to) {
        match pair {
            (Piece::Figure(start), Piece::Figure(end)) => {
                let span = end - start;
                let value = start + span * amount;
                path.push_str(&value.to_string());
            }
            (_, Piece::Text(text)) => path.push_str(text),
            (_, Piece::Figure(end)) => path.push_str(&end.to_string()),
        }
    }
    path
}

/// Glides the shown outline from `from` to `to` on the page's frames, or puts it there at once
/// when the two outlines differ in structure, as motion does.
async fn glide(mut shown: Signal<String>, from: String, to: String) {
    let from_pieces = pieces_of(&from);
    let to_pieces = pieces_of(&to);
    let can_glide = same_shape(&from_pieces, &to_pieces);
    if !can_glide {
        shown.set(to);
        return;
    }
    let mut frames = Frames::start();
    while let Some(elapsed) = frames.next().await {
        let progress = elapsed / MORPH_MS;
        if progress >= 1.0 {
            break;
        }
        let bounded = progress.max(0.0);
        let eased = EASE_OUT_STRONG.ease(bounded);
        let path = mixed(&from_pieces, &to_pieces, eased);
        shown.set(path);
    }
    shown.set(to);
}

/// A shape that glides to its new outline when the data changes, as long as both outlines have the
/// same number of points. Under reduced motion the new shape replaces the old one with a fade.
#[component]
pub fn MorphPath(
    #[props(into)] d: String,
    /// True while the shape follows a hand: it is redrawn where the hand is, with no glide behind it.
    #[props(default)]
    is_instant: bool,
    #[props(into)] class: Option<String>,
    #[props(into)] style: Option<String>,
    /// For a shape that is its own hit target.
    on_pointer_enter: Option<EventHandler<()>>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut shown = use_signal(|| d.clone());
    let mut has_changed = use_signal(|| false);
    let mut running = use_signal(|| None::<Task>);
    let reduces_motion = should_reduce_motion();
    use_effect(use_reactive(
        (&d, &is_instant, &reduces_motion),
        move |(d, is_instant, reduces_motion)| {
            let current = shown.peek().clone();
            if current == d {
                return;
            }
            has_changed.set(true);
            let earlier = running.take();
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            let is_at_once = is_instant || reduces_motion;
            if is_at_once {
                shown.set(d);
                return;
            }
            let task = spawn(glide(shown, current, d));
            running.set(Some(task));
        },
    ));
    let enter = move |_| {
        let Some(on_pointer_enter) = on_pointer_enter else {
            return;
        };
        on_pointer_enter.call(());
    };
    let path = shown();
    if reduces_motion {
        let caller_classes = class.unwrap_or_default();
        let classes = cn(&[swap_fade_of(has_changed()), &caller_classes]);
        let keyed = [path];
        return rsx! {
            for outline in keyed {
                path {
                    key: "{outline}",
                    "d": "{outline}",
                    "vector-effect": "non-scaling-stroke",
                    class: "{classes}",
                    style: style.clone(),
                    onpointerenter: enter,
                }
            }
        };
    }
    rsx! {
        path {
            "d": "{path}",
            "vector-effect": "non-scaling-stroke",
            class,
            style,
            onpointerenter: enter,
        }
    }
}
