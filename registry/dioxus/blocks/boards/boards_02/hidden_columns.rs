use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::use_droppable;
use ndekoui_dioxus::icons::EyeIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::board_lane::LaneTile;
use super::board_moves::hidden_drop_id_of;
use super::data::{Columns, LaneId};

const ROW: &str =
    "flex h-10 items-center gap-2 rounded-lg pr-1 pl-2.5 transition-colors duration-150";

const ROW_TARGET: &str = "bg-primary/[0.08]";

fn row_tint_of(is_target: bool) -> &'static str {
    if is_target {
        return ROW_TARGET;
    }
    ""
}

/// One folded lane: its count, a button that shows it again, and a drop
/// target that sends a card to the end of the lane.
#[component]
fn HiddenLaneRow(
    lane: LaneId,
    count: usize,
    is_target: bool,
    on_show: EventHandler<LaneId>,
) -> Element {
    let meta = lane.meta();
    let droppable = use_droppable(hidden_drop_id_of(lane));
    let row_class = cn(&[ROW, row_tint_of(is_target)]);
    let show_label = format!("Show the {} column", meta.label);
    rsx! {
        li { "data-ndekoui-dnd": droppable.mark(), class: row_class,
            LaneTile { lane }
            span { class: "min-w-0 flex-1 truncate text-[13px] font-medium", "{meta.label}" }
            span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: show_label,
                onclick: move |_| on_show.call(lane),
                class: "text-muted-foreground",
                EyeIcon {}
            }
        }
    }
}

/// Folded lanes gather at the end of the board. Each row still takes a
/// dropped card.
#[component]
pub fn HiddenColumns(
    lanes: Vec<LaneId>,
    columns: Columns,
    target_lane_id: Option<LaneId>,
    on_show: EventHandler<LaneId>,
) -> Element {
    rsx! {
        section {
            aria_label: "Hidden columns",
            class: "bg-foreground/[0.03] flex w-60 shrink-0 snap-start flex-col rounded-xl",
            header { class: "flex h-11 items-center px-3",
                h2 { class: "text-muted-foreground text-[13px] font-semibold", "Hidden columns" }
            }
            ul { class: "flex flex-col gap-0.5 px-1.5 pb-1.5",
                for lane in lanes {
                    HiddenLaneRow {
                        key: "{lane:?}",
                        lane,
                        count: columns[lane as usize].len(),
                        is_target: target_lane_id == Some(lane),
                        on_show,
                    }
                }
            }
        }
    }
}
