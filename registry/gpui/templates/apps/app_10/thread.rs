use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileTextIcon, PanelLeftIcon, PanelRightIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::streamed_text::StreamCaret;

use super::composer::Composer;
use super::data::{FILES, SUGGESTIONS};
use super::model::{Author, Studio, Turn};

fn person_bubble_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .ml_auto()
        .flex()
        .max_w(relative(0.85))
        .flex_col()
        .gap_2()
        .rounded(theme().radius_2xl)
        .px_3p5()
        .py_2p5()
        .text_sm()
        .line_height(rems(1.25))
}

fn file_names_of(ids: &[u32]) -> Vec<&'static str> {
    let attached = FILES.iter().filter(|file| ids.contains(&file.id));
    attached.map(|file| file.name).collect()
}

struct PersonTurn {
    key: Key,
    turn: Turn,
}

component!(PersonTurn);

impl PersonTurn {
    #[track_caller]
    pub fn new(turn: Turn) -> Self {
        Self {
            key: Key::here(),
            turn,
        }
    }
}

impl RenderOnce for PersonTurn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { turn, .. } = self;

        let names = file_names_of(&turn.files);
        div()
            .look(person_bubble_look())
            .when_some(turn.quote, |parent, quote| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .border_color(theme().primary.opacity(0.6))
                                .text_color(theme().muted_foreground)
                                .line_clamp(3)
                                .border_l_2()
                                .pl_2p5()
                                .text_size(px(13.0)),
                        )
                        .child(quote),
                )
            })
            .child(
                div()
                    .look(Look::new().whitespace_normal())
                    .child(turn.text.clone()),
            )
            .children(names.into_iter().map(|name| {
                div()
                    .id(name)
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(FileTextIcon::new().look(Look::new().size_3p5().flex_shrink_0()))
                    .child(name)
            }))
    }
}

struct ModelTurn {
    key: Key,
    turn: Turn,
    on_open: EventHandler<usize>,
}

component!(ModelTurn);

impl ModelTurn {
    #[track_caller]
    pub fn new(turn: Turn) -> Self {
        Self {
            key: Key::here(),
            turn,
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(usize) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderOnce for ModelTurn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { turn, on_open, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_start()
                    .gap_2()
                    .text_sm()
                    .line_height(rems(1.25)),
            )
            .child(Markdown::new().text(turn.text.clone()))
            .when_some(turn.version, |parent, version| {
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .on_click({
                            let version = version.clone();
                            move |_| on_open.call(version)
                        })
                        .child(FileTextIcon::new())
                        .child(format!("Open version {version}")),
                )
            })
    }
}

struct EmptyThread {
    key: Key,
    studio: Signal<Studio>,
}

component!(EmptyThread);

impl EmptyThread {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for EmptyThread {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let project = studio.read().project_name();
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .overflow_y_scroll()
                    .px_6()
                    .text_center(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("What should change on the page?"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!(
                                "This chat reads the canvas and files of {project}."
                            )),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().justify_center().gap_2())
                    .children(SUGGESTIONS.into_iter().map(|suggestion| {
                        Button::new()
                            .key(suggestion)
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let studio = studio.clone();
                                let suggestion = suggestion;
                                move |_| studio.write().use_suggestion(suggestion)
                            })
                            .child(suggestion)
                    })),
            )
    }
}

pub struct Thread {
    key: Key,
    studio: Signal<Studio>,
}

roots!(Thread);

#[allow(dead_code)]
impl Thread {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderRoots for Thread {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { studio, .. } = self;

        let studio = studio;
        let title = studio.read().chat_title();
        let project = studio.read().project_name();
        let turns = studio.read().turns();
        let is_empty = turns.is_empty();
        let is_streaming = studio.read().is_streaming();
        let streamed = studio.read().streamed_text();
        Roots::new()
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_12()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .at_container(px(768.0), |look| look.px_5()),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Open projects and files")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().is_side_open = true
                            })
                            .child(PanelLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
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
                                    .child(project),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().at_container(px(1152.0), |look| look.hidden()))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Open the canvas")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().is_canvas_open = true
                            })
                            .child(PanelRightIcon::new()),
                    ),
            )
            .map(|parent| {
                if is_empty {
                    return parent.child(EmptyThread::new(studio));
                }
                parent.child(
                    ChatContainerRoot::new()
                        .look(Look::new().min_h_0().flex_1())
                        .child(
                            ChatContainerContent::new()
                                .look(
                                    Look::new()
                                        .mx_auto()
                                        .flex()
                                        .w_full()
                                        .max_w(rems(42.0))
                                        .flex_col()
                                        .gap_6()
                                        .px_4()
                                        .py_4(),
                                )
                                .children(turns.into_iter().enumerate().map(|(index, turn)| {
                                    div().id(index).look(Look::new().flex().flex_col()).map(
                                        |parent| {
                                            if turn.author == Author::Person {
                                                return parent.child(PersonTurn::new(turn));
                                            }
                                            parent.child(ModelTurn::new(turn).on_open({
                                                let studio = studio.clone();
                                                move |version: usize| {
                                                    studio.write().show_version(version)
                                                }
                                            }))
                                        },
                                    )
                                }))
                                .when(is_streaming, |parent| {
                                    parent.child(
                                        html::inline()
                                            .look(
                                                Look::new().text_sm().line_height(relative(1.625)),
                                            )
                                            .child(format!("{streamed} "))
                                            .child(
                                                div()
                                                    .look(Look::new().relative())
                                                    .child(StreamCaret::new()),
                                            ),
                                    )
                                }),
                        ),
                )
            })
            .child(Composer::new(studio))
    }
}
