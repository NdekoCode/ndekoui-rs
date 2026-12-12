use std::cmp::Ordering;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ExternalLinkIcon, SearchIcon};
use ndekoui_leptos::number_format::{
    Currency, Notation, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_leptos::use_id;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::table::{
    Table, TableBody, TableCaption, TableCell, TableHead, TableHeader, TableRow,
};

use super::parts::sort_glyph::{SortDirection, SortGlyph, aria_sort_of, next_sort_of};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Intent {
    Informational,
    Navigational,
    Commercial,
    Transactional,
}

struct Keyword {
    id: &'static str,
    keyword: &'static str,
    intents: &'static [Intent],
    volume: f64,
    cpc: f64,
    traffic: f64,
    link: &'static str,
}

const INTENTS: [Intent; 4] = [
    Intent::Informational,
    Intent::Navigational,
    Intent::Commercial,
    Intent::Transactional,
];

const ALL_INTENTS: &str = "all";

const KEYWORDS: &[Keyword] = &[
    Keyword {
        id: "1",
        keyword: "react table component",
        intents: &[Intent::Informational, Intent::Navigational],
        volume: 2507.0,
        cpc: 2.5,
        traffic: 88.0,
        link: "example.com/table",
    },
    Keyword {
        id: "2",
        keyword: "buy react templates",
        intents: &[Intent::Commercial, Intent::Transactional],
        volume: 1850.0,
        cpc: 4.75,
        traffic: 65.0,
        link: "example.com/templates",
    },
    Keyword {
        id: "3",
        keyword: "react ui library",
        intents: &[Intent::Informational, Intent::Commercial],
        volume: 3200.0,
        cpc: 3.25,
        traffic: 112.0,
        link: "example.com/library",
    },
    Keyword {
        id: "4",
        keyword: "tailwind components download",
        intents: &[Intent::Transactional],
        volume: 890.0,
        cpc: 1.95,
        traffic: 45.0,
        link: "example.com/download",
    },
    Keyword {
        id: "5",
        keyword: "react dashboard template free",
        intents: &[Intent::Commercial, Intent::Transactional],
        volume: 4100.0,
        cpc: 5.5,
        traffic: 156.0,
        link: "example.com/dashboard",
    },
    Keyword {
        id: "6",
        keyword: "how to sort a table in react",
        intents: &[Intent::Informational],
        volume: 1200.0,
        cpc: 1.25,
        traffic: 42.0,
        link: "example.com/guides/sorting",
    },
    Keyword {
        id: "7",
        keyword: "react ui kit premium",
        intents: &[Intent::Commercial, Intent::Transactional],
        volume: 760.0,
        cpc: 6.8,
        traffic: 28.0,
        link: "example.com/pricing",
    },
    Keyword {
        id: "8",
        keyword: "react component documentation",
        intents: &[Intent::Informational, Intent::Navigational],
        volume: 950.0,
        cpc: 1.8,
        traffic: 35.0,
        link: "example.com/docs",
    },
];

const COLUMN_COUNT: usize = 7;

const FIGURE_CLASS: &str = "text-right tabular-nums";

const SORT_BUTTON: &str = "text-muted-foreground hover:text-foreground -mx-2.5 gap-1.5";

const NUMBER_INPUT: &str = "flex-1 [-moz-appearance:textfield] focus-visible:z-10 [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none";

/// A column the table sorts by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SortColumn {
    Keyword,
    Volume,
    Cpc,
    Traffic,
}

/// The sorted column and its direction. This table always sorts by one.
type Sorting = (SortColumn, SortDirection);

/// The lowest and highest figure a range filter lets through.
type Range = (Option<f64>, Option<f64>);

const INITIAL_SORTING: Sorting = (SortColumn::Traffic, SortDirection::Ascending);

