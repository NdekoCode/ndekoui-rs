use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{FileSpreadsheetIcon, FileTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::empty_state::EmptyState;

use super::model::{Desk, Output};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.size_4().flex_shrink_0())
}

fn row_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

struct FileRow {
    key: Key,
    output: Output,
    is_open: bool,
    desk: Signal<Desk>,
}

component!(FileRow);

impl FileRow {
    #[track_caller]
    pub fn new(output: Output, desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            output,
            is_open: false,
            desk,
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }
}

impl RenderOnce for FileRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            output,
            is_open,
            desk,
            ..
        } = self;

        let desk = desk;
        let is_table = output.name.ends_with(".csv");
        div().child(
            html::button()
                .look(cn([row_look(), row_look_of(is_open)]))
                .aria_pressed(is_open)
                .on_click({
                    let output = output.clone();
                    move |_| desk.write().open_file = Some(output.name)
                })
                .map(|parent| {
                    if is_table {
                        return parent.child(FileSpreadsheetIcon::new());
                    }
                    parent.child(FileTextIcon::new())
                })
                .child(div().look(Look::new().truncate()).child(output.name)),
        )
    }
}

pub struct Files {
    key: Key,
    desk: Signal<Desk>,
}

component!(Files);

#[allow(dead_code)]
impl Files {
    #[track_caller]
    pub fn new(desk: Signal<Desk>) -> Self {
        Self {
            key: Key::here(),
            desk,
        }
    }
}

impl RenderOnce for Files {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { desk, .. } = self;

        let outputs = desk.read().current().outputs();
        let shown = desk.read().shown_file();
        let is_empty = outputs.is_empty();
        div()
            .look(
                Look::new()
                    .flex()
                    .h_full()
                    .min_h_0()
                    .flex_col()
                    .gap_3()
                    .p_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .px_2()
                            .pt_1()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Files from this run"),
            )
            .when(is_empty, |parent| {
                parent.child(
                    EmptyState::new()
                        .title("No file yet")
                        .description("Files appear here as steps finish."),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_px())
                    .role(Role::List)
                    .aria_label("Files")
                    .children(outputs.into_iter().map(|output| {
                        FileRow::new(output, desk)
                            .key(output.name)
                            .is_open(Some(output) == shown)
                    })),
            )
            .when_some(shown, |parent, output| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.03))
                                .flex()
                                .min_h_0()
                                .flex_col()
                                .gap_2()
                                .overflow_y_scroll()
                                .rounded(theme().radius_lg)
                                .p_3(),
                        )
                        .role(Role::Region)
                        .aria_label(output.name)
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .min_w_0()
                                                .flex_1()
                                                .truncate()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(output.name),
                                )
                                .child(
                                    CopyButton::new()
                                        .text(output.lines.join("\n"))
                                        .label("Copy this file"),
                                ),
                        )
                        .children(output.lines.iter().map(|line| {
                            div()
                                .id(*line)
                                .look(Look::new().text_size(px(13.0)))
                                .child(*line)
                        })),
                )
            })
    }
}
