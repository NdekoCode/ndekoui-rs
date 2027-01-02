use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowUpIcon;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_layout_slide};
use ndekoui_gpui::prelude::*;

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

const LAYOUT_TRANSITION: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

fn sort_button_look() -> Look {
    Look::new()
        .group("sort")
        .flex()
        .h_10()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .px_3()
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn sort_arrow_look() -> Look {
    Look::new()
        .size_3()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
}

fn campaign_button_look() -> Look {
    Look::new()
        .flex()
        .max_w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn figure_look() -> Look {
    Look::new()
        .block()
        .tabular()
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn status_dot_of(status: CampaignStatus) -> Look {
    match status {
        CampaignStatus::Live => Look::new().bg(theme().success),
        CampaignStatus::Paused => Look::new().bg(theme().muted_foreground.opacity(0.45)),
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

/// A column says aloud which way it is sorted.
fn spoken_head_of(column: &SortColumn, sort_key: SortKey, direction: SortDirection) -> String {
    let label = column.label;
    if column.key != sort_key {
        return label.to_string();
    }
    if direction == SortDirection::Asc {
        return format!("{label}, sorted ascending");
    }
    format!("{label}, sorted descending")
}

fn arrow_look_of(is_active: bool, direction: SortDirection) -> Look {
    if !is_active {
        return Look::new()
            .opacity(0.0)
            .group_hover("sort", |look| look.opacity(0.4));
    }
    if direction == SortDirection::Desc {
        return Look::new().rotate(180.0).opacity(1.0);
    }
    Look::new().opacity(1.0)
}

fn look_if(is_on: bool, look: Look) -> Look {
    if is_on {
        return look;
    }
    Look::new()
}

struct Figure {
    key: Key,
    text: String,
}

roots!(Figure);

impl Figure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderRoots for Figure {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { text, .. } = self;

        let keyed = [text];
        Roots::new().children(
            keyed
                .into_iter()
                .map(|shown| div().id(shown.clone()).look(figure_look()).child(shown)),
        )
    }
}

#[derive(Clone)]
struct SortHead {
    key: SortKey,
    label: &'static str,
    spoken: String,
    look: Look,
    arrow_look: Look,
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
        let numeric = look_if(column.is_numeric, Look::new().justify_end());
        let active = look_if(is_active, Look::new().text_color(theme().foreground));
        let pressed_look = pressed_quiet_of(is_pressed);
        let look = cn([sort_button_look(), numeric, active, pressed_look]);
        let arrow = arrow_look_of(is_active, direction);
        let arrow_look = cn([sort_arrow_look(), arrow]);
        heads.push(SortHead {
            key: column.key,
            label: column.label,
            spoken: spoken_head_of(column, sort_key, direction),
            look,
            arrow_look,
        });
    }
    heads
}

#[derive(Clone)]
struct CampaignRow {
    id: &'static str,
    name: &'static str,
    is_selected: bool,
    dot_look: Look,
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
        dot_look: cn([
            Look::new().size_1p5().flex_shrink_0().rounded_full(),
            status_dot,
        ]),
        status_word: status_word_of(campaign.status),
        figures: figures_of(totals),
    }
}

struct ChannelGroup {
    name: &'static str,
    dot_style: Look,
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
            dot_style: Look::new().bg(color),
            count: count_of(members.len(), "campaign", None),
            subtotals: figures_of(group_totals),
            order_key,
            rows,
        });
    }
    groups
}

fn layout_of(groups: &[ChannelGroup]) -> String {
    let keys: Vec<&str> = groups
        .iter()
        .map(|group| group.order_key.as_str())
        .collect();
    keys.join(";")
}

pub struct CampaignTable {
    key: Key,
    data: &'static PeriodData,
    sort_key: SortKey,
    sort_direction: SortDirection,
    selected_id: Option<&'static str>,
    pressed: Option<&'static str>,
    on_sort: EventHandler<SortKey>,
    on_select: EventHandler<&'static str>,
}

component!(CampaignTable);