fn intent_text(intent: Intent) -> &'static str {
    match intent {
        Intent::Informational => "Informational",
        Intent::Navigational => "Navigational",
        Intent::Commercial => "Commercial",
        Intent::Transactional => "Transactional",
    }
}

fn intent_color(intent: Intent) -> &'static str {
    match intent {
        Intent::Informational => "var(--info)",
        Intent::Navigational => "var(--primary)",
        Intent::Commercial => "var(--warning)",
        Intent::Transactional => "var(--success)",
    }
}

fn intent_initial(intent: Intent) -> &'static str {
    let text = intent_text(intent);
    &text[..1]
}

fn intent_of(value: &str) -> Option<Intent> {
    INTENTS
        .into_iter()
        .find(|intent| intent_text(*intent) == value)
}

fn intent_item_labels() -> Vec<ItemLabel> {
    let mut labels = vec![ItemLabel::new(ALL_INTENTS.to_string(), "All intents")];
    for intent in INTENTS {
        let text = intent_text(intent);
        labels.push(ItemLabel::new(text.to_string(), text));
    }
    labels
}

fn intent_value_of(intent: Option<Intent>) -> String {
    let Some(intent) = intent else {
        return ALL_INTENTS.to_string();
    };
    intent_text(intent).to_string()
}

fn compact(value: f64) -> String {
    let options = NumberFormatOptions {
        notation: Notation::Compact,
        maximum_fraction_digits: Some(1),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn row_state_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("selected");
    }
    None
}

/// The direction a first click gives: figures start with the largest.
fn first_sort_of(column: SortColumn) -> SortDirection {
    if column == SortColumn::Keyword {
        return SortDirection::Ascending;
    }
    SortDirection::Descending
}

fn direction_in(sorting: Sorting, column: SortColumn) -> Option<SortDirection> {
    let (sorted_column, direction) = sorting;
    if sorted_column == column {
        return Some(direction);
    }
    None
}

fn compare_by(column: SortColumn, first: &Keyword, second: &Keyword) -> Ordering {
    let order = match column {
        SortColumn::Keyword => Some(first.keyword.cmp(second.keyword)),
        SortColumn::Volume => first.volume.partial_cmp(&second.volume),
        SortColumn::Cpc => first.cpc.partial_cmp(&second.cpc),
        SortColumn::Traffic => first.traffic.partial_cmp(&second.traffic),
    };
    order.unwrap_or(Ordering::Equal)
}

fn ordered_by(order: Ordering, direction: SortDirection) -> Ordering {
    if direction == SortDirection::Descending {
        return order.reverse();
    }
    order
}

/// A bound typed in a range filter; an empty field sets none.
fn bound_of(text: &str) -> Option<f64> {
    if text.is_empty() {
        return None;
    }
    text.parse::<f64>().ok()
}

fn bound_text(bound: Option<f64>) -> String {
    let Some(bound) = bound else {
        return String::new();
    };
    bound.to_string()
}

/// Whether `value` sits in `range`, read as TanStack Table's
/// `inNumberRange`: a missing bound is open and swapped bounds still work.
fn is_in_range(value: f64, range: Range) -> bool {
    let (min, max) = range;
    let low = min.unwrap_or(f64::NEG_INFINITY);
    let high = max.unwrap_or(f64::INFINITY);
    let lowest = low.min(high);
    let highest = low.max(high);
    let is_above_lowest = value >= lowest;
    let is_below_highest = value <= highest;
    is_above_lowest && is_below_highest
}

fn matches_search(keyword: &Keyword, search: &str) -> bool {
    let lowered = search.to_lowercase();
    keyword.keyword.to_lowercase().contains(&lowered)
}

fn matches_intent(keyword: &Keyword, intent: Option<Intent>) -> bool {
    let Some(intent) = intent else {
        return true;
    };
    keyword.intents.contains(&intent)
}

