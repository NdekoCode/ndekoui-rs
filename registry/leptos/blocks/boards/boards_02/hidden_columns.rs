use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::use_droppable;
use ndekoui_leptos::icons::EyeIcon;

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
    #[prop(into)] count: Signal<usize>,
    #[prop(into)] is_target: Signal<bool>,
    on_show: Callback<LaneId>,
) -> impl IntoView {
    let meta = lane.meta();
    let droppable = use_droppable(hidden_drop_id_of(lane));
    let row_class = move || cn(&[ROW, row_tint_of(is_target.get())]);
    let show_label = format!("Show the {} column", meta.label);
    let show_lane = move |_: ev::MouseEvent| on_show.run(lane);
    view! {
        <li data-ndekoui-dnd=move || droppable.mark() class=row_class>
            <LaneTile lane=lane />
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{meta.label}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{move || count.get()}</span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=show_label
                on_click=show_lane
                class="text-muted-foreground"
            >
                <EyeIcon />
            </Button>
        </li>
    }
}

/// Folded lanes gather at the end of the board. Each row still takes a
/// dropped card.
#[component]
pub fn HiddenColumns(
    #[prop(into)] lanes: Signal<Vec<LaneId>>,
    #[prop(into)] columns: Signal<Columns>,
    #[prop(into)] target_lane_id: Signal<Option<LaneId>>,
    on_show: Callback<LaneId>,
) -> impl IntoView {
    let row_of = move |lane: LaneId| {
        let count = Signal::derive(move || columns.with(|columns| columns[lane as usize].len()));
        let is_target = Signal::derive(move || target_lane_id.get() == Some(lane));
        view! { <HiddenLaneRow lane=lane count=count is_target=is_target on_show=on_show /> }
    };
    view! {
        <section
            aria-label="Hidden columns"
            class="bg-foreground/[0.03] flex w-60 shrink-0 snap-start flex-col rounded-xl"
        >
            <header class="flex h-11 items-center px-3">
                <h2 class="text-muted-foreground text-[13px] font-semibold">"Hidden columns"</h2>
            </header>
            <ul class="flex flex-col gap-0.5 px-1.5 pb-1.5">
                <For each=move || lanes.get() key=|lane| lane.value() let:lane>
                    {row_of(lane)}
                </For>
            </ul>
        </section>
    }
}
