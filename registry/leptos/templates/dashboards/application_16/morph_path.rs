use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

/// How long a shape takes to glide to its new outline, as `{ duration: 0.5 }`.
const MORPH_MS: f64 = 500.0;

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

/// One frame of a glide, then the next, until the glide is done or a newer one took over.
fn play_frame(
    shown: RwSignal<String>,
    generation: StoredValue<u64>,
    glide: u64,
    started_at: f64,
    from: StoredValue<Vec<Piece>>,
    to: StoredValue<Vec<Piece>>,
    target: StoredValue<String>,
) {
    request_animation_frame(move || {
        let is_current = generation.get_value() == glide;
        if !is_current {
            return;
        }
        let elapsed = now_ms() - started_at;
        let progress = elapsed / MORPH_MS;
        let bounded = progress.clamp(0.0, 1.0);
        if bounded >= 1.0 {
            shown.set(target.get_value());
            return;
        }
        let eased = EASE_OUT_STRONG.ease(bounded);
        let path = from.with_value(|from| to.with_value(|to| mixed(from, to, eased)));
        shown.set(path);
        play_frame(shown, generation, glide, started_at, from, to, target);
    });
}

/// Glides the shown outline to `next`, or puts it there at once when the two outlines differ in
/// structure, as motion does.
fn glide_to(shown: RwSignal<String>, generation: StoredValue<u64>, next: String) {
    generation.update_value(|count| *count += 1);
    let glide = generation.get_value();
    let current = shown.get_untracked();
    let from = pieces_of(&current);
    let to = pieces_of(&next);
    let can_glide = same_shape(&from, &to);
    if !can_glide {
        shown.set(next);
        return;
    }
    let started_at = now_ms();
    let from = StoredValue::new(from);
    let to = StoredValue::new(to);
    let target = StoredValue::new(next);
    play_frame(shown, generation, glide, started_at, from, to, target);
}

/// A shape that glides to its new outline when the data changes, as long as both outlines have
/// the same number of points. Under reduced motion it takes the new outline at once.
#[component]
pub fn MorphPath(#[prop(into)] d: Signal<String>, #[prop(into)] class: String) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first = d.get_untracked();
    let shown = RwSignal::new(first);
    let generation = StoredValue::new(0_u64);
    // Effects run after mount and never on the server: the first outline is drawn as it is.
    Effect::watch(
        move || d.get(),
        move |next, _, _| {
            let reduces_motion = should_reduce_motion.get_untracked();
            if reduces_motion {
                generation.update_value(|count| *count += 1);
                shown.set(next.clone());
                return;
            }
            glide_to(shown, generation, next.clone());
        },
        false,
    );
    view! {
        <path
            d=move || shown.get()
            vector-effect="non-scaling-stroke"
            class=class
        />
    }
}
