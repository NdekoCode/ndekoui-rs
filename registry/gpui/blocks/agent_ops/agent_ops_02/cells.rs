use gpui::Empty;
use ndekoui_gpui::icons::{CheckIcon, ShuffleIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Swap;

use super::session::CellStatus;

fn cell_look() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .transition(Moves::COLORS, 300, Curve::Default)
}

pub fn cell_word_of(status: CellStatus) -> &'static str {
    match status {
        CellStatus::NotRun => "Not run",
        CellStatus::Queued => "Queued",
        CellStatus::Running => "Running",
        CellStatus::Pass => "Passed",
        CellStatus::Fail => "Failed",
        CellStatus::Flaky => "Flaky",
    }
}

fn cell_tone_of(status: CellStatus) -> Look {
    match status {
        CellStatus::NotRun => Look::new()
            .hairline_border()
            .border_color(theme().foreground.opacity(0.2))
            .border_dashed(),
        CellStatus::Queued => Look::new().bg(theme().foreground.opacity(0.04)),
        CellStatus::Running => Look::new()
            .bg(theme().info.opacity(0.1))
            .animate(Animation::Pulse),
        CellStatus::Pass => Look::new()
            .bg(theme().success.opacity(0.1))
            .text_color(theme().success_foreground),
        CellStatus::Fail => Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink),
        CellStatus::Flaky => Look::new()
            .bg(theme().warning.opacity(0.1))
            .text_color(theme().warning_foreground),
    }
}

fn cell_key_of(status: CellStatus) -> &'static str {
    match status {
        CellStatus::NotRun => "none",
        CellStatus::Queued => "queued",
        CellStatus::Running => "running",
        CellStatus::Pass => "pass",
        CellStatus::Fail => "fail",
        CellStatus::Flaky => "flaky",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CellSize {
    Sm,
    #[default]
    Md,
}

fn size_look_of(size: CellSize) -> Look {
    match size {
        CellSize::Sm => Look::new()
            .size_5()
            .rounded(px(5.0))
            .svg_look(|look| look.size_3()),
        CellSize::Md => Look::new()
            .size_7()
            .rounded(theme().radius_md)
            .svg_look(|look| look.size_3p5()),
    }
}

fn cell_glyph_of(status: CellStatus) -> AnyElement {
    match status {
        CellStatus::Pass => CheckIcon::new().stroke_width(2.25).into_any_element(),
        CellStatus::Fail => XIcon::new().stroke_width(2.25).into_any_element(),
        CellStatus::Flaky => ShuffleIcon::new().stroke_width(2.25).into_any_element(),
        CellStatus::Running => div()
            .look(Look::new().bg(theme().info).size_1p5().rounded_full())
            .into_any_element(),
        CellStatus::Queued => div()
            .look(
                Look::new()
                    .bg(theme().muted_foreground.opacity(0.4))
                    .size_1()
                    .rounded_full(),
            )
            .into_any_element(),
        CellStatus::NotRun => Empty.into_any_element(),
    }
}

pub struct StatusCell {
    key: Key,
    status: CellStatus,
    size: CellSize,
}

component!(StatusCell);

#[allow(dead_code)]
impl StatusCell {
    #[track_caller]
    pub fn new(status: CellStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            size: Default::default(),
        }
    }

    pub fn size(mut self, size: CellSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for StatusCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, size, .. } = self;

        let looks = cn([cell_look(), size_look_of(size), cell_tone_of(status)]);

        div().look(looks).child(
            Swap::new()
                .swap_key(cell_key_of(status))
                .content(move || cell_glyph_of(status)),
        )
    }
}