#[allow(dead_code)]
impl CampaignTable {
    #[track_caller]
    pub fn new(
        data: &'static PeriodData,
        sort_key: SortKey,
        sort_direction: SortDirection,
    ) -> Self {
        Self {
            key: Key::here(),
            data,
            sort_key,
            sort_direction,
            selected_id: None,
            pressed: None,
            on_sort: Callback::new(|_| {}),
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

    pub fn on_sort(mut self, on_sort: impl Fn(SortKey) + 'static) -> Self {
        self.on_sort = Callback::new(on_sort);
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&'static str) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for CampaignTable {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            data,
            sort_key,
            sort_direction,
            selected_id,
            pressed,
            on_sort,
            on_select,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let slide = use_layout_slide(window, cx);
        let sentence = sort_sentence_of(sort_key, sort_direction);
        let heads = sort_heads_of(sort_key, sort_direction, pressed);
        let groups = channel_groups_of(data, sort_key, sort_direction, selected_id);
        let layout = layout_of(&groups);
        slide.follow(&layout, &LAYOUT_TRANSITION, should_reduce_motion());
        ChartCard::new()
            .title("Campaigns")
            .section("campaigns")
            .description(
                Swap::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .swap_key(sentence.clone())
                    .content(move || sentence.clone())
                    .into_any_element(),
            )
            .child(
                div().look(Look::new().mx_neg_3()).child(
                    Table::new()
                        .look(Look::new().min_w(rems(34.0)))
                        .child(
                            TableHeader::new().child(
                                TableRow::new()
                                    .look(Look::new().hover(|look| look.bg(transparent_black())))
                                    .children(heads.into_iter().map(|head| {
                                        TableHead::new()
                                            .key(head.label)
                                            .look(Look::new().p_0())
                                            .child(
                                                html::button()
                                                    .look(head.look.clone())
                                                    .aria_label(head.spoken.clone())
                                                    .on_click({
                                                        let head = head.clone();
                                                        let on_sort = on_sort.clone();
                                                        move |_| on_sort.call(head.key)
                                                    })
                                                    .child(head.label)
                                                    .child(
                                                        ArrowUpIcon::new()
                                                            .look(head.arrow_look.clone()),
                                                    ),
                                            )
                                    })),
                            ),
                        )
                        .child(
                            TableBody::new().children(groups.into_iter().flat_map(|group| {
                                Roots::new()
                                    .child(
                                        TableRow::new()
                                            .key(group.name)
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.03))
                                                    .hover(|look| {
                                                        look.bg(theme().foreground.opacity(0.03))
                                                    }),
                                            )
                                            .child(
                                                TableCell::new().look(Look::new().py_2()).child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_center()
                                                                .gap_2()
                                                                .text_xs()
                                                                .line_height(rems(1.0))
                                                                .font_weight(FontWeight::MEDIUM),
                                                        )
                                                        .child(
                                                            div()
                                                                .look(cn([
                                                                    Look::new()
                                                                        .size_2()
                                                                        .flex_shrink_0()
                                                                        .rounded_full(),
                                                                    group.dot_style.clone(),
                                                                ]))
                                                                .data("aria-hidden", true),
                                                        )
                                                        .child(group.name)
                                                        .child(
                                                            div()
                                                                .look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .muted_foreground,
                                                                        )
                                                                        .font_weight(
                                                                            FontWeight::NORMAL,
                                                                        ),
                                                                )
                                                                .child(group.count.clone()),
                                                        ),
                                                ),
                                            )
                                            .children(group.subtotals.into_iter().enumerate().map(
                                                |(index, subtotal)| {
                                                    TableCell::new()
                                                        .key(index)
                                                        .look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .py_2()
                                                                .text_right()
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .children(
                                                            Figure::new()
                                                                .text(subtotal)
                                                                .roots(window, cx),
                                                        )
                                                },
                                            )),
                                    )
                                    .children(group.rows.into_iter().map(|row| {
                                        TableRow::new()
                                            .key(row.id)
                                            .look(Look::new().cursor_pointer())
                                            .on_click({
                                                let on_select = on_select.clone();
                                                let id = row.id;
                                                move |_, _, _| on_select.call(id)
                                            })
                                            .child(
                                                TableCell::new()
                                                    .look(Look::new().min_w(rems(11.0)))
                                                    .child(
                                                        html::button()
                                                            .look(campaign_button_look())
                                                            .aria_pressed(row.is_selected)
                                                            .child(
                                                                div()
                                                                    .look(row.dot_look.clone())
                                                                    .data("aria-hidden", true),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().truncate())
                                                                    .child(row.name),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().sr_only())
                                                                    .child(row.status_word),
                                                            ),
                                                    ),
                                            )
                                            .children(row.figures.into_iter().enumerate().map(
                                                |(index, figure)| {
                                                    TableCell::new()
                                                        .key(index)
                                                        .look(Look::new().text_right())
                                                        .children(
                                                            Figure::new()
                                                                .text(figure)
                                                                .roots(window, cx),
                                                        )
                                                },
                                            ))
                                    }))
                            })),
                        ),
                ),
            )
    }
}
