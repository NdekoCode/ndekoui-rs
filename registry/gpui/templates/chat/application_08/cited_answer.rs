use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{AnswerToken, SOURCES, Source, answer_tokens, source_of};
use super::session::ANSWER_WORD_MS;

fn mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .relative()
        .mr_1()
        .flex()
        .h_4()
        .min_w_4()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn mark_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .rounded_inherit()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn source_row_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .relative()
        .flex()
        .min_w_0()
        .items_center()
        .gap_2p5()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .p_2()
}

fn source_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn source_title_look() -> Look {
    Look::new()
        .truncate()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn is_cite_of(token: &AnswerToken, number: usize) -> bool {
    *token == AnswerToken::Cite(number)
}

fn first_mark_of(tokens: &[AnswerToken], source: &Source) -> usize {
    let found = tokens
        .iter()
        .position(|token| is_cite_of(token, source.number));
    found.unwrap_or(0)
}

fn lit_overlay_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().opacity(1.0);
    }
    Look::new().opacity(0.0)
}

fn lit_text_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn toggled_pin(current: Option<usize>, number: usize) -> Option<usize> {
    if current == Some(number) {
        return None;
    }
    Some(number)
}

fn ink_of(is_streaming: bool, is_shown: bool) -> Look {
    let ink = ink_class_of(is_streaming, is_shown);
    ink.unwrap_or_default()
}

struct CitationMark {
    key: Key,
    source: &'static Source,
    is_shown: bool,
    is_streaming: bool,
    is_lit: bool,
    is_pinned: bool,
    on_hover: EventHandler<Option<usize>>,
    on_pin: EventHandler<usize>,
}

component!(CitationMark);

impl CitationMark {
    #[track_caller]
    pub fn new(source: &'static Source) -> Self {
        Self {
            key: Key::here(),
            source,
            is_shown: false,
            is_streaming: false,
            is_lit: false,
            is_pinned: false,
            on_hover: Callback::new(|_| {}),
            on_pin: Callback::new(|_| {}),
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }

    pub fn is_pinned(mut self, is_pinned: bool) -> Self {
        self.is_pinned = is_pinned;
        self
    }

    pub fn on_hover(mut self, on_hover: impl Fn(Option<usize>) + 'static) -> Self {
        self.on_hover = Callback::new(on_hover);
        self
    }

    pub fn on_pin(mut self, on_pin: impl Fn(usize) + 'static) -> Self {
        self.on_pin = Callback::new(on_pin);
        self
    }
}

impl RenderOnce for CitationMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            source,
            is_shown,
            is_streaming,
            is_lit,
            is_pinned,
            on_hover,
            on_pin,
            ..
        } = self;

        let number = source.number;
        let label = format!("Source {number}: {}, {}", source.title, source.product);
        let text = lit_text_of(is_lit);
        let ink = ink_of(is_streaming, is_shown);
        let look = cn([mark_look(), text, ink]);
        let overlay_look = cn([mark_overlay_look(), lit_overlay_of(is_lit)]);
        html::button()
            .look(look)
            .aria_pressed(is_pinned)
            .aria_label(label)
            .on_pointer_enter({
                let number = number.clone();
                let on_hover = on_hover.clone();
                move |_| on_hover.call(Some(number))
            })
            .on_pointer_leave({
                let on_hover = on_hover.clone();
                move |_| on_hover.call(None)
            })
            .on_focus_in({
                let number = number.clone();
                let on_hover = on_hover.clone();
                move |_| on_hover.call(Some(number))
            })
            .on_focus_out(move |_| on_hover.call(None))
            .on_click({
                let number = number.clone();
                move |_| on_pin.call(number)
            })
            .child(div().look(overlay_look).data("aria-hidden", true))
            .child(div().look(Look::new().relative()).child(number.to_string()))
    }
}

struct SourceRow {
    key: Key,
    source: &'static Source,
    is_shown: bool,
    is_streaming: bool,
    is_lit: bool,
}

component!(SourceRow);