/// The filters above the table.
#[derive(Clone, Copy)]
struct Filters {
    search: RwSignal<String>,
    intent: RwSignal<Option<Intent>>,
    volume: RwSignal<Range>,
    cpc: RwSignal<Range>,
    traffic: RwSignal<Range>,
}

impl Filters {
    fn new() -> Self {
        Self {
            search: RwSignal::new(String::new()),
            intent: RwSignal::new(None),
            volume: RwSignal::new((None, None)),
            cpc: RwSignal::new((None, None)),
            traffic: RwSignal::new((None, None)),
        }
    }

    fn keeps(&self, keyword: &Keyword) -> bool {
        let fits_search = self.search.with(|search| matches_search(keyword, search));
        let fits_intent = matches_intent(keyword, self.intent.get());
        let fits_volume = is_in_range(keyword.volume, self.volume.get());
        let fits_cpc = is_in_range(keyword.cpc, self.cpc.get());
        let fits_traffic = is_in_range(keyword.traffic, self.traffic.get());
        let fits_text = fits_search && fits_intent;
        let fits_figures = fits_volume && fits_cpc && fits_traffic;
        fits_text && fits_figures
    }

    fn clear(&self) {
        self.search.set(String::new());
        self.intent.set(None);
        self.volume.set((None, None));
        self.cpc.set((None, None));
        self.traffic.set((None, None));
    }
}

/// The keywords the filters keep, in the order of `sorting`.
fn visible_keywords(filters: Filters, sorting: Sorting) -> Vec<&'static Keyword> {
    let (column, direction) = sorting;
    let mut rows = KEYWORDS
        .iter()
        .filter(|keyword| filters.keeps(keyword))
        .collect::<Vec<&'static Keyword>>();
    rows.sort_by(|first, second| {
        let order = compare_by(column, first, second);
        ordered_by(order, direction)
    });
    rows
}

#[component]
fn TextFilter(search: RwSignal<String>, label: &'static str) -> impl IntoView {
    let id = use_id();
    let lowered_label = label.to_lowercase();
    let placeholder = format!("Search {lowered_label}");
    view! {
        <div class="flex w-44 flex-col gap-2">
            <Label attr:r#for=id.clone()>{label}</Label>
            <div class="relative">
                <Input
                    id=id.clone()
                    attr:r#type="search"
                    class="peer ps-8"
                    value=Signal::derive(move || search.get())
                    on_value_change=Callback::new(move |text: String| search.set(text))
                    attr:placeholder=placeholder
                />
                <span class="text-muted-foreground pointer-events-none absolute inset-y-0 start-0 flex items-center ps-2.5 peer-disabled:opacity-50">
                    <SearchIcon class="size-4" />
                </span>
            </div>
        </div>
    }
}

#[component]
fn IntentFilter(intent: RwSignal<Option<Intent>>) -> impl IntoView {
    let id = use_id();
    let value = Signal::derive(move || Some(intent_value_of(intent.get())));
    let change_intent = move |value: Option<String>| {
        let Some(value) = value else {
            intent.set(None);
            return;
        };
        intent.set(intent_of(&value));
    };
    let options = move || {
        INTENTS
            .into_iter()
            .map(|intent| view! { <SelectItem value=intent_text(intent)>{intent_text(intent)}</SelectItem> })
            .collect_view()
    };
    view! {
        <div class="flex w-40 flex-col gap-2">
            <Label attr:r#for=id.clone()>"Intents"</Label>
            <Select items=intent_item_labels() value=value on_value_change=change_intent>
                <SelectTrigger id=id.clone()>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectItem value=ALL_INTENTS>"All intents"</SelectItem>
                    {options}
                </SelectContent>
            </Select>
        </div>
    }
}

