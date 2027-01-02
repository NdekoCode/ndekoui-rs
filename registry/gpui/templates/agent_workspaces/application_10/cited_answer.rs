use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::BrandTile;
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{AnswerToken, SOURCES, Source, answer_tokens};
use super::session::ANSWER_WORD_MS;

fn cite_look() -> Look {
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

fn cite_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.15))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .rounded_inherit()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn pill_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .relative()
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .overflow_hidden()
        .rounded_full()
        .pl_1()
        .pr_1p5()
        .text_xs()
        .line_height(rems(1.0))
}

fn pill_overlay_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.12))
        .pointer_events_none()
        .absolute()
        .inset_0()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn pill_title_look() -> Look {
    Look::new()
        .relative()
        .min_w_0()
        .truncate()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn source_of(number: usize) -> &'static Source {
    let found = SOURCES.iter().find(|candidate| candidate.number == number);
    found.unwrap_or(&SOURCES[0])
}

fn is_cite_of(token: &AnswerToken, number: usize) -> bool {
    *token == AnswerToken::Cite(number)
}

fn first_mark_of(tokens: &[AnswerToken], number: usize) -> Option<usize> {
    tokens.iter().position(|token| is_cite_of(token, number))
}

fn is_mark_shown(first_mark: Option<usize>, shown: usize) -> bool {
    let Some(mark) = first_mark else {
        return true;
    };
    mark < shown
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

fn lit_of(hovered: Option<usize>, pinned: Option<usize>, demo_lit: Option<usize>) -> Option<usize> {
    let chosen = hovered.or(pinned);
    chosen.or(demo_lit)
}

struct CitationMark {
    key: Key,
    number: usize,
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
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            number: 0,
            is_shown: false,
            is_streaming: false,
            is_lit: false,
            is_pinned: false,
            on_hover: Callback::new(|_| {}),
            on_pin: Callback::new(|_| {}),
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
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
            number,
            is_shown,
            is_streaming,
            is_lit,
            is_pinned,
            on_hover,
            on_pin,
            ..
        } = self;

        let source = source_of(number);
        let label = format!(
            "Source {}: {}, {}",
            source.number, source.title, source.product
        );
        let ink = ink_class_of(is_streaming, is_shown);
        let looks = cn([cite_look(), lit_text_of(is_lit), ink.unwrap_or_default()]);
        let overlay_look = cn([cite_overlay_look(), lit_overlay_of(is_lit)]);

        html::button()
            .look(looks)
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
            .on_focus({
                let number = number.clone();
                let on_hover = on_hover.clone();
                move |_| on_hover.call(Some(number))
            })
            .on_blur(move |_| on_hover.call(None))
            .on_click({
                let number = number.clone();
                move |_| on_pin.call(number)
            })
            .child(div().look(overlay_look).data("aria-hidden", true))
            .child(div().look(Look::new().relative()).child(number.to_string()))
    }
}

struct SourcePill {
    key: Key,
    number: usize,
    is_shown: bool,
    is_streaming: bool,
    is_lit: bool,
}

component!(SourcePill);

impl SourcePill {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            number: 0,
            is_shown: false,
            is_streaming: false,
            is_lit: false,
        }
    }

    pub fn number(mut self, number: usize) -> Self {
        self.number = number;
        self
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

impl RenderOnce for SourcePill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            number,
            is_shown,
            is_streaming,
            is_lit,
            ..
        } = self;

        let source = source_of(number);
        let ink = ink_class_of(is_streaming, is_shown);
        let looks = cn([pill_look(), ink.unwrap_or_default()]);
        let overlay_look = cn([pill_overlay_look(), lit_overlay_of(is_lit)]);
        let title_look = cn([pill_title_look(), lit_text_of(is_lit)]);

        div()
            .look(looks)
            .child(div().look(overlay_look).data("aria-hidden", true))
            .child(
                BrandTile::new()
                    .look(Look::new().relative().rounded_full())
                    .brand(source.brand)
                    .title(source.product),
            )
            .child(div().look(title_look).child(source.title))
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
                    .child(number.to_string()),
            )
    }
}

pub struct CitedAnswer {
    key: Key,
    is_streaming: bool,
    is_active: bool,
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
            is_active: false,
            demo_lit_source: None,
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn demo_lit_source(mut self, demo_lit_source: Option<usize>) -> Self {
        self.demo_lit_source = demo_lit_source;
        self
    }
}

impl RenderOnce for CitedAnswer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_streaming,
            is_active,
            demo_lit_source,
            ..
        } = self;

        let hovered = use_signal(window, cx, || None::<usize>);
        let pinned = use_signal(window, cx, || None::<usize>);
        let tokens = use_hook(window, cx, answer_tokens);
        let total = tokens.len();
        let is_running = is_streaming && is_active;
        let count = use_revealed_count(window, cx, total, is_running, ANSWER_WORD_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);
        let lit = lit_of(hovered(), pinned(), demo_lit_source);
        let pinned_number = pinned();
        let marks = SOURCES
            .iter()
            .map(|source| first_mark_of(&tokens, source.number));
        let marks: Vec<Option<usize>> = marks.collect();
        let numbered = tokens.into_iter().enumerate();
        let pin = move |number: usize| {
            pinned.with_mut(|current| *current = toggled_pin(*current, number))
        };
        let pieces = numbered.map(|(index, token)| match token {
            AnswerToken::Cite(number) => CitationMark::new()
                .key(index)
                .number(number)
                .is_shown(index < shown)
                .is_streaming(is_streaming)
                .is_lit(lit == Some(number))
                .is_pinned(pinned_number == Some(number))
                .on_hover({
                    let hovered = hovered.clone();
                    move |number| hovered.set(number)
                })
                .on_pin(pin)
                .into_any_element(),
            AnswerToken::Word(text) => {
                let is_last = index + 1 == shown;
                let has_caret = is_streaming && is_last;
                div()
                    .id(index)
                    .look(ink_class_of(is_streaming, index < shown).unwrap_or_default())
                    .child(format!("{text} "))
                    .when(has_caret, |parent| parent.child(StreamCaret::new()))
                    .into_any_element()
            }
        });
        let pieces: Vec<AnyElement> = pieces.collect();

        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                html::inline()
                    .look(Look::new().text_sm().line_height(relative(1.625)))
                    .children(pieces),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .aria_label("Sources")
                    .children(SOURCES.iter().zip(marks).map(|(source, first_mark)| {
                        SourcePill::new()
                            .key(source.number)
                            .number(source.number)
                            .is_shown(is_mark_shown(first_mark, shown))
                            .is_streaming(is_streaming)
                            .is_lit(lit == Some(source.number))
                    })),
            )
    }
}