impl SourceRow {
    #[track_caller]
    pub fn new(source: &'static Source) -> Self {
        Self {
            key: Key::here(),
            source,
            is_shown: false,
            is_streaming: false,
            is_lit: false,
        }
    }

    pub fn is_shown(mut self, is_shown: bool) -> Self {
        self.is_shown = is_shown;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }
}

impl RenderOnce for SourceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            source,
            is_shown,
            is_streaming,
            is_lit,
            ..
        } = self;

        let ink = ink_of(is_streaming, is_shown);
        let look = cn([source_row_look(), ink]);
        let overlay_look = cn([source_overlay_look(), lit_overlay_of(is_lit)]);
        let title_look = cn([source_title_look(), lit_text_of(is_lit)]);
        div()
            .look(look)
            .child(div().look(overlay_look).data("aria-hidden", true))
            .child(
                BrandTile::new()
                    .look(Look::new().relative())
                    .brand(source.brand)
                    .size(BrandTileSize::Lg)
                    .title(source.product),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .line_height(relative(1.25)),
                    )
                    .child(div().look(title_look).child(source.title))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(source.excerpt),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .relative()
                            .flex()
                            .h_4()
                            .min_w_4()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .px_1()
                            .text_size(px(10.0))
                            .tabular(),
                    )
                    .child(source.number.to_string()),
            )
    }
}

pub struct CitedAnswer {
    key: Key,
    is_streaming: bool,
    is_running: bool,
    demo_lit_source: Option<usize>,
}

component!(CitedAnswer);
ndekoui_gpui::default_new!(CitedAnswer);

#[allow(dead_code)]
impl CitedAnswer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_streaming: false,
            is_running: false,
            demo_lit_source: None,
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn demo_lit_source(mut self, demo_lit_source: usize) -> Self {
        self.demo_lit_source = Some(demo_lit_source);
        self
    }
}

impl RenderOnce for CitedAnswer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_streaming,
            is_running,
            demo_lit_source,
            ..
        } = self;

        let hovered = use_signal(window, cx, || None::<usize>);
        let pinned = use_signal(window, cx, || None::<usize>);
        let tokens = answer_tokens();
        let total = tokens.len();
        let count = use_revealed_count(window, cx, total, is_running, ANSWER_WORD_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);
        let chosen = hovered().or(pinned());
        let lit = chosen.or(demo_lit_source);
        let pinned_now = pinned();
        let hover = move |number: Option<usize>| hovered.set(number);
        let pin = move |number: usize| {
            let next = toggled_pin(*pinned.peek(), number);
            pinned.set(next);
        };
        let first_marks: Vec<usize> = SOURCES
            .iter()
            .map(|source| first_mark_of(&tokens, source))
            .collect();
        let mut words = Vec::new();
        for (index, token) in tokens.into_iter().enumerate() {
            let is_shown = index < shown;
            let word = match token {
                AnswerToken::Cite(number) => CitationMark::new(source_of(number))
                    .is_shown(is_shown)
                    .is_streaming(is_streaming)
                    .is_lit(lit == Some(number))
                    .is_pinned(pinned_now == Some(number))
                    .on_hover(hover)
                    .on_pin(pin)
                    .into_any_element(),
                AnswerToken::Word(text) => {
                    let is_last = index + 1 == shown;
                    let has_caret = is_running && is_last;
                    div()
                        .look(ink_class_of(is_streaming, is_shown).unwrap_or_default())
                        .child(format!("{text} "))
                        .when(has_caret, |parent| parent.child(StreamCaret::new()))
                        .into_any_element()
                }
            };
            words.push(word);
        }
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                html::inline()
                    .look(Look::new().text_sm().line_height(relative(1.625)))
                    .children(words),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .px_0p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Sources")
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child("Illustrative"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .role(Role::List)
                            .aria_label("Sources")
                            .children(SOURCES.iter().zip(first_marks).map(
                                |(source, first_mark)| {
                                    SourceRow::new(source)
                                        .key(source.number)
                                        .is_shown(first_mark < shown)
                                        .is_streaming(is_streaming)
                                        .is_lit(lit == Some(source.number))
                                },
                            )),
                    ),
            )
    }
}