#[component]
fn RangeFilter(range: RwSignal<Range>, label: &'static str) -> impl IntoView {
    let label_id = use_id();
    let change_min = move |text: String| range.update(|current| current.0 = bound_of(&text));
    let change_max = move |text: String| range.update(|current| current.1 = bound_of(&text));
    let min_class = cn(&[NUMBER_INPUT, "rounded-e-none"]);
    let max_class = cn(&[NUMBER_INPUT, "-ms-px rounded-s-none"]);
    view! {
        <div class="flex w-36 flex-col gap-2">
            <span id=label_id.clone() class="text-[13px] leading-none font-medium">{label}</span>
            <div role="group" aria-labelledby=label_id.clone() class="flex">
                <Input
                    attr:r#type="number"
                    attr:inputmode="decimal"
                    class=min_class
                    value=Signal::derive(move || bound_text(range.get().0))
                    on_value_change=Callback::new(change_min)
                    attr:placeholder="Min"
                    attr:aria-label=format!("{label} minimum")
                />
                <Input
                    attr:r#type="number"
                    attr:inputmode="decimal"
                    class=max_class
                    value=Signal::derive(move || bound_text(range.get().1))
                    on_value_change=Callback::new(change_max)
                    attr:placeholder="Max"
                    attr:aria-label=format!("{label} maximum")
                />
            </div>
        </div>
    }
}

/// A head that sorts its column when clicked.
fn sort_head(label: &'static str, column: SortColumn, sorting: RwSignal<Sorting>) -> impl IntoView {
    let is_figure = column != SortColumn::Keyword;
    let direction = move || direction_in(sorting.get(), column);
    let toggle_sorting = move |_| {
        let first = first_sort_of(column);
        let next = next_sort_of(direction(), first, false);
        let Some(next) = next else {
            return;
        };
        sorting.set((column, next));
    };
    let head_class = figure_class_of(is_figure);
    let order_class = order_class_of(is_figure);
    let button_class = cn(&[SORT_BUTTON, order_class]);
    view! {
        <TableHead attr:aria-sort=move || aria_sort_of(direction()) class=head_class>
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=toggle_sorting class=button_class>
                {label}
                <SortGlyph direction=Signal::derive(direction) />
            </Button>
        </TableHead>
    }
}

fn figure_class_of(is_figure: bool) -> &'static str {
    if is_figure {
        return FIGURE_CLASS;
    }
    ""
}

fn order_class_of(is_figure: bool) -> &'static str {
    if is_figure {
        return "flex-row-reverse";
    }
    ""
}

fn intent_chips(intents: &'static [Intent]) -> impl IntoView {
    let chips = intents
        .iter()
        .map(|intent| {
            view! {
                <Chip color=intent_color(*intent) attr:title=intent_text(*intent) class="w-5 justify-center px-0">
                    <span aria-hidden="true">{intent_initial(*intent)}</span>
                    <span class="sr-only">{intent_text(*intent)}</span>
                </Chip>
            }
        })
        .collect_view();
    view! { <div class="flex gap-1">{chips}</div> }
}

