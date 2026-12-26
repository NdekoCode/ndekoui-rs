#![allow(dead_code, reason = "each chart uses only some of the path pieces")]

use leptos::prelude::*;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

pub const LINE_STROKE: &str = "fill-none stroke-2 [stroke-linecap:round] [stroke-linejoin:round]";

const MORPH_MS: f64 = 300.0;

const SWAP_FADE: &str =
    "transition-opacity duration-200 ease-(--ease-out-strong) starting:opacity-0";

fn swap_fade_of(has_changed: bool) -> &'static str {
    if has_changed {
        return SWAP_FADE;
    }
    ""
}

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

fn class_or_nothing(classes: String) -> Option<String> {
    if classes.is_empty() {
        return None;
    }
    Some(classes)
}

#[component]
pub fn MorphPath(
    #[prop(into)] d: Signal<String>,
    #[prop(into, optional)] is_instant: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] style: Option<Signal<String>>,
    #[prop(into, optional)] on_pointer_enter: Option<Callback<()>>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let first = d.get_untracked();
    let shown = RwSignal::new(first);
    let has_changed = RwSignal::new(false);
    let generation = StoredValue::new(0_u64);
    Effect::watch(
        move || d.get(),
        move |next, _, _| {
            has_changed.set(true);
            let is_following_hand = is_instant.get_untracked();
            let reduces_motion = should_reduce_motion.get_untracked();
            let is_at_once = is_following_hand || reduces_motion;
            if is_at_once {
                generation.update_value(|count| *count += 1);
                shown.set(next.clone());
                return;
            }
            glide_to(shown, generation, next.clone());
        },
        false,
    );
    let enter = move |_| {
        let Some(on_pointer_enter) = on_pointer_enter else {
            return;
        };
        on_pointer_enter.run(());
    };
    let style = move || style.map(|style| style.get());
    move || {
        if should_reduce_motion.get() {
            let path = shown.get();
            let fade = swap_fade_of(has_changed.get());
            let own_class = class.get().unwrap_or_default();
            let classes = cn(&[fade, own_class.as_str()]);
            let Some(classes) = class_or_nothing(classes) else {
                return view! {
                    <path d=path vector-effect="non-scaling-stroke" style=style on:pointerenter=enter />
                }
                .into_any();
            };
            return view! {
                <path
                    d=path
                    vector-effect="non-scaling-stroke"
                    class=classes
                    style=style
                    on:pointerenter=enter
                />
            }
            .into_any();
        }
        let Some(own_class) = class.get() else {
            return view! {
                <path
                    d=move || shown.get()
                    vector-effect="non-scaling-stroke"
                    style=style
                    on:pointerenter=enter
                />
            }
            .into_any();
        };
        view! {
            <path
                d=move || shown.get()
                vector-effect="non-scaling-stroke"
                class=own_class
                style=style
                on:pointerenter=enter
            />
        }
        .into_any()
    }
}
