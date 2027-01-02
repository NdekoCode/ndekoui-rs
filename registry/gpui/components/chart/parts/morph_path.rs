use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::state::{Signal, spawn, use_context, use_reactive_effect, use_signal};
use ndekoui_gpui::time::Frames;

use crate::components::lib::motion_presets::EASE_OUT_STRONG;

pub fn line_stroke_look() -> Look {
    Look::new().fill_none().stroke_width(px(2.0))
}

const MORPH_MS: f64 = 300.0;

fn swap_fade_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY, 200, Curve::OutStrong)
        .starting(|look| look.opacity(0.0))
}

fn swap_fade_of(has_changed: bool) -> Look {
    if has_changed {
        return swap_fade_look();
    }
    Look::new()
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

async fn glide(shown: Signal<String>, from: String, to: String) {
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

#[allow(dead_code)]
pub struct MorphPath {
    key: Key,
    d: String,
    is_instant: bool,
    look: Option<Look>,
    style: Option<Look>,
}

component!(MorphPath);
ndekoui_gpui::default_new!(MorphPath);

#[allow(dead_code)]
impl MorphPath {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            d: String::new(),
            is_instant: false,
            look: None,
            style: None,
        }
    }

    pub fn d(mut self, d: impl Into<String>) -> Self {
        self.d = d.into();
        self
    }

    pub fn is_instant(mut self, is_instant: bool) -> Self {
        self.is_instant = is_instant;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }

    pub fn style(mut self, style: Look) -> Self {
        self.style = Some(style);
        self
    }
}

impl RenderOnce for MorphPath {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_context::<PathView>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx)();
        let first = self.d.clone();
        let shown = use_signal(window, cx, move || first);
        let has_changed = use_signal(window, cx, || false);
        let running = use_signal(window, cx, || None::<Task>);
        let is_at_once = self.is_instant || should_reduce_motion;
        let deps = (self.d, is_at_once);
        use_reactive_effect(window, cx, deps, move |(d, is_at_once)| {
            let current = shown.peek().clone();
            if current == d {
                return;
            }
            has_changed.set(true);
            let earlier = running.write().take();
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            if is_at_once {
                shown.set(d);
                return;
            }
            let task = spawn(glide(shown, current, d));
            running.set(Some(task));
        });
        let look = cn([
            self.look.unwrap_or_default(),
            self.style.unwrap_or_default(),
        ]);
        let path = shown();
        let line = paint::path(&path)
            .look(look)
            .attribute("vector-effect", "non-scaling-stroke");
        let place = Look::new().absolute().inset_0().size_full();
        let drawing = paint::vector_in(&view.view_box())
            .stretched()
            .look(place.clone())
            .shape(line);
        if !should_reduce_motion {
            return drawing.into_any_element();
        }
        let fade = swap_fade_of(has_changed());
        div()
            .id(path)
            .look(cn([place, fade]))
            .child(drawing)
            .into_any_element()
    }
}

/// The view box of the layer around a path.
#[derive(Clone, Copy, PartialEq)]
pub struct PathView {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl PathView {
    fn view_box(&self) -> String {
        let Self {
            left,
            top,
            width,
            height,
        } = self;
        format!("{left} {top} {width} {height}")
    }
}
