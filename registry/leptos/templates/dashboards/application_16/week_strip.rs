use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::data::{
    CAMPAIGNS, Campaign, SectionId, TODAY_INDEX, WEEK, WEEK_RANGE, WeekDay, campaign_of, channel_of,
};

const DAY_NUMBER: &str = "inline-flex size-6 items-center justify-center rounded-full text-[13px] font-medium tabular-nums";

const CHIP: &str = "chip-3d focus-visible:outline-ring relative flex h-7 min-w-0 cursor-pointer items-center rounded-md px-2 text-start text-xs font-medium transition-[scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 active:scale-[0.97]";

#[derive(Clone, Copy)]
struct WeekItem {
    campaign: &'static Campaign,
    from: usize,
    to: usize,
    lane: usize,
}

/// The days a campaign runs on this week, or none.
fn span_of(campaign: &'static Campaign) -> Option<(&'static Campaign, usize, usize)> {
    let from = campaign.week_from?;
    let to = campaign.week_to?;
    Some((campaign, from, to))
}

/// Each campaign takes the first row where the one before it has ended, so the strip is as
/// short as it can be.
fn items_of_week() -> Vec<WeekItem> {
    let spans = CAMPAIGNS.iter().filter_map(span_of);
    let mut running: Vec<(&'static Campaign, usize, usize)> = spans.collect();
    running.sort_by(|first, second| {
        let by_start = first.1.cmp(&second.1);
        let by_end = second.2.cmp(&first.2);
        by_start.then(by_end)
    });
    let mut items = Vec::new();
    let mut lane_ends: Vec<usize> = Vec::new();
    for (campaign, from, to) in running {
        let free = lane_ends.iter().position(|end| *end < from);
        let lane = free.unwrap_or(lane_ends.len());
        let is_new_lane = lane == lane_ends.len();
        if is_new_lane {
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

fn lane_count_of(items: &[WeekItem]) -> usize {
    let lanes = items.iter().map(|item| item.lane);
    let highest = lanes.max().unwrap_or(0);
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

fn caption_of(items: &[WeekItem], selected_id: Option<&str>) -> String {
    let Some(selected_id) = selected_id else {
        return String::from("Select a campaign to find it in the table");
    };
    let campaign = campaign_of(selected_id);
    let channel = channel_of(campaign.channel);
    let item = items
        .iter()
        .find(|candidate| candidate.campaign.id == selected_id);
    let Some(item) = item else {
        return format!("{}, {}", campaign.name, channel.name);
    };
    let span_words = span_words_of(item);
    format!("{}, {}, {span_words}", campaign.name, channel.name)
}

fn day_view(day: &'static WeekDay) -> impl IntoView {
    let is_today = day.index == TODAY_INDEX;
    let column = day.index + 1;
    let style = format!("grid-column:{column};grid-row:1");
    let today = today_class_of(is_today);
    let number_class = cn(&[DAY_NUMBER, today]);
    view! {
        <div
            class="text-muted-foreground relative flex flex-col items-center gap-0.5 py-1 text-xs"
            style=style
        >
            <span>{day.weekday}</span>
            <span class=number_class>{day.day_of_month}</span>
        </div>
    }
}

fn chip_view(
    item: WeekItem,
    selected_id: Signal<Option<&'static str>>,
    pressed: Signal<Option<&'static str>>,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let campaign = item.campaign;
    let channel = channel_of(campaign.channel);
    let color = series_color_of(channel.series);
    let start = item.from + 1;
    let end = item.to + 2;
    let row = item.lane + 2;
    let style = format!("--chip:{color};grid-column:{start} / {end};grid-row:{row}");
    let span_words = span_words_of(&item);
    let label = format!("{}, {}, {span_words}", campaign.name, channel.name);
    let press_key = format!("campaign-{}", campaign.id);
    let is_selected = move || selected_id.get() == Some(campaign.id);
    let class = move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        let selected = selected_class_of(is_selected());
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[CHIP, selected, pressed_look])
    };
    let aria_pressed = move || is_selected().to_string();
    let select = move |_| on_select.run(campaign.id);
    view! {
        <button
            type="button"
            aria-pressed=aria_pressed
            aria-label=label
            on:click=select
            style=style
            class=class
        >
            <span class="truncate">{campaign.name}</span>
        </button>
    }
}

/// The campaigns that run this week, laid on the days they run. Picking one finds it in the
/// table below.
#[component]
pub fn WeekStrip(
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let items = StoredValue::new(items_of_week());
    let lane_count = items.with_value(|current| lane_count_of(current));
    let rows_style = format!("grid-template-rows:auto repeat({lane_count}, 1.75rem)");
    let today_column = TODAY_INDEX + 1;
    let today_span = lane_count + 1;
    let today_style = format!("grid-column:{today_column};grid-row:1 / span {today_span}");
    let caption = Signal::derive(move || {
        let selected = selected_id.get();
        items.with_value(|current| caption_of(current, selected))
    });
    let days = move || {
        let week = WEEK.iter();
        let views = week.map(day_view);
        views.collect_view()
    };
    let chips = move || {
        let week_items = items.get_value();
        let views = week_items
            .into_iter()
            .map(|item| chip_view(item, selected_id, pressed, on_select));
        views.collect_view()
    };
    let description = move || {
        view! { <p class="text-muted-foreground text-xs">{WEEK_RANGE}</p> }
    };
    view! {
        <ChartCard title="Campaigns this week" section=SectionId::Week description=description>
            <div class="relative -mx-1 overflow-x-auto px-1">
                <div class="grid min-w-[28rem] grid-cols-7 gap-x-1 gap-y-1" style=rows_style>
                    <span
                        aria-hidden="true"
                        class="bg-foreground/[0.04] rounded-lg"
                        style=today_style
                    ></span>
                    {days}
                    {chips}
                </div>
            </div>
            <Swap swap_key=caption class="text-muted-foreground min-h-5 text-xs">
                {caption.get_untracked()}
            </Swap>
        </ChartCard>
    }
}
