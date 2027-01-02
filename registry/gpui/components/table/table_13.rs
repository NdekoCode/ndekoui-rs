use std::cmp::Ordering;

use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ExternalLinkIcon, SearchIcon};
use ndekoui_gpui::number_format::{
    Currency, Notation, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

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

use super::parts::sort_glyph::{SortDirection, SortGlyph, next_sort_of};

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

fn figure_look() -> Look {
    Look::new().text_right().tabular()
}

fn sort_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mx_neg_2p5()
        .gap_1p5()
        .hover(|look| look.text_color(theme().foreground))
}

fn number_input_look() -> Look {
    Look::new().flex_1().focus_visible(|look| look.z(10))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortColumn {
    Keyword,
    Volume,
    Cpc,
    Traffic,
}

type Sorting = (SortColumn, SortDirection);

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

#[derive(Clone, Copy)]
struct Filters {
    search: Signal<String>,
    intent: Signal<Option<Intent>>,
    volume: Signal<Range>,
    cpc: Signal<Range>,
    traffic: Signal<Range>,
}

impl Filters {
    fn keeps(&self, keyword: &Keyword) -> bool {
        let fits_search = matches_search(keyword, &self.search.read());
        let fits_intent = matches_intent(keyword, (self.intent)());
        let fits_volume = is_in_range(keyword.volume, (self.volume)());
        let fits_cpc = is_in_range(keyword.cpc, (self.cpc)());
        let fits_traffic = is_in_range(keyword.traffic, (self.traffic)());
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

struct TextFilter {
    key: Key,
    search: Signal<String>,
    label: &'static str,
}

component!(TextFilter);

impl TextFilter {
    #[track_caller]
    pub fn new(search: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            search,
            label: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for TextFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { search, label, .. } = self;

        let search = search;
        let id = use_id(window, cx);
        let lowered_label = label.to_lowercase();
        let placeholder = format!("Search {lowered_label}");
        div()
            .look(Look::new().flex().w(rems(11.0)).flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child(label))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().peer("peer").pl_8())
                            .id(id)
                            .r#type("search")
                            .value(search())
                            .on_value_change(move |text: String| search.set(text))
                            .placeholder(placeholder),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .pointer_events_none()
                                    .absolute()
                                    .top_0()
                                    .bottom_0()
                                    .left_0()
                                    .flex()
                                    .items_center()
                                    .pl_2p5()
                                    .peer_data("peer", "disabled", |look| look.opacity(0.5)),
                            )
                            .child(SearchIcon::new().look(Look::new().size_4())),
                    ),
            )
    }
}

struct IntentFilter {
    key: Key,
    intent: Signal<Option<Intent>>,
}

component!(IntentFilter);

impl IntentFilter {
    #[track_caller]
    pub fn new(intent: Signal<Option<Intent>>) -> Self {
        Self {
            key: Key::here(),
            intent,
        }
    }
}

impl RenderOnce for IntentFilter {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { intent, .. } = self;

        let intent = intent;
        let id = use_id(window, cx);
        let value = Some(intent_value_of(intent()));
        let change_intent = move |value: Option<String>| {
            let Some(value) = value else {
                intent.set(None);
                return;
            };
            intent.set(intent_of(&value));
        };
        div()
            .look(Look::new().flex().w_40().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child("Intents"))
            .child(
                Select::new()
                    .items(intent_item_labels())
                    .value(value)
                    .on_value_change(change_intent)
                    .child(SelectTrigger::new().id(id).child(SelectValue::new()))
                    .child(
                        SelectContent::new()
                            .child(SelectItem::new().value(ALL_INTENTS).child("All intents"))
                            .children(INTENTS.into_iter().map(|option| {
                                SelectItem::new()
                                    .value(intent_text(option))
                                    .child(intent_text(option))
                            })),
                    ),
            )
    }
}

struct RangeFilter {
    key: Key,
    range: Signal<Range>,
    label: &'static str,
}

component!(RangeFilter);

