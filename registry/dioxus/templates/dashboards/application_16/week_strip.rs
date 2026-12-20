use std::sync::LazyLock;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::data::{CAMPAIGNS, Campaign, TODAY_INDEX, WEEK, WEEK_RANGE, campaign_of, channel_of};

const DAY_NUMBER: &str = "inline-flex size-6 items-center justify-center rounded-full text-[13px] font-medium tabular-nums";

const CHIP: &str = "chip-3d focus-visible:outline-ring relative flex h-7 min-w-0 cursor-pointer items-center rounded-md px-2 text-start text-xs font-medium transition-[scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 active:scale-[0.97]";

struct WeekItem {
    campaign: &'static Campaign,
    from: usize,
    to: usize,
    lane: usize,
}

/// Each campaign takes the first row where the one before it has ended, so the strip is as
/// short as it can be.
fn items_of_week() -> Vec<WeekItem> {
    let mut running = Vec::new();
    for campaign in &CAMPAIGNS {
        let (Some(from), Some(to)) = (campaign.week_from, campaign.week_to) else {
            continue;
        };
        running.push((campaign, from, to));
    }
    running.sort_by(|first, second| {
        let by_start = first.1.cmp(&second.1);
        let by_longest = second.2.cmp(&first.2);
        by_start.then(by_longest)
    });
    let mut items = Vec::new();
    let mut lane_ends: Vec<usize> = Vec::new();
    for (campaign, from, to) in running {
        let free = lane_ends.iter().position(|end| *end < from);
        let lane = free.unwrap_or(lane_ends.len());
        if lane == lane_ends.len() {
            lane_ends.push(to);
        } else {
            lane_ends[lane] = to;
        }
        items.push(WeekItem {
            campaign,
            from,
            to,
            lane,
        });
    }
    items
}

static ITEMS: LazyLock<Vec<WeekItem>> = LazyLock::new(items_of_week);

fn lane_count() -> usize {
    let mut highest = 0;
    for item in ITEMS.iter() {
        highest = highest.max(item.lane);
    }
    highest + 1
}

fn today_class_of(is_today: bool) -> &'static str {
    if is_today {
        return "bg-primary text-primary-foreground";
    }
    ""
}

fn selected_class_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "outline-2 outline-offset-2 outline-primary";
    }
    ""
}

fn span_words_of(item: &WeekItem) -> String {
    let first = WEEK[item.from].weekday;
    let last = WEEK[item.to].weekday;
    if first == last {
        return first.to_string();
    }
    format!("{first} to {last}")
}

fn caption_of(selected_id: Option<&str>) -> String {
    let Some(selected_id) = selected_id else {
        return String::from("Select a campaign to find it in the table");
    };
    let campaign = campaign_of(selected_id);
    let channel = channel_of(campaign.channel);
    let found = ITEMS
        .iter()
        .find(|candidate| candidate.campaign.id == selected_id);
    let Some(item) = found else {
        return format!("{}, {}", campaign.name, channel.name);
    };
    let span = span_words_of(item);
    format!("{}, {}, {span}", campaign.name, channel.name)
}

/// One campaign of the week, as the chip that finds it in the table.
struct Chip {
    id: &'static str,
    name: &'static str,
    is_selected: bool,
    label: String,
    style: String,
    class: String,
}

fn chips_of(selected_id: Option<&str>, pressed: Option<&str>) -> Vec<Chip> {
    let mut chips = Vec::new();
    for item in ITEMS.iter() {
        let campaign = item.campaign;
        let channel = channel_of(campaign.channel);
        let is_selected = selected_id == Some(campaign.id);
        let press = format!("campaign-{}", campaign.id);
        let is_pressed = pressed == Some(press.as_str());
        let span = span_words_of(item);
        let label = format!("{}, {}, {span}", campaign.name, channel.name);
        let color = series_color_of(channel.series);
        let first_column = item.from + 1;
        let end_column = item.to + 2;
        let row = item.lane + 2;
        let style =
            format!("--chip:{color};grid-column:{first_column} / {end_column};grid-row:{row}");
        let selected = selected_class_of(is_selected);
        let pressed_class = pressed_quiet_of(is_pressed);
        let class = cn(&[CHIP, selected, pressed_class]);
        chips.push(Chip {
            id: campaign.id,
            name: campaign.name,
            is_selected,
            label,
            style,
            class,
        });
    }
    chips
}

fn day_class_of(index: usize) -> String {
    let is_today = index == TODAY_INDEX;
    let today = today_class_of(is_today);
    cn(&[DAY_NUMBER, today])
}

fn day_style_of(index: usize) -> String {
    let column = index + 1;
    format!("grid-column:{column};grid-row:1")
}

/// The campaigns that run this week, laid out by day. A chip finds its campaign in the table.
#[component]
pub fn WeekStrip(
    selected_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_select: EventHandler<&'static str>,
) -> Element {
    let caption = caption_of(selected_id);
    let lanes = lane_count();
    let rows_style = format!("grid-template-rows:auto repeat({lanes}, 1.75rem)");
    let today_column = TODAY_INDEX + 1;
    let today_rows = lanes + 1;
    let today_style = format!("grid-column:{today_column};grid-row:1 / span {today_rows}");
    let chips = chips_of(selected_id, pressed);
    rsx! {
        ChartCard {
            title: "Campaigns this week",
            section: "week",
            description: rsx! {
                p { class: "text-muted-foreground text-xs", "{WEEK_RANGE}" }
            },
            div { class: "relative -mx-1 overflow-x-auto px-1",
                div {
                    class: "grid min-w-[28rem] grid-cols-7 gap-x-1 gap-y-1",
                    style: rows_style,
                    span {
                        "aria-hidden": "true",
                        class: "bg-foreground/[0.04] rounded-lg",
                        style: today_style,
                    }
                    for day in WEEK.iter() {
                        div {
                            key: "{day.index}",
                            class: "text-muted-foreground relative flex flex-col items-center gap-0.5 py-1 text-xs",
                            style: day_style_of(day.index),
                            span { "{day.weekday}" }
                            span { class: day_class_of(day.index), "{day.day_of_month}" }
                        }
                    }
                    for chip in chips {
                        button {
                            key: "{chip.id}",
                            r#type: "button",
                            "aria-pressed": "{chip.is_selected}",
                            "aria-label": chip.label,
                            onclick: move |_| on_select.call(chip.id),
                            style: chip.style,
                            class: chip.class,
                            span { class: "truncate", "{chip.name}" }
                        }
                    }
                }
            }
            Swap {
                swap_key: caption.clone(),
                class: "text-muted-foreground min-h-5 text-xs",
                "{caption}"
            }
        }
    }
}
