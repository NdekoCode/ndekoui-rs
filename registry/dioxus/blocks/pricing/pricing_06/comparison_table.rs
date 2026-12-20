use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

fn band_class_of(plan: &Plan) -> String {
    let band = band_of(plan);
    cn(&["p-0", band])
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
fn PlanHead(plan: &'static Plan) -> Element {
    let price = format_price(plan.price);
    let band = band_of(plan);
    let class = cn(&[
        "relative isolate flex h-full flex-col gap-3 rounded-t-xl p-4",
        band,
    ]);
    rsx! {
        th { scope: "col", class: HEAD_CELL,
            div { class,
                if plan.is_featured {
                    Wash {}
                }
                span { class: "text-sm font-medium", "{plan.name}" }
                span { class: "flex flex-wrap items-baseline gap-x-1.5",
                    span { class: "text-2xl font-semibold tabular-nums", "{price}" }
                    span { class: "text-muted-foreground text-xs", "{plan.price_note}" }
                }
                Button {
                    size: ButtonSize::Sm,
                    variant: action_variant_of(plan),
                    href: "#",
                    class: "self-start",
                    "{plan.action}"
                }
            }
        }
    }
}

#[component]
fn GroupHead(group: &'static Group, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let row_fade = use_row_presence(presence.clone(), fade_presence());
    let title = use_row_presence(presence, motion);
    rsx! {
        tr {
            style: row_fade.style(),
            "data-ndekoui-presence": row_fade.mark(),
            onmounted: move |event| row_fade.on_mounted(event),
            th { scope: "rowgroup", class: "p-0 text-left font-medium",
                div {
                    class: "overflow-hidden",
                    style: title.style(),
                    "data-ndekoui-presence": title.mark(),
                    onmounted: move |event| title.on_mounted(event),
                    div { class: "pt-7 pb-2 text-sm", "{group.title}" }
                }
            }
            for plan in PLANS {
                td { key: "{plan.name}", class: band_class_of(plan) }
            }
        }
    }
}

/// One plan's cell of a row, folding its own height.
#[component]
fn FeatureCell(
    plan: &'static Plan,
    cell: Cell,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let fold = use_row_presence(presence, motion);
    rsx! {
        td { class: band_class_of(plan),
            div {
                class: "overflow-hidden",
                style: fold.style(),
                "data-ndekoui-presence": fold.mark(),
                onmounted: move |event| fold.on_mounted(event),
                div { class: "px-4 py-3",
                    CellMark { cell }
                }
            }
        }
    }
}

/// Every cell folds its own height, so the row closes from its tallest cell
/// down to nothing.
#[component]
fn FeatureRow(row: &'static Row, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let row_fade = use_row_presence(presence.clone(), fade_presence());
    let feature = use_row_presence(presence.clone(), motion);
    rsx! {
        tr {
            class: "hairline-b border-border",
            style: row_fade.style(),
            "data-ndekoui-presence": row_fade.mark(),
            onmounted: move |event| row_fade.on_mounted(event),
            th { scope: "row", class: "p-0 text-left font-normal",
                div {
                    class: "overflow-hidden",
                    style: feature.style(),
                    "data-ndekoui-presence": feature.mark(),
                    onmounted: move |event| feature.on_mounted(event),
                    div { class: "py-3 pe-4 text-pretty", "{row.feature}" }
                }
            }
            for plan in PLANS {
                FeatureCell {
                    key: "{plan.name}",
                    plan,
                    cell: row.cells.of(plan.id),
                    presence: presence.clone(),
                    motion,
                }
            }
        }
    }
}

/// A group's title or one of its rows: a key keeps the same kind of line.
#[component]
fn TableLine(
    group: &'static Group,
    line: Line,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let Line::Feature(row) = line else {
        return rsx! {
            GroupHead { group, presence, motion }
        };
    };
    rsx! {
        FeatureRow { row, presence, motion }
    }
}

/// A group's title and rows, coming and going as Only differences flips.
#[component]
fn GroupBody(group: &'static Group, is_only_differences: bool, motion: PresenceMotion) -> Element {
    let lines = lines_of(group, is_only_differences);
    let list = use_presence_list(&lines, line_key_of, PresenceMode::Sync);
    let rows = list.rows();
    rsx! {
        tbody {
            for line in rows {
                TableLine {
                    key: "{line.key}",
                    group,
                    line: line.item,
                    presence: line.presence,
                    motion,
                }
            }
        }
    }
}

/// The plans side by side under a header that sticks, with the rows every
/// plan shares folding away on demand.
#[component]
pub fn ComparisonTable(
    is_only_differences: bool,
    on_only_differences_change: EventHandler<bool>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    rsx! {
        table { class: "w-full table-fixed text-[13px]",
            caption { class: "sr-only", "The plans of Larchwork compared feature by feature" }
            colgroup {
                col { class: "w-[34%]" }
                for plan in PLANS {
                    col { key: "{plan.name}" }
                }
            }
            thead {
                tr {
                    th { scope: "col", class: HEAD_CELL,
                        div { class: "flex h-full flex-col justify-end gap-3 py-4 pe-4",
                            span { class: "text-sm font-medium", "Features" }
                            DifferencesSwitch {
                                is_on: is_only_differences,
                                on_change: on_only_differences_change,
                            }
                        }
                    }
                    for plan in PLANS {
                        PlanHead { key: "{plan.name}", plan }
                    }
                }
            }
            for group in GROUPS {
                GroupBody {
                    key: "{group.id}",
                    group,
                    is_only_differences,
                    motion,
                }
            }
        }
    }
}
