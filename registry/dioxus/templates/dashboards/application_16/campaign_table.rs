use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::ArrowUpIcon;
use ndekoui_dioxus::motion::{CubicBezier, Transition, use_layout_slide};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::campaign_sort::{
    SORT_COLUMNS, SortColumn, SortDirection, SortKey, sort_sentence_of, sorted_campaigns,
};
use super::chart_card::ChartCard;
use super::data::{CAMPAIGNS, CHANNELS, Campaign, CampaignStatus, Channel};
use super::format::{COUNT_FORMAT, MONEY_FORMAT, PRECISE_MONEY_FORMAT, format_with};
use super::period_data::{CampaignTotals, PeriodData};

/// Motion's own transition for a `layout` element that names none.
const LAYOUT_TRANSITION: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

/// The classes of `TableRow`: a campaign row is drawn as its own `tr` so it can slide to its
/// new place, as motion's `motion.create(TableRow)` does.
const TABLE_ROW: &str = "hairline-b border-border hover:bg-foreground/[0.025] data-[state=selected]:bg-primary/[0.06] transition-colors";

const SORT_BUTTON: &str = "group/sort focus-visible:ring-ring/25 hover:text-foreground flex h-10 w-full cursor-pointer items-center gap-1 px-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const SORT_ARROW: &str = "size-3 transition-[opacity,rotate] duration-150 ease-(--ease-out-strong)";

const CAMPAIGN_BUTTON: &str = "focus-visible:ring-ring/25 flex max-w-full cursor-pointer items-center gap-2 rounded-md text-start text-[13px] font-medium outline-none focus-visible:ring-[3px]";

const FIGURE: &str = "inline-block tabular-nums transition-opacity duration-300 starting:opacity-0";

fn status_dot_of(status: CampaignStatus) -> &'static str {
    match status {
        CampaignStatus::Live => "bg-success",
        CampaignStatus::Paused => "bg-muted-foreground/45",
    }
}

fn status_word_of(status: CampaignStatus) -> &'static str {
    match status {
        CampaignStatus::Live => "Live",
        CampaignStatus::Paused => "Paused",
    }
}

fn figures_of(totals: CampaignTotals) -> Vec<String> {
    let spend = format_with(&MONEY_FORMAT, totals.spend);
    let clicks = format_with(&COUNT_FORMAT, totals.clicks);
    let leads = format_with(&COUNT_FORMAT, totals.leads);
    let cost = format_with(&PRECISE_MONEY_FORMAT, totals.cost_per_lead);
    vec![spend, clicks, leads, cost]
}

fn aria_sort_of(column: &SortColumn, sort_key: SortKey, direction: SortDirection) -> &'static str {
    if column.key != sort_key {
        return "none";
    }
    if direction == SortDirection::Asc {
        return "ascending";
    }
    "descending"
}

fn arrow_class_of(is_active: bool, direction: SortDirection) -> &'static str {
    if !is_active {
        return "opacity-0 group-hover/sort:opacity-40";
    }
    if direction == SortDirection::Desc {
        return "rotate-180 opacity-100";
    }
    "opacity-100"
}

fn state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
}

fn class_if(is_on: bool, class: &'static str) -> &'static str {
    if is_on {
        return class;
    }
    ""
}

/// A figure that changes is drawn again and fades in: the whole table changes with the period,
/// and a row that travels keeps plain text.
#[component]
fn Figure(text: String) -> Element {
    let keyed = [text];
    rsx! {
        for shown in keyed {
            span { key: "{shown}", class: FIGURE, "{shown}" }
        }
    }
}

/// The head of one column: a button that sorts the table by it.
struct SortHead {
    key: SortKey,
    label: &'static str,
    aria_sort: &'static str,
    class: String,
    arrow_class: String,
}

fn sort_heads_of(
    sort_key: SortKey,
    direction: SortDirection,
    pressed: Option<&'static str>,
) -> Vec<SortHead> {
    let mut heads = Vec::new();
    for column in &SORT_COLUMNS {
        let is_active = column.key == sort_key;
        let is_pressed = pressed == Some(column.key.press());
        let numeric = class_if(column.is_numeric, "justify-end");
        let active = class_if(is_active, "text-foreground");
        let pressed_class = pressed_quiet_of(is_pressed);
        let class = cn(&[SORT_BUTTON, numeric, active, pressed_class]);
        let arrow = arrow_class_of(is_active, direction);
        let arrow_class = cn(&[SORT_ARROW, arrow]);
        heads.push(SortHead {
            key: column.key,
            label: column.label,
            aria_sort: aria_sort_of(column, sort_key, direction),
            class,
            arrow_class,
        });
    }
    heads
}

/// One campaign of the table, with its figures for the period.
struct CampaignRow {
    id: &'static str,
    name: &'static str,
    is_selected: bool,
    dot_class: String,
    status_word: &'static str,
    figures: Vec<String>,
}

fn campaign_row_of(
    campaign: &'static Campaign,
    data: &PeriodData,
    selected_id: Option<&str>,
) -> CampaignRow {
    let totals = data.campaign_totals(campaign.id);
    let status_dot = status_dot_of(campaign.status);
    CampaignRow {
        id: campaign.id,
        name: campaign.name,
        is_selected: selected_id == Some(campaign.id),
        dot_class: cn(&["size-1.5 shrink-0 rounded-full", status_dot]),
        status_word: status_word_of(campaign.status),
        figures: figures_of(totals),
    }
}

/// The campaigns of one channel under its subtotals.
struct ChannelGroup {
    name: &'static str,
    dot_style: String,
    count: String,
    subtotals: Vec<String>,
    order_key: String,
    rows: Vec<CampaignRow>,
}

fn members_of(channel: &Channel) -> Vec<&'static Campaign> {
    let mut members = Vec::new();
    for campaign in &CAMPAIGNS {
        if campaign.channel == channel.id {
            members.push(campaign);
        }
    }
    members
}

