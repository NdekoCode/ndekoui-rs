use gpui::{ClickEvent, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{MapPinIcon, SearchIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::looks::{option_look, present_if};
use super::parts::places::{Path, key_of, leaves_under, place_at, text_of};

const RESULTS_SHOWN: usize = 6;

fn all_leaves() -> Vec<Path> {
    leaves_under(&[])
}

fn matches(path: &[usize], query: &str) -> bool {
    let text = text_of(path).to_lowercase();
    let mut words = query.split_whitespace();
    words.all(|word| text.contains(word))
}

fn results_of(query: &str) -> Vec<Path> {
    let query = query.trim().to_lowercase();
    let mut results = all_leaves();
    results.retain(|path| matches(path, &query));
    results.truncate(RESULTS_SHOWN);
    results
}

fn parents_text_of(path: &[usize]) -> String {
    let parents = &path[..path.len().saturating_sub(1)];
    text_of(parents)
}

fn name_at(path: &[usize]) -> &'static str {
    place_at(path).map(|place| place.name).unwrap_or_default()
}

#[derive(Clone)]
struct Piece {
    key: String,
    text: String,
    is_match: bool,
}

fn piece(order: usize, text: &str, is_match: bool) -> Piece {
    Piece {
        key: format!("{order}{text}"),
        text: text.to_string(),
        is_match,
    }
}

fn pieces_of(name: &str, query: &str) -> Vec<Piece> {
    let word = query.split_whitespace().last().unwrap_or_default();
    let lower_name = name.to_ascii_lowercase();
    let start = lower_name.find(&word.to_ascii_lowercase());
    let Some(start) = start.filter(|_| !word.is_empty()) else {
        return vec![piece(0, name, false)];
    };
    let end = start + word.len();
    vec![
        piece(0, &name[..start], false),
        piece(1, &name[start..end], true),
        piece(2, &name[end..], false),
    ]
}

fn piece_look_of(is_match: bool) -> Look {
    if is_match {
        return Look::new()
            .text_color(theme().primary_ink)
            .font_weight(FontWeight::SEMIBOLD);
    }
    Look::new()
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Finder {
    query: String,
    lit: usize,
    chosen: Option<Path>,
    is_open: bool,
}

impl Finder {
    fn results(&self) -> Vec<Path> {
        results_of(&self.query)
    }

    fn numbered_results(&self) -> Vec<(usize, Path)> {
        self.results().into_iter().enumerate().collect()
    }

    fn type_text(&mut self, text: String) {
        self.query = text;
        self.lit = 0;
        self.is_open = true;
    }

    fn choose(&mut self, path: Path) {
        self.query = text_of(&path);
        self.chosen = Some(path);
        self.is_open = false;
    }

    fn clear(&mut self) {
        *self = Self::default();
    }

    fn leave(&mut self) {
        self.is_open = false;
        self.query = self.chosen.as_deref().map(text_of).unwrap_or_default();
    }

    fn open(&mut self) {
        if self.is_open {
            return;
        }
        self.is_open = true;
        self.lit = 0;
        self.query = String::new();
    }

    fn press(&mut self, key: &str) -> bool {
        let results = self.results();
        let count = results.len();
        match key {
            "ArrowDown" if !self.is_open => self.open(),
            "ArrowDown" if count > 0 => self.lit = (self.lit + 1) % count,
            "ArrowUp" if count > 0 => self.lit = (self.lit + count - 1) % count,
            "Enter" => {
                let Some(path) = results.get(self.lit).filter(|_| self.is_open) else {
                    return false;
                };
                self.choose(path.clone());
            }
            "Escape" if self.is_open => self.leave(),
            _ => return false,
        }
        true
    }
}

fn row_key_of(row: &(usize, Path)) -> String {
    let (index, path) = row;
    format!("{index}:{}", key_of(path))
}

fn option_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

fn field_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_9()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .pr_1()
        .pl_3()
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn list_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .left_0()
        .right_0()
        .top_full()
        .z(20)
        .mt_1p5()
        .flex()
        .flex_col()
        .gap_px()
        .rounded(theme().radius_xl)
        .p_1()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0))
}

struct ResultOption {
    key: Key,
    index: usize,
    path: Path,
    base: Signal<String>,
    finder: Signal<Finder>,
}

component!(ResultOption);

impl ResultOption {
    #[track_caller]
    pub fn new(path: Path, base: Signal<String>, finder: Signal<Finder>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            path,
            base,
            finder,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for ResultOption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            path,
            base,
            finder,
            ..
        } = self;