impl RangeFilter {
    #[track_caller]
    pub fn new(range: Signal<Range>) -> Self {
        Self {
            key: Key::here(),
            range,
            label: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for RangeFilter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { range, label, .. } = self;

        let range = range;
        let (min, max) = range();
        let min_look = cn([number_input_look(), Look::new().rounded_r_none()]);
        let max_look = cn([
            number_input_look(),
            Look::new().ml_neg_px().rounded_l_none(),
        ]);
        div()
            .look(Look::new().flex().w(rems(9.0)).flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex())
                    .role(Role::Group)
                    .child(
                        Input::new()
                            .look(min_look)
                            .r#type("number")
                            .value(bound_text(min))
                            .on_value_change({
                                let range = range.clone();
                                move |text: String| {
                                    range.with_mut(|current| current.0 = bound_of(&text))
                                }
                            })
                            .placeholder("Min")
                            .aria_label(format!("{label} minimum")),
                    )
                    .child(
                        Input::new()
                            .look(max_look)
                            .r#type("number")
                            .value(bound_text(max))
                            .on_value_change(move |text: String| {
                                range.with_mut(|current| current.1 = bound_of(&text))
                            })
                            .placeholder("Max")
                            .aria_label(format!("{label} maximum")),
                    ),
            )
    }
}

fn sort_head(label: &'static str, column: SortColumn, sorting: Signal<Sorting>) -> AnyElement {
    let sorting = sorting;
    let is_figure = column != SortColumn::Keyword;
    let direction = direction_in(sorting(), column);
    let toggle_sorting = {
        let direction = direction.clone();
        move |_| {
            let first = first_sort_of(column);
            let next = next_sort_of(direction, first, false);
            let Some(next) = next else {
                return;
            };
            sorting.set((column, next));
        }
    };
    let order_look = order_look_of(is_figure);
    let button_look = cn([sort_button_look(), order_look]);
    TableHead::new()
        .look(figure_look_of(is_figure))
        .child(
            Button::new()
                .look(button_look)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_click(toggle_sorting)
                .child(label)
                .child(
                    SortGlyph::new()
                        .when_some(direction, |parent, direction| parent.direction(direction)),
                ),
        )
        .into_any_element()
}

fn figure_look_of(is_figure: bool) -> Look {
    if is_figure {
        return figure_look();
    }
    Look::new()
}

fn order_look_of(is_figure: bool) -> Look {
    if is_figure {
        return Look::new().flex_row_reverse();
    }
    Look::new()
}

fn intent_chips(intents: &'static [Intent]) -> AnyElement {
    div()
        .look(Look::new().flex().gap_1())
        .children(intents.iter().map(|intent| {
            Chip::new()
                .look(Look::new().w_5().justify_center().px_0())
                .color(css_color(intent_color(*intent)))
                .title(intent_text(*intent))
                .child(
                    div()
                        .look(Look::new())
                        .data("aria-hidden", true)
                        .child(intent_initial(*intent)),
                )
                .child(
                    div()
                        .look(Look::new().sr_only())
                        .child(intent_text(*intent)),
                )
        }))
        .into_any_element()
}

pub struct Table13 {
    key: Key,
}

component!(Table13);
ndekoui_gpui::default_new!(Table13);

