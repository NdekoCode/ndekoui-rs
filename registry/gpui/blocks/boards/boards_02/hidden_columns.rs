use gpui::Role;
use ndekoui_gpui::dnd::use_droppable;
use ndekoui_gpui::icons::EyeIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::board_lane::LaneTile;
use super::board_moves::hidden_drop_id_of;
use super::data::{Columns, LaneId};

fn row_look() -> Look {
    Look::new()
        .flex()
        .h_10()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .pr_1()
        .pl_2p5()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn row_target_look() -> Look {
    Look::new().bg(theme().primary.opacity(0.08))
}

fn row_tint_of(is_target: bool) -> Look {
    if is_target {
        return row_target_look();
    }
    Look::new()
}

struct HiddenLaneRow {
    key: Key,
    lane: LaneId,
    count: usize,
    is_target: bool,
    on_show: EventHandler<LaneId>,
}

component!(HiddenLaneRow);

impl HiddenLaneRow {
    #[track_caller]
    pub fn new(lane: LaneId) -> Self {
        Self {
            key: Key::here(),
            lane,
            count: 0,
            is_target: false,
            on_show: Callback::new(|_| {}),
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_target(mut self, is_target: bool) -> Self {
        self.is_target = is_target;
        self
    }

    pub fn on_show(mut self, on_show: impl Fn(LaneId) + 'static) -> Self {
        self.on_show = Callback::new(on_show);
        self
    }
}

impl RenderOnce for HiddenLaneRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            lane,
            count,
            is_target,
            on_show,
            ..
        } = self;

        let meta = lane.meta();
        let droppable = use_droppable(window, cx, hidden_drop_id_of(lane));
        let own_row_look = cn([row_look(), row_tint_of(is_target)]);
        let show_label = format!("Show the {} column", meta.label);
        div()
            .look(own_row_look)
            .child(LaneTile::new(lane))
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(meta.label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(count.to_string()),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(show_label)
                    .on_click(move |_| on_show.call(lane))
                    .child(EyeIcon::new()),
            )
            .child(droppable.probe())
    }
}

pub struct HiddenColumns {
    key: Key,
    lanes: Vec<LaneId>,
    columns: Columns,
    target_lane_id: Option<LaneId>,
    on_show: EventHandler<LaneId>,
}

component!(HiddenColumns);

#[allow(dead_code)]
impl HiddenColumns {
    #[track_caller]
    pub fn new(lanes: Vec<LaneId>, columns: Columns) -> Self {
        Self {
            key: Key::here(),
            lanes,
            columns,
            target_lane_id: None,
            on_show: Callback::new(|_| {}),
        }
    }

    pub fn target_lane_id(mut self, target_lane_id: LaneId) -> Self {
        self.target_lane_id = Some(target_lane_id);
        self
    }

    pub fn on_show(mut self, on_show: impl Fn(LaneId) + 'static) -> Self {
        self.on_show = Callback::new(on_show);
        self
    }
}

impl RenderOnce for HiddenColumns {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lanes,
            columns,
            target_lane_id,
            on_show,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .w(rems(15.0))
                    .flex_shrink_0()
                    .flex_col()
                    .rounded(theme().radius_xl),
            )
            .role(Role::Region)
            .aria_label("Hidden columns")
            .child(
                div()
                    .look(Look::new().flex().h_11().items_center().px_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Hidden columns"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5().px_1p5().pb_1p5())
                    .role(Role::List)
                    .children(lanes.into_iter().map(|lane| {
                        HiddenLaneRow::new(lane)
                            .key(format!("{lane:?}"))
                            .count(columns[lane as usize].len())
                            .is_target(target_lane_id == Some(lane))
                            .on_show({
                                let on_show = on_show.clone();
                                move |event| on_show.call(event)
                            })
                    })),
            )
    }
}
