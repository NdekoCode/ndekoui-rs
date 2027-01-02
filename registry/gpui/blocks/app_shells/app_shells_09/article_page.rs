use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowRightIcon, ThumbsDownIcon, ThumbsUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Article, Part};
use super::model::{Reader, Verdict, thanks_of};

fn turn_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

struct PartSection {
    key: Key,
    part: &'static Part,
}

component!(PartSection);

impl PartSection {
    #[track_caller]
    pub fn new(part: &'static Part) -> Self {
        Self {
            key: Key::here(),
            part,
        }
    }
}

impl RenderOnce for PartSection {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { part, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_base()
                            .line_height(rems(1.5))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(part.title),
            )
            .child(
                div()
                    .look(Look::new().text_sm().line_height(relative(1.625)))
                    .child(part.text),
            )
            .when(!part.steps.is_empty(), |parent| {
                parent.child(
                    div()
                        .look(Look::new().mt_1().flex().flex_col().gap_2())
                        .role(Role::List)
                        .children(part.steps.iter().enumerate().map(|(index, step)| {
                            div()
                                .id(*step)
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_start()
                                        .gap_2p5()
                                        .text_sm()
                                        .line_height(rems(1.25)),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.06))
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .size_5()
                                                .flex_shrink_0()
                                                .items_center()
                                                .justify_center()
                                                .rounded_full()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .data("aria-hidden", true)
                                        .child((index + 1).to_string()),
                                )
                                .child(*step)
                        })),
                )
            })
    }
}

struct Verdicts {
    key: Key,
    reader: Signal<Reader>,
}

component!(Verdicts);

impl Verdicts {
    #[track_caller]
    pub fn new(reader: Signal<Reader>) -> Self {
        Self {
            key: Key::here(),
            reader,
        }
    }
}

impl RenderOnce for Verdicts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { reader, .. } = self;

        let reader = reader;
        let verdict = reader.read().verdict();
        if let Some(verdict) = verdict {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .h_8()
                        .items_center()
                        .text_size(px(13.0)),
                )
                .child(thanks_of(verdict))
                .into_any_element();
        }
        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0)),
                    )
                    .child("Did this page help"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let reader = reader.clone();
                        move |_| reader.write().judge(Verdict::Helpful)
                    })
                    .child(ThumbsUpIcon::new())
                    .child("It helped"),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| reader.write().judge(Verdict::Unclear))
                    .child(ThumbsDownIcon::new())
                    .child("Still unclear"),
            )
            .into_any_element()
    }
}

struct Turns {
    key: Key,
    reader: Signal<Reader>,
}

component!(Turns);

impl Turns {
    #[track_caller]
    pub fn new(reader: Signal<Reader>) -> Self {
        Self {
            key: Key::here(),
            reader,
        }
    }
}

impl RenderOnce for Turns {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { reader, .. } = self;

        let reader = reader;
        let previous = reader.read().previous();
        let next = reader.read().next();
        div()
            .look(Look::new().grid().grid_cols(2).gap_2())
            .role(Role::Navigation)
            .aria_label("Neighbor pages")
            .when_some(previous, |parent, article| {
                parent.child(
                    html::button()
                        .look(cn([turn_look(), Look::new().text_left()]))
                        .on_click({
                            let article = article;
                            let reader = reader.clone();
                            move |_| reader.write().open(article.id)
                        })
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(ArrowLeftIcon::new().look(Look::new().size_3p5()))
                                .child("Before"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(article.title),
                        ),
                )
            })
            .when_some(next, |parent, article| {
                parent.child(
                    html::button()
                        .look(cn([
                            turn_look(),
                            Look::new().col_start(2).items_end().text_right(),
                        ]))
                        .on_click({
                            let article = article;
                            move |_| reader.write().open(article.id)
                        })
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("After")
                                .child(ArrowRightIcon::new().look(Look::new().size_3p5())),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .max_w_full()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(article.title),
                        ),
                )
            })
    }
}

pub struct ArticlePage {
    key: Key,
    article: &'static Article,
    reader: Signal<Reader>,
}

component!(ArticlePage);

#[allow(dead_code)]
impl ArticlePage {
    #[track_caller]
    pub fn new(article: &'static Article, reader: Signal<Reader>) -> Self {
        Self {
            key: Key::here(),
            article,
            reader,
        }
    }
}

impl RenderOnce for ArticlePage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            article, reader, ..
        } = self;

        div()
            .look(
                Look::new()
                    .mx_auto()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .gap_8()
                    .px_5()
                    .py_8()
                    .transition(Moves::OPACITY, 200, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(article.section),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(article.title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(15.0))
                                    .line_height(relative(1.625)),
                            )
                            .child(article.lead),
                    ),
            )
            .children(
                article
                    .parts
                    .iter()
                    .map(|part| PartSection::new(part).key(part.id)),
            )
            .child(Verdicts::new(reader))
            .child(Turns::new(reader))
    }
}
