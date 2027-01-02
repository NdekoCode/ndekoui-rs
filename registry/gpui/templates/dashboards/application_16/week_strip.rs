use std::sync::LazyLock;

use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::chat_motion::Swap;

use super::chart_card::ChartCard;
use super::data::{CAMPAIGNS, Campaign, TODAY_INDEX, WEEK, WEEK_RANGE, campaign_of, channel_of};

fn day_number_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn chip_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .relative()
        .flex()
        .h_7()
        .min_w_0()
        .cursor_pointer()
        .items_center()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .focus_visible(|look| look.outline(px(2.0), theme().ring).outline_offset(px(2.0)))
        .active(|look| look.scale(0.97))
}

struct WeekItem {
    campaign: &'static Campaign,
    from: usize,
    to: usize,
    lane: usize,
}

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

fn today_look_of(is_today: bool) -> Look {
    if is_today {
        return Look::new()
            .bg(theme().primary)
            .text_color(theme().primary_foreground);
    }
    Look::new()
}

fn selected_look_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new()
            .outline(px(2.0), theme().primary)
            .outline_offset(px(2.0));
    }
    Look::new()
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

#[derive(Clone)]
struct Chip {
    id: &'static str,
    name: &'static str,
    is_selected: bool,
    label: String,
    style: Look,
    look: Look,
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
        let style = Look::new()
            .var("chip", color)
            .col_start(first_column as i16)
            .col_end(end_column as i16)
            .row_start(row as i16);
        let selected = selected_look_of(is_selected);
        let pressed_look = pressed_quiet_of(is_pressed);
        let look = cn([chip_look(), selected, pressed_look]);
        chips.push(Chip {
            id: campaign.id,
            name: campaign.name,
            is_selected,
            label,
            style,
            look,
        });
    }
    chips
}

fn day_look_of(index: usize) -> Look {
    let is_today = index == TODAY_INDEX;
    let today = today_look_of(is_today);
    cn([day_number_look(), today])
}

fn day_style_of(index: usize) -> Look {
    let column = index + 1;
    Look::new().col_start(column as i16).row_start(1)
}

pub struct WeekStrip {
    key: Key,
    selected_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_select: EventHandler<&'static str>,
}

component!(WeekStrip);
ndekoui_gpui::default_new!(WeekStrip);

#[allow(dead_code)]
impl WeekStrip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            selected_id: None,
            pressed: None,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = Some(selected_id);
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for WeekStrip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            selected_id,
            pressed,
            on_select,
            ..
        } = self;

        let caption = caption_of(selected_id);
        let lanes = lane_count();
        let today_column = TODAY_INDEX + 1;
        let today_rows = lanes + 1;
        let today_style = Look::new()
            .col_start(today_column as i16)
            .row_span(today_rows as u16)
            .row_start(1);
        let chips = chips_of(selected_id, pressed);
        ChartCard::new()
            .title("Campaigns this week")
            .section("week")
            .description(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(WEEK_RANGE)
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().relative().mx_neg_1().overflow_x_scroll().px_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .min_w(rems(28.0))
                                    .grid_cols(7)
                                    .gap_x_1()
                                    .gap_y_1(),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.04))
                                            .rounded(theme().radius_lg),
                                        today_style,
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .children(WEEK.iter().map(|day| {
                                div()
                                    .id(day.index)
                                    .look(cn([
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .relative()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap_0p5()
                                            .py_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                        day_style_of(day.index),
                                    ]))
                                    .child(div().child(day.weekday))
                                    .child(
                                        div()
                                            .look(day_look_of(day.index))
                                            .child(day.day_of_month.to_string()),
                                    )
                            }))
                            .children(chips.into_iter().map(|chip| {
                                html::button()
                                    .key(chip.id)
                                    .look(cn([chip.style.clone(), chip.look.clone()]))
                                    .aria_pressed(chip.is_selected)
                                    .aria_label(chip.label.clone())
                                    .on_click({
                                        let chip = chip.clone();
                                        let on_select = on_select.clone();
                                        move |_| on_select.call(chip.id)
                                    })
                                    .child(div().look(Look::new().truncate()).child(chip.name))
                            })),
                    ),
            )
            .child(
                Swap::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .min_h_5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .swap_key(caption.clone())
                    .content(move || caption.clone()),
            )
    }
}
