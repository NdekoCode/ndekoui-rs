use leptos::prelude::*;
use ndekoui_leptos::icons::ArrowUpIcon;
use ndekoui_leptos::motion::{CubicBezier, LayoutSlide, Transition, use_layout_slide};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::campaign_sort::{
    SORT_COLUMNS, SortColumn, SortDirection, SortKey, sort_sentence_of, sorted_campaigns,
};
use super::chart_card::ChartCard;
use super::data::{CAMPAIGNS, CHANNELS, Campaign, CampaignStatus, Channel, SectionId, campaign_of};
use super::format::{COUNT_FORMAT, MONEY_FORMAT, PRECISE_MONEY_FORMAT, format_with};
use super::period_data::{CampaignTotals, PeriodData};

/// The rows are TableRow's own `<tr>`, so they can slide to their new places as motion's
/// `layout='position'` rows do.
const ROW: &str = "hairline-b border-border hover:bg-foreground/[0.025] data-[state=selected]:bg-primary/[0.06] transition-colors cursor-pointer";

/// Motion's default layout transition.
const ROW_SLIDE: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

const FIGURE: &str = "inline-block tabular-nums transition-opacity duration-300 starting:opacity-0";

const SORT_BUTTON: &str = "group/sort focus-visible:ring-ring/25 hover:text-foreground flex h-10 w-full cursor-pointer items-center gap-1 px-3 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const ARROW: &str = "size-3 transition-[opacity,rotate] duration-150 ease-(--ease-out-strong)";

const NAME_BUTTON: &str = "focus-visible:ring-ring/25 flex max-w-full cursor-pointer items-center gap-2 rounded-md text-start text-[13px] font-medium outline-none focus-visible:ring-[3px]";

/// The sort a table shows: its column and its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub key: SortKey,
    pub direction: SortDirection,
}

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

fn figures_of(totals: CampaignTotals) -> [String; 4] {
    let spend = format_with(&MONEY_FORMAT, totals.spend);
    let clicks = format_with(&COUNT_FORMAT, totals.clicks);
    let leads = format_with(&COUNT_FORMAT, totals.leads);
    let cost = format_with(&PRECISE_MONEY_FORMAT, totals.cost_per_lead);
    [spend, clicks, leads, cost]
}

fn aria_sort_of(column: &SortColumn, sort: TableSort) -> &'static str {
    if column.key != sort.key {
        return "none";
    }
    if sort.direction == SortDirection::Asc {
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

fn numeric_class_of(is_numeric: bool) -> &'static str {
    if is_numeric {
        return "justify-end";
    }
    ""
}

fn active_class_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    ""
}

fn members_of(channel: &Channel) -> Vec<&'static Campaign> {
    let members = CAMPAIGNS
        .iter()
        .filter(|campaign| campaign.channel == channel.id);
    members.collect()
}

fn ids_of(rows: &[&'static Campaign]) -> Vec<&'static str> {
    let ids = rows.iter().map(|row| row.id);
    ids.collect()
}

/// The ids of each channel's campaigns, in the order the sort asks for.
fn order_of(data: &PeriodData, sort: TableSort) -> Vec<Vec<&'static str>> {
    let mut order = Vec::new();
    for channel in &CHANNELS {
        let members = members_of(channel);
        let rows = sorted_campaigns(&members, data, sort.key, sort.direction);
        order.push(ids_of(&rows));
    }
    order
}

/// A figure that changes is drawn again and fades in: the whole table changes with the
/// period, and a row that travels keeps plain text.
fn figure_view(text: Signal<String>) -> impl IntoView {
    view! {
        <For each=move || [text.get()] key=|shown| shown.clone() let:shown>
            <span class=FIGURE>{shown}</span>
        </For>
    }
}

/// A column head that sorts the table, and turns the sort round when it already does.
#[component]
fn SortHead(
    column: &'static SortColumn,
    sort: Signal<TableSort>,
    pressed: Signal<Option<&'static str>>,
    on_sort: Callback<SortKey>,
) -> impl IntoView {
    let is_active = move || {
        let current = sort.get();
        current.key == column.key
    };
    let aria_sort = move || aria_sort_of(column, sort.get());
    let button_class = move || {
        let is_pressed = pressed.get() == Some(column.key.press());
        let numeric = numeric_class_of(column.is_numeric);
        let active = active_class_of(is_active());
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[SORT_BUTTON, numeric, active, pressed_look])
    };
    let arrow_class = Signal::derive(move || {
        let current = sort.get();
        let arrow = arrow_class_of(is_active(), current.direction);
        cn(&[ARROW, arrow])
    });
    let sort_by = move |_| on_sort.run(column.key);
    view! {
        <TableHead attr:aria-sort=aria_sort class="p-0">
            <button type="button" on:click=sort_by class=button_class>
                {column.label}
                <ArrowUpIcon class=arrow_class />
            </button>
        </TableHead>
    }
}

