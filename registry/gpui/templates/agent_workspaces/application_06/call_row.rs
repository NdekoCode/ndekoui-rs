use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, MinusIcon, WandIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{CallStatus, Timespan, elapsed_of, format_duration};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_duration::LiveDuration;

use super::data::{StepKind, StepSeed, step_seed_of};
use super::session::{StepRun, StepStatus};

fn row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .gap_2p5()
        .pb_3()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .last(|look| look.pb_0())
        .starting(|look| look.translate_y(rems(0.25)).opacity(0.0))
}

fn kind_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn toggle_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .flex()
        .cursor_pointer()
        .flex_col()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn details_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .mt_1p5()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(theme().radius_lg)
        .p_2p5()
        .font_family(MONO)
        .text_xs()
        .line_height(relative(1.625))
        .dark(|look| look.bg(theme().foreground.opacity(0.05)))
}

fn clock_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .w_10()
        .flex_shrink_0()
        .text_right()
        .text_xs()
        .line_height(rems(1.0))
}

fn kind_word_of(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Tool => "Tool",
        StepKind::Skill => "Skill",
    }
}

fn step_tile_of(seed: &'static StepSeed) -> AnyElement {
    if let Some(brand) = seed.brand {
        let title = seed.product.unwrap_or_default();
        return BrandTile::new()
            .brand(brand)
            .size(BrandTileSize::Lg)
            .title(title)
            .into_any_element();
    }
    div()
        .look(kind_tile_look())
        .data("aria-hidden", true)
        .child(WandIcon::new().look(Look::new().size_3p5()))
        .into_any_element()
}

fn call_status_of(status: StepStatus) -> CallStatus {
    match status {
        StepStatus::Running => CallStatus::Running,
        StepStatus::Waiting => CallStatus::Waiting,
        StepStatus::Done | StepStatus::Skipped => CallStatus::Done,
    }
}

fn status_key_of(status: StepStatus) -> &'static str {
    match status {
        StepStatus::Running => "running",
        StepStatus::Waiting => "waiting",
        StepStatus::Done => "done",
        StepStatus::Skipped => "skipped",
    }
}

fn timespan_of(run: StepRun) -> Timespan {
    Timespan {
        started_at: Some(run.started_at),
        ended_at: run.ended_at,
    }
}

fn done_duration_of(run: StepRun) -> String {
    let span = timespan_of(run);
    let end = run.ended_at.unwrap_or_default();
    let elapsed = elapsed_of(span, end);
    format_duration(elapsed)
}

fn subline_of(seed: &StepSeed, status: StepStatus) -> &'static str {
    match status {
        StepStatus::Done => seed.done_summary,
        StepStatus::Skipped => "Nothing was sent",
        StepStatus::Running | StepStatus::Waiting => seed.detail,
    }
}

fn chevron_turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new().rotate(0.0)
}

pub struct CallRow {
    key: Key,
    run: StepRun,
    is_last: bool,
    children: Vec<AnyElement>,
}

component!(CallRow);

#[allow(dead_code)]
impl CallRow {
    #[track_caller]
    pub fn new(run: StepRun) -> Self {
        Self {
            key: Key::here(),
            run,
            is_last: false,
            children: Vec::new(),
        }
    }

    pub fn is_last(mut self, is_last: bool) -> Self {
        self.is_last = is_last;
        self
    }
}

impl ParentElement for CallRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CallRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            run,
            is_last,
            children,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let details_id = use_id(window, cx);
        let seed = step_seed_of(run.id);
        let status = run.status;
        let is_skipped = status == StepStatus::Skipped;
        let is_running = status == StepStatus::Running;
        let is_done = status == StepStatus::Done;
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_open())]);
        let done_clock_look = cn([clock_look(), Look::new().tabular()]);
        let status_key = status_key_of(status);
        let fold_id = details_id.clone();

        div()
            .look(row_look())
            .when(!is_last, |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .bg(theme().border)
                                .absolute()
                                .left_3p5()
                                .top_8()
                                .bottom_1()
                                .w_px(),
                        )
                        .data("aria-hidden", true),
                )
            })
            .child(step_tile_of(seed))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                    .child(
                        html::button()
                            .look(toggle_look())
                            .aria_expanded(is_open())
                            .on_click({
                                let is_open = is_open.clone();
                                move |_| is_open.toggle()
                            })
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .h_7()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .truncate()
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(seed.title),
                                    )
                                    .map(|parent| {
                                        if is_skipped {
                                            return parent.child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .size_4()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .justify_center(),
                                                    )
                                                    .child(
                                                        MinusIcon::new().look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .size_4(),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().sr_only())
                                                            .child("Not run"),
                                                    ),
                                            );
                                        }
                                        parent.child(
                                            CallStatusMark::new().status(call_status_of(status)),
                                        )
                                    })
                                    .when(is_running, |parent| {
                                        parent.child(
                                            LiveDuration::new()
                                                .look(clock_look())
                                                .item(timespan_of(run))
                                                .is_running(true),
                                        )
                                    })
                                    .when(is_done, |parent| {
                                        parent.child(
                                            div()
                                                .look(done_clock_look)
                                                .child(done_duration_of(run)),
                                        )
                                    })
                                    .child(ChevronDownIcon::new().look(own_chevron_look)),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_h_5()
                                            .text_xs()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground.opacity(0.7)),
                                            )
                                            .child(kind_word_of(seed.kind)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new())
                                            .data("aria-hidden", true)
                                            .child(" · "),
                                    )
                                    .children([status_key].into_iter().map(|shown_key| {
                                        div()
                                            .id(shown_key)
                                            .look(
                                                Look::new()
                                                    .transition(Moves::OPACITY, 300, Curve::Default)
                                                    .starting(|look| look.opacity(0.0)),
                                            )
                                            .child(subline_of(seed, status))
                                    })),
                            ),
                    )
                    .child(
                        Fold::new().open(is_open()).id(fold_id).child(
                            div()
                                .look(details_look())
                                .child(
                                    div()
                                        .look(Look::new().flex().gap_1p5())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex_shrink_0(),
                                                )
                                                .child("Input"),
                                        )
                                        .child(div().look(Look::new().min_w_0()).child(seed.input)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().gap_1p5())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex_shrink_0(),
                                                )
                                                .child("Result"),
                                        )
                                        .child(
                                            div().look(Look::new().min_w_0()).child(seed.output),
                                        ),
                                ),
                        ),
                    )
                    .children(children),
            )
    }
}