fn channel_groups_of(
    data: &PeriodData,
    sort_key: SortKey,
    direction: SortDirection,
    selected_id: Option<&str>,
) -> Vec<ChannelGroup> {
    let mut groups = Vec::new();
    for channel in &CHANNELS {
        let members = members_of(channel);
        let sorted = sorted_campaigns(&members, data, sort_key, direction);
        let ids: Vec<&str> = sorted.iter().map(|campaign| campaign.id).collect();
        let order_key = ids.join(",");
        let mut rows = Vec::new();
        for campaign in sorted {
            rows.push(campaign_row_of(campaign, data, selected_id));
        }
        let color = series_color_of(channel.series);
        let group_totals = data.group_totals(channel.id);
        groups.push(ChannelGroup {
            name: channel.name,
            dot_style: format!("background-color:{color}"),
            count: count_of(members.len(), "campaign", None),
            subtotals: figures_of(group_totals),
            order_key,
            rows,
        });
    }
    groups
}

/// The order of every row, so the rows slide when it changes.
fn layout_of(groups: &[ChannelGroup]) -> String {
    let keys: Vec<&str> = groups
        .iter()
        .map(|group| group.order_key.as_str())
        .collect();
    keys.join(";")
}

/// The campaigns grouped by channel with their subtotals. A column head sorts every group, and
/// the rows slide to their new places.
#[component]
pub fn CampaignTable(
    data: &'static PeriodData,
    sort_key: SortKey,
    sort_direction: SortDirection,
    selected_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_sort: EventHandler<SortKey>,
    on_select: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let sentence = sort_sentence_of(sort_key, sort_direction);
    let heads = sort_heads_of(sort_key, sort_direction, pressed);
    let groups = channel_groups_of(data, sort_key, sort_direction, selected_id);
    let layout = layout_of(&groups);
    // Measures the rows before the table below changes the page.
    slide.follow(&layout, &LAYOUT_TRANSITION, should_reduce_motion());
    rsx! {
        ChartCard {
            title: "Campaigns",
            section: "campaigns",
            description: rsx! {
                Swap { swap_key: sentence.clone(), class: "text-muted-foreground text-xs", "{sentence}" }
            },
            div { class: "-mx-3",
                Table { class: "min-w-[34rem]",
                    TableHeader {
                        TableRow { class: "hover:bg-transparent",
                            for head in heads {
                                TableHead {
                                    key: "{head.label}",
                                    aria_sort: head.aria_sort,
                                    class: "p-0",
                                    button {
                                        r#type: "button",
                                        onclick: move |_| on_sort.call(head.key),
                                        class: head.class,
                                        "{head.label}"
                                        ArrowUpIcon { class: head.arrow_class }
                                    }
                                }
                            }
                        }
                    }
                    TableBody {
                        for group in groups {
                            TableRow {
                                key: "{group.name}",
                                class: "bg-foreground/[0.03] hover:bg-foreground/[0.03]",
                                TableCell { class: "py-2",
                                    span { class: "flex items-center gap-2 text-xs font-medium",
                                        span {
                                            "aria-hidden": "true",
                                            class: "size-2 shrink-0 rounded-full",
                                            style: group.dot_style,
                                        }
                                        "{group.name}"
                                        span { class: "text-muted-foreground font-normal",
                                            "{group.count}"
                                        }
                                    }
                                }
                                for (index, subtotal) in group.subtotals.into_iter().enumerate() {
                                    TableCell {
                                        key: "{index}",
                                        class: "text-muted-foreground py-2 text-end text-xs",
                                        Figure { text: subtotal }
                                    }
                                }
                            }
                            for row in group.rows {
                                tr {
                                    key: "{row.id}",
                                    "data-slot": "table-row",
                                    class: cn(&[TABLE_ROW, "cursor-pointer"]),
                                    "data-state": state_of(row.is_selected),
                                    "data-ndekoui-slide-item": slide.mark(),
                                    onmounted: move |event| slide.on_mounted(event),
                                    onclick: move |_| on_select.call(row.id),
                                    TableCell { class: "min-w-44",
                                        button {
                                            r#type: "button",
                                            "aria-pressed": "{row.is_selected}",
                                            class: CAMPAIGN_BUTTON,
                                            span {
                                                "aria-hidden": "true",
                                                class: row.dot_class,
                                            }
                                            span { class: "truncate", "{row.name}" }
                                            span { class: "sr-only", "{row.status_word}" }
                                        }
                                    }
                                    for (index, figure) in row.figures.into_iter().enumerate() {
                                        TableCell { key: "{index}", class: "text-end",
                                            Figure { text: figure }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
