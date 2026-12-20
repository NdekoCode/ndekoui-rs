use leptos::prelude::*;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::{fade_presence, row_presence_of};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::wash::Wash;

use super::cell_mark::CellMark;
use super::comparison::{action_variant_of, format_price, visible_rows_of};
use super::data::{Cell, GROUPS, Group, PLANS, Plan, Row};
use super::differences_switch::DifferencesSwitch;

/// The featured plan keeps one quiet band of tint from its header to its
/// last row.
const FEATURED_BAND: &str = "bg-primary/[0.03] dark:bg-primary/[0.05]";

/// The line under the header is drawn by each cell, so it stays with the
/// header while it sticks. The one-pixel height lets the content fill the
/// cell, so the featured band reaches its top.
const HEAD_CELL: &str = "bg-background sticky top-0 z-10 h-px p-0 text-left align-bottom font-normal shadow-[inset_0_calc(var(--hairline)*-1)_0_var(--border)]";

const TITLE_KEY: &str = "title";

/// What a group's body draws: its title, then its rows.
#[derive(Clone, Copy, PartialEq)]
enum Line {
    Title,
    Feature(&'static Row),
}

fn band_of(plan: &Plan) -> &'static str {
    if plan.is_featured {
        return FEATURED_BAND;
    }
    ""
}

fn line_key_of(line: &Line) -> &'static str {
    match line {
        Line::Title => TITLE_KEY,
        Line::Feature(row) => row.id,
    }
}

/// The title comes while the group has a row to show.
fn lines_of(group: &'static Group, is_only_differences: bool) -> Vec<Line> {
    let rows = visible_rows_of(group, is_only_differences);
    let mut lines = Vec::new();
    if !rows.is_empty() {
        lines.push(Line::Title);
    }
    for row in rows {
        lines.push(Line::Feature(row));
    }
    lines
}

#[component]
fn PlanHead(plan: &'static Plan) -> impl IntoView {
    let price = format_price(plan.price);
    let band = band_of(plan);
    let class = cn(&[
        "relative isolate flex h-full flex-col gap-3 rounded-t-xl p-4",
        band,
    ]);
    view! {
        <th scope="col" class=HEAD_CELL>
            <div class=class>
                {plan.is_featured.then(|| view! { <Wash /> })}
                <span class="text-sm font-medium">{plan.name}</span>
                <span class="flex flex-wrap items-baseline gap-x-1.5">
                    <span class="text-2xl font-semibold tabular-nums">{price}</span>
                    <span class="text-muted-foreground text-xs">{plan.price_note}</span>
                </span>
                <Button
                    size=ButtonSize::Sm
                    variant=action_variant_of(plan)
                    href="#"
                    class="self-start"
                >
                    {plan.action}
                </Button>
            </div>
        </th>
    }
}

/// A plan's empty cell beside a group title, tinted for the featured plan.
fn band_cell_of(plan: &'static Plan) -> impl IntoView + use<> {
    let band = band_of(plan);
    let class = cn(&["p-0", band]);
    view! { <td class=class /> }
}

#[component]
fn GroupHead(
    group: &'static Group,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let row_fade = use_row_presence(presence.clone(), fade_presence());
    let title = use_row_presence(presence, motion);
    let cells = PLANS.iter().map(band_cell_of).collect_view();
    view! {
        <tr style=move || row_fade.style() node_ref=row_fade.node()>
            <th scope="rowgroup" class="p-0 text-left font-medium">
                <div class="overflow-hidden" style=move || title.style() node_ref=title.node()>
                    <div class="pt-7 pb-2 text-sm">{group.title}</div>
                </div>
            </th>
            {cells}
        </tr>
    }
}

/// One plan's cell of a row, folding its own height.
#[component]
fn FeatureCell(
    plan: &'static Plan,
    cell: Cell,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let fold = use_row_presence(presence, motion);
    let band = band_of(plan);
    let class = cn(&["p-0", band]);
    view! {
        <td class=class>
            <div class="overflow-hidden" style=move || fold.style() node_ref=fold.node()>
                <div class="px-4 py-3">
                    <CellMark cell=cell />
                </div>
            </div>
        </td>
    }
}

/// Every cell folds its own height, so the row closes from its tallest cell
/// down to nothing.
#[component]
fn FeatureRow(
    row: &'static Row,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let row_fade = use_row_presence(presence.clone(), fade_presence());
    let feature = use_row_presence(presence.clone(), motion);
    let cells = PLANS
        .iter()
        .map(|plan| {
            let cell = row.cells.of(plan.id);
            let cell_presence = presence.clone();
            view! { <FeatureCell plan=plan cell=cell presence=cell_presence motion=motion /> }
        })
        .collect_view();
    view! {
        <tr
            class="hairline-b border-border"
            style=move || row_fade.style()
            node_ref=row_fade.node()
        >
            <th scope="row" class="p-0 text-left font-normal">
                <div
                    class="overflow-hidden"
                    style=move || feature.style()
                    node_ref=feature.node()
                >
                    <div class="py-3 pe-4 text-pretty">{row.feature}</div>
                </div>
            </th>
            {cells}
        </tr>
    }
}

fn line_view_of(
    group: &'static Group,
    line: Line,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> AnyView {
    let Line::Feature(row) = line else {
        return view! { <GroupHead group=group presence=presence motion=motion /> }.into_any();
    };
    view! { <FeatureRow row=row presence=presence motion=motion /> }.into_any()
}

/// A group's title and rows, coming and going as Only differences flips.
#[component]
fn GroupBody(
    group: &'static Group,
    is_only_differences: Signal<bool>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let lines = Signal::derive(move || lines_of(group, is_only_differences.get()));
    let list = use_presence_list(lines, line_key_of, PresenceMode::Sync);
    view! {
        <tbody>
            <For each=move || list.rows() key=|line| line.key let:line>
                {line_view_of(group, line.item, line.presence, motion)}
            </For>
        </tbody>
    }
}

/// The plans side by side under a header that sticks, with the rows every
/// plan shares folding away on demand.
#[component]
pub fn ComparisonTable(
    #[prop(into)] is_only_differences: Signal<bool>,
    on_only_differences_change: Callback<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let columns = move || PLANS.iter().map(|_| view! { <col /> }).collect_view();
    let heads = move || {
        PLANS
            .iter()
            .map(|plan| view! { <PlanHead plan=plan /> })
            .collect_view()
    };
    let bodies = move || {
        GROUPS
            .iter()
            .map(|group| {
                view! {
                    <GroupBody
                        group=group
                        is_only_differences=is_only_differences
                        motion=motion
                    />
                }
            })
            .collect_view()
    };
    view! {
        <table class="w-full table-fixed text-[13px]">
            <caption class="sr-only">"The plans of Larchwork compared feature by feature"</caption>
            <colgroup>
                <col class="w-[34%]" />
                {columns}
            </colgroup>
            <thead>
                <tr>
                    <th scope="col" class=HEAD_CELL>
                        <div class="flex h-full flex-col justify-end gap-3 py-4 pe-4">
                            <span class="text-sm font-medium">"Features"</span>
                            <DifferencesSwitch
                                is_on=is_only_differences
                                on_change=on_only_differences_change
                            />
                        </div>
                    </th>
                    {heads}
                </tr>
            </thead>
            {bodies}
        </table>
    }
}