#[allow(dead_code)]
impl Table13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let filters = Filters {
            search: use_signal(window, cx, String::new),
            intent: use_signal(window, cx, || None),
            volume: use_signal(window, cx, || (None, None)),
            cpc: use_signal(window, cx, || (None, None)),
            traffic: use_signal(window, cx, || (None, None)),
        };
        let sorting = use_signal(window, cx, || INITIAL_SORTING);
        let selected_ids: Signal<Vec<&'static str>> = use_signal(window, cx, Vec::new);
        let visible = visible_keywords(filters, sorting());
        let selected = selected_ids();
        let selected_visible_count = visible
            .iter()
            .filter(|row| selected.contains(&row.id))
            .count();
        let has_rows = !visible.is_empty();
        let is_every_row = selected_visible_count == visible.len();
        let is_all_selected = has_rows && is_every_row;
        let has_selection = selected_visible_count > 0;
        let is_partly_selected = has_selection && !is_all_selected;
        let visible_ids = visible
            .iter()
            .map(|row| row.id)
            .collect::<Vec<&'static str>>();
        let toggle_one = move |id: &'static str, checked: bool| {
            selected_ids.with_mut(|current| {
                current.retain(|entry| *entry != id);
                if checked {
                    current.push(id);
                }
            });
        };
        let toggle_all = {
            let toggle_one = toggle_one.clone();
            move |checked: bool| {
                for id in visible_ids.iter() {
                    toggle_one(id, checked);
                }
            }
        };
        div()
            .look(Look::new().flex().w_full().flex_col().gap_6())
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_3())
                    .child(TextFilter::new(filters.search).label("Keyword"))
                    .child(IntentFilter::new(filters.intent))
                    .child(RangeFilter::new(filters.volume).label("Volume"))
                    .child(RangeFilter::new(filters.cpc).label("CPC"))
                    .child(RangeFilter::new(filters.traffic).label("Traffic")),
            )
            .child(
                Table::new()
                    .child(
                        TableHeader::new()
                            .child(
                                TableRow::new()
                                    .look(
                                        Look::new().hover(|look| look.bg(transparent_black())),
                                    )
                                    .child(
                                        TableHead::new()
                                            .child(
                                                Checkbox::new()
                                                    .checked(is_all_selected)
                                                    .indeterminate(is_partly_selected)
                                                    .on_checked_change(toggle_all)
                                                    .aria_label("Select all rows"),
                                            ),
                                    )
                                    .child(sort_head("Keyword", SortColumn::Keyword, sorting))
                                    .child(TableHead::new().child("Intents"))
                                    .child(sort_head("Volume", SortColumn::Volume, sorting))
                                    .child(sort_head("CPC", SortColumn::Cpc, sorting))
                                    .child(sort_head("Traffic", SortColumn::Traffic, sorting))
                                    .child(TableHead::new().child("Link")),
                            ),
                    )
                    .child(
                        TableBody::new()
                            .children(
                                visible
                                    .into_iter()
                                    .map(|keyword| {
                                        TableRow::new()
                                            .key(keyword.id)
                                            .child(
                                                TableCell::new()
                                                    .child(
                                                        Checkbox::new()
                                                            .checked(selected.contains(&keyword.id))
                                                            .on_checked_change({
                                                                let keyword = keyword;
                                                                let toggle_one = toggle_one.clone();
                                                                move |checked: bool| toggle_one(keyword.id, checked)
                                                            })
                                                            .aria_label(format!("Select {}", keyword.keyword)),
                                                    ),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .child(
                                                        div()
                                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                            .child(keyword.keyword),
                                                    ),
                                            )
                                            .child(
                                                TableCell::new().child(intent_chips(keyword.intents)),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .look(figure_look())
                                                    .child(compact(keyword.volume)),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .look(figure_look())
                                                    .child(currency(keyword.cpc)),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .look(figure_look())
                                                    .child(compact(keyword.traffic)),
                                            )
                                            .child(
                                                TableCell::new()
                                                    .child(
                                                        html::anchor()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().primary_ink)
                                                                    .flex()
                                                                    .items_center()
                                                                    .gap_1()
                                                                    .hover(|look| look.underline()),
                                                            )
                                                            .href(format!("https://{}", keyword.link))
                                                            .data("target", true)
                                                            .child(keyword.link)
                                                            .child(ExternalLinkIcon::new().look(Look::new().size_3())),
                                                    ),
                                            )
                                    }),
                            )
                            .when(
                                !has_rows,
                                |parent| {
                                    parent
                                        .child(
                                            TableRow::new()
                                                .look(
                                                    Look::new().hover(|look| look.bg(transparent_black())),
                                                )
                                                .child(
                                                    TableCell::new()
                                                        .look(Look::new().h_24().text_center())
                                                        .colspan(COLUMN_COUNT)
                                                        .child(
                                                            div()
                                                                .look(Look::new().flex().flex_col().items_center().gap_1())
                                                                .child(
                                                                    div()
                                                                        .look(Look::new().text_color(theme().muted_foreground))
                                                                        .child("No keywords match these filters."),
                                                                )
                                                                .child(
                                                                    Button::new()
                                                                        .variant(ButtonVariant::Link)
                                                                        .size(ButtonSize::Sm)
                                                                        .on_click(move |_| filters.clear())
                                                                        .child("Clear filters"),
                                                                ),
                                                        ),
                                                ),
                                        )
                                },
                            ),
                    )
                    .child(TableCaption::new().child("Illustrative search figures.")),
            )
    }
}