        let name = name_at(&path);
        let parents = parents_text_of(&path);
        let path = use_signal(window, cx, || path);
        let choose = {
            let finder = finder.clone();
            move |_: ClickEvent| {
                let path = path.peek().clone();
                finder.write().choose(path);
            }
        };
        html::tag()
            .look(cn([option_look(), Look::new().h_11()]))
            .id(option_id_of(&base.peek(), index))
            .role(Role::ListBoxOption)
            .aria_selected(finder.read().lit == index)
            .data("on", present_if(finder.read().lit == index).is_some())
            .on_pointer_down(move |_: PointerEvent| prevent_default())
            .on_pointer_enter({
                let finder = finder.clone();
                move |_| finder.write().lit = index
            })
            .on_click(choose)
            .child(MapPinIcon::new().look(Look::new().text_color(theme().muted_foreground)))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        div().look(Look::new().truncate()).children(
                            pieces_of(name, &finder.read().query)
                                .into_iter()
                                .map(|piece| {
                                    div()
                                        .id(piece.key.clone())
                                        .look(piece_look_of(piece.is_match))
                                        .child(piece.text.clone())
                                }),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(parents),
                    ),
            )
    }
}

pub struct Cascader02 {
    key: Key,
}

component!(Cascader02);
ndekoui_gpui::default_new!(Cascader02);

#[allow(dead_code)]
impl Cascader02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Cascader02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let finder = use_signal(window, cx, Finder::default);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let press_key = {
            let finder = finder.clone();
            move |event: KeyDownEvent| {
                let is_handled = finder.write().press(&html::key_of(&event).to_string());
                if is_handled {
                    prevent_default();
                }
            }
        };
        div()
            .look(Look::new().flex().w_full().max_w_96().flex_col().gap_1p5())
            .child(
                html::label()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .r#for(format!("{}-field", base.peek()))
                    .child("Where should it go?"),
            )
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        div()
                            .look(field_look())
                            .child(
                                SearchIcon::new()
                                    .look(Look::new().text_color(theme().muted_foreground)),
                            )
                            .child(
                                html::input()
                                    .look(
                                        Look::new()
                                            .h_full()
                                            .min_w_0()
                                            .flex_1()
                                            .bg(transparent_black())
                                            .text_base()
                                            .line_height(rems(1.5))
                                            .placeholder(|look| {
                                                look.text_color(
                                                    theme().muted_foreground.opacity(0.75),
                                                )
                                            })
                                            .md(|look| look.text_size(px(13.0))),
                                    )
                                    .id(format!("{}-field", base.peek()))
                                    .r#type("text")
                                    .role(Role::ComboBox)
                                    .placeholder("Type a shop, a town or a region")
                                    .aria_expanded(finder.read().is_open)
                                    .value(finder.read().query.clone())
                                    .on_input({
                                        let finder = finder.clone();
                                        move |event: FormEvent| {
                                            finder.write().type_text(event.value())
                                        }
                                    })
                                    .on_focus({
                                        let finder = finder.clone();
                                        move |_| finder.write().open()
                                    })
                                    .on_blur({
                                        let finder = finder.clone();
                                        move |_| finder.write().leave()
                                    })
                                    .on_key_down(press_key),
                            )
                            .when(finder.read().chosen.is_some(), |parent| {
                                parent.child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .aria_label("Clear the place")
                                        .on_click({
                                            let finder = finder.clone();
                                            move |_| finder.write().clear()
                                        })
                                        .child(XIcon::new()),
                                )
                            }),
                    )
                    .when(finder.read().is_open, |parent| {
                        parent.child(
                            div()
                                .look(list_look())
                                .role(Role::ListBox)
                                .aria_label("Places")
                                .children(finder.read().numbered_results().into_iter().map(
                                    |result| {
                                        let row_key = row_key_of(&result);
                                        let (index, path) = result;
                                        ResultOption::new(path, base, finder)
                                            .key(row_key)
                                            .index(index)
                                    },
                                ))
                                .when(finder.read().results().is_empty(), |parent| {
                                    parent.child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .px_3()
                                                    .py_6()
                                                    .text_center()
                                                    .text_size(px(13.0)),
                                            )
                                            .role(Role::Status)
                                            .child("No place matches. Try the name of the town."),
                                    )
                                }),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .role(Role::Status)
                    .map(|parent| {
                        if finder.read().chosen.is_some() {
                            return parent.child("Saved. Orders after nine leave the next day.");
                        }
                        parent.child("Several words narrow the list, like mill room.")
                    }),
            )
    }
}