fn keyword_row<Toggle: Fn(&'static str, bool) + Copy + Send + Sync + 'static>(
    keyword: &'static Keyword,
    selected_ids: RwSignal<Vec<&'static str>>,
    toggle_one: Toggle,
) -> impl IntoView + use<Toggle> {
    let is_selected = move || selected_ids.get().contains(&keyword.id);
    let href = format!("https://{}", keyword.link);
    view! {
        <TableRow attr:data-state=move || row_state_of(is_selected())>
            <TableCell>
                <Checkbox
                    checked=Signal::derive(is_selected)
                    on_checked_change=move |checked: bool| toggle_one(keyword.id, checked)
                    attr:aria-label=format!("Select {}", keyword.keyword)
                />
            </TableCell>
            <TableCell>
                <span class="font-medium">{keyword.keyword}</span>
            </TableCell>
            <TableCell>{intent_chips(keyword.intents)}</TableCell>
            <TableCell class=FIGURE_CLASS>{compact(keyword.volume)}</TableCell>
            <TableCell class=FIGURE_CLASS>{currency(keyword.cpc)}</TableCell>
            <TableCell class=FIGURE_CLASS>{compact(keyword.traffic)}</TableCell>
            <TableCell>
                <a
                    href=href
                    target="_blank"
                    rel="noreferrer"
                    class="text-primary-ink inline-flex items-center gap-1 underline-offset-4 hover:underline"
                >
                    {keyword.link}
                    <ExternalLinkIcon class="size-3" />
                </a>
            </TableCell>
        </TableRow>
    }
}

/// Search, select and range filters above a sortable table.
#[component]
pub fn Table13() -> impl IntoView {
    let filters = Filters::new();
    let sorting = RwSignal::new(INITIAL_SORTING);
    let selected_ids: RwSignal<Vec<&'static str>> = RwSignal::new(Vec::new());
    let visible = Signal::derive(move || visible_keywords(filters, sorting.get()));
    let visible_ids =
        move || visible.with(|rows| rows.iter().map(|row| row.id).collect::<Vec<&'static str>>());
    let selected_visible_count = move || {
        let selected = selected_ids.get();
        visible_ids()
            .iter()
            .filter(|id| selected.contains(id))
            .count()
    };
    let has_rows = move || visible.with(|rows| !rows.is_empty());
    let is_all_selected = move || {
        let row_count = visible.with(Vec::len);
        let is_every_row = selected_visible_count() == row_count;
        has_rows() && is_every_row
    };
    let is_partly_selected = move || {
        let has_selection = selected_visible_count() > 0;
        has_selection && !is_all_selected()
    };
    let toggle_one = move |id: &'static str, checked: bool| {
        selected_ids.update(|current| {
            current.retain(|entry| *entry != id);
            if checked {
                current.push(id);
            }
        });
    };
    let toggle_all = move |checked: bool| {
        for id in visible_ids() {
            toggle_one(id, checked);
        }
    };
    let rows = move || {
        visible
            .get()
            .into_iter()
            .map(|keyword| keyword_row(keyword, selected_ids, toggle_one))
            .collect_view()
    };
    let clear_filters = move |_| filters.clear();
    view! {
        <div class="flex w-full flex-col gap-6">
            <div class="flex flex-wrap gap-3">
                <TextFilter search=filters.search label="Keyword" />
                <IntentFilter intent=filters.intent />
                <RangeFilter range=filters.volume label="Volume" />
                <RangeFilter range=filters.cpc label="CPC" />
                <RangeFilter range=filters.traffic label="Traffic" />
            </div>
            <Table>
                <TableHeader>
                    <TableRow class="hover:bg-transparent">
                        <TableHead>
                            <Checkbox
                                checked=Signal::derive(is_all_selected)
                                indeterminate=Signal::derive(is_partly_selected)
                                on_checked_change=toggle_all
                                attr:aria-label="Select all rows"
                            />
                        </TableHead>
                        {sort_head("Keyword", SortColumn::Keyword, sorting)}
                        <TableHead>"Intents"</TableHead>
                        {sort_head("Volume", SortColumn::Volume, sorting)}
                        {sort_head("CPC", SortColumn::Cpc, sorting)}
                        {sort_head("Traffic", SortColumn::Traffic, sorting)}
                        <TableHead>"Link"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows}
                    <Show when=move || !has_rows()>
                        <TableRow class="hover:bg-transparent">
                            <TableCell attr:colspan=COLUMN_COUNT class="h-24 text-center">
                                <div class="flex flex-col items-center gap-1">
                                    <span class="text-muted-foreground">"No keywords match these filters."</span>
                                    <Button variant=ButtonVariant::Link size=ButtonSize::Sm on_click=clear_filters>
                                        "Clear filters"
                                    </Button>
                                </div>
                            </TableCell>
                        </TableRow>
                    </Show>
                </TableBody>
                <TableCaption>"Illustrative search figures."</TableCaption>
            </Table>
        </div>
    }
}