/// One campaign: its status, its name and its four figures for the period. The row slides to
/// its new place when the sort moves it.
#[component]
fn CampaignRow(
    campaign: &'static Campaign,
    data: Signal<&'static PeriodData>,
    selected_id: Signal<Option<&'static str>>,
    slide: LayoutSlide,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let is_selected = move || selected_id.get() == Some(campaign.id);
    let state = move || state_of(is_selected());
    let aria_pressed = move || is_selected().to_string();
    let status_dot = status_dot_of(campaign.status);
    let dot_class = cn(&["size-1.5 shrink-0 rounded-full", status_dot]);
    let select = move |_| on_select.run(campaign.id);
    let cells = (0..4).map(|index| {
        let text = Signal::derive(move || {
            let current = data.get();
            let totals = current.campaign_totals(campaign.id);
            let figures = figures_of(totals);
            figures[index].clone()
        });
        view! { <TableCell class="text-end">{figure_view(text)}</TableCell> }
    });
    let cells = cells.collect_view();
    view! {
        <tr
            node_ref=slide.item()
            data-slot="table-row"
            data-state=state
            on:click=select
            class=ROW
        >
            <TableCell class="min-w-44">
                <button type="button" aria-pressed=aria_pressed class=NAME_BUTTON>
                    <span aria-hidden="true" class=dot_class></span>
                    <span class="truncate">{campaign.name}</span>
                    <span class="sr-only">{status_word_of(campaign.status)}</span>
                </button>
            </TableCell>
            {cells}
        </tr>
    }
}

fn group_rows(
    channel_index: usize,
    channel: &'static Channel,
    data: Signal<&'static PeriodData>,
    shown_order: RwSignal<Vec<Vec<&'static str>>>,
    selected_id: Signal<Option<&'static str>>,
    slide: LayoutSlide,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let color = series_color_of(channel.series);
    let dot_style = format!("background-color:{color}");
    let members = members_of(channel);
    let member_count = members.len();
    let count = count_of(member_count, "campaign", None);
    let subtotals = (0..4).map(|index| {
        let text = Signal::derive(move || {
            let current = data.get();
            let totals = current.group_totals(channel.id);
            let figures = figures_of(totals);
            figures[index].clone()
        });
        view! {
            <TableCell class="text-muted-foreground py-2 text-end text-xs">
                {figure_view(text)}
            </TableCell>
        }
    });
    let subtotals = subtotals.collect_view();
    let ids = move || shown_order.with(|order| order[channel_index].clone());
    view! {
        <TableRow class="bg-foreground/[0.03] hover:bg-foreground/[0.03]">
            <TableCell class="py-2">
                <span class="flex items-center gap-2 text-xs font-medium">
                    <span
                        aria-hidden="true"
                        class="size-2 shrink-0 rounded-full"
                        style=dot_style
                    ></span>
                    {channel.name}
                    <span class="text-muted-foreground font-normal">{count}</span>
                </span>
            </TableCell>
            {subtotals}
        </TableRow>
        <For each=ids key=|id| *id let:id>
            <CampaignRow
                campaign=campaign_of(id)
                data=data
                selected_id=selected_id
                slide=slide
                on_select=on_select
            />
        </For>
    }
}

/// Every campaign of the period, grouped by channel with the channel's totals, sorted by the
/// column a person picks.
#[component]
pub fn CampaignTable(
    #[prop(into)] data: Signal<&'static PeriodData>,
    #[prop(into)] sort: Signal<TableSort>,
    #[prop(into)] selected_id: Signal<Option<&'static str>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_sort: Callback<SortKey>,
    on_select: Callback<&'static str>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let order = Memo::new(move |_| {
        let current = data.get();
        order_of(current, sort.get())
    });
    let shown_order = RwSignal::new(order.get_untracked());
    // Effects run after mount, and never on the server. The rows are measured before the page
    // shows the new order, then slide there.
    Effect::new(move |_| {
        let next = order.get();
        let is_drawn = shown_order.with_untracked(|shown| *shown == next);
        if is_drawn {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        slide.slide_on_change(ROW_SLIDE, reduce);
        shown_order.set(next);
    });
    let sentence = Signal::derive(move || {
        let current = sort.get();
        sort_sentence_of(current.key, current.direction)
    });
    let heads = move || {
        let columns = SORT_COLUMNS.iter();
        let views = columns.map(|column| {
            view! { <SortHead column=column sort=sort pressed=pressed on_sort=on_sort /> }
        });
        views.collect_view()
    };
    let groups = move || {
        let channels = CHANNELS.iter().enumerate();
        let views = channels.map(|(channel_index, channel)| {
            group_rows(
                channel_index,
                channel,
                data,
                shown_order,
                selected_id,
                slide,
                on_select,
            )
        });
        views.collect_view()
    };
    let description = move || {
        view! {
            <Swap swap_key=sentence class="text-muted-foreground text-xs">
                {sentence.get_untracked()}
            </Swap>
        }
    };
    view! {
        <ChartCard title="Campaigns" section=SectionId::Campaigns description=description>
            <div class="-mx-3">
                <Table class="min-w-[34rem]">
                    <TableHeader>
                        <TableRow class="hover:bg-transparent">{heads}</TableRow>
                    </TableHeader>
                    <TableBody>{groups}</TableBody>
                </Table>
            </div>
        </ChartCard>
    }
}
