use gpui::FocusHandle;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{
    CaptionLabel, CaptionLabelProps, DayPickerMode, DayPickerPart, DaySelection, MonthGrid,
    MonthGridProps,
};
use ndekoui_gpui::effect::start_timeout;
use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, page};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::scroll_area::ScrollArea;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const START_MONTH_DAYS: i64 = 3834;

const END_MONTH_DAYS: i64 = 22096;

const FIRST_YEAR: i32 = 1980;

const LAST_YEAR: i32 = 2030;

const FOCUS_DELAY_MS: u64 = 100;

const MONTHS_PER_YEAR: i32 = 12;

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

fn caption_button_look() -> Look {
    Look::new()
        .ml_neg_2()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn caption_chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::Default)
}

fn open_chevron_look() -> Look {
    Look::new().rotate(180.0)
}

fn year_list_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .inset_0()
        .z(20)
        .mx_neg_2()
        .mb_neg_2()
}

fn year_section_look() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .px_2()
        .py_1p5()
}

fn year_trigger_look() -> Look {
    Look::new()
        .w_full()
        .justify_start()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .when_data("panel-open", |look| {
            look.svg_look(|look| look.rotate(180.0))
        })
}

fn month_grid_look() -> Look {
    Look::new().grid().grid_cols(3).gap_2().px_3().py_1()
}

#[derive(Clone, Copy)]
struct YearView {
    is_open: Signal<bool>,
    month: Signal<CalendarDate>,
}

impl YearView {
    fn toggle(self) {
        let is_open = self.is_open;
        let was_open = *is_open.peek();
        is_open.set(!was_open);
    }

    fn select_month(self, month: CalendarDate) {
        let shown = self.month;
        let is_open = self.is_open;
        shown.set(month);
        is_open.set(false);
    }
}

#[track_caller]
fn use_year_view(window: &mut Window, cx: &mut App) -> YearView {
    let state = try_use_context::<YearView>(window, cx);
    state.expect("The year view parts must sit inside its provider.")
}

fn start_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(START_MONTH_DAYS)
}

fn end_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(END_MONTH_DAYS)
}

fn navigation_on_the_right() -> Vec<(DayPickerPart, Look)> {
    vec![
        (
            DayPickerPart::MonthCaption,
            Look::new().ml_2p5().mr_20().justify_start(),
        ),
        (DayPickerPart::Nav, Look::new().justify_end()),
    ]
}

fn expanded_text(is_open: bool) -> &'static str {
    if is_open {
        return "true";
    }
    "false"
}

fn turn_of(is_open: bool) -> Look {
    if is_open {
        return open_chevron_look();
    }
    Look::new()
}

fn month_variant_of(is_current_month: bool) -> ButtonVariant {
    if is_current_month {
        return ButtonVariant::Default;
    }
    ButtonVariant::Outline
}

fn is_outside_range(month: CalendarDate) -> bool {
    let is_too_early = month < start_month();
    let is_too_late = month > end_month();
    is_too_early || is_too_late
}

fn months_of(year: i32) -> Vec<CalendarDate> {
    let Some(january) = CalendarDate::new(year, 1, 1) else {
        return Vec::new();
    };
    let months = (0..MONTHS_PER_YEAR).map(|index| january.add_months(index));
    months.collect()
}

fn short_month_of(month: CalendarDate) -> &'static str {
    let index = month.month() - 1;
    SHORT_MONTH_NAMES[index as usize]
}

fn year_view_caption(props: CaptionLabelProps) -> AnyElement {
    YearViewCaption::new()
        .text(props.text.clone())
        .into_any_element()
}

struct YearViewCaption {
    key: Key,
    text: String,
}

component!(YearViewCaption);

impl YearViewCaption {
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

impl RenderOnce for YearViewCaption {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, .. } = self;

        let year_view = use_year_view(window, cx);
        let is_open = (year_view.is_open)();
        let turn = turn_of(is_open);
        let chevron_look = cn([caption_chevron_look(), turn]);

        Button::new()
            .look(caption_button_look())
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Sm)
            .aria_expanded(expanded_text(is_open) == "true")
            .on_click(move |_| year_view.toggle())
            .child(text)
            .child(ChevronDownIcon::new().look(chevron_look))
    }
}

fn year_view_grid(props: MonthGridProps) -> AnyElement {
    YearViewGrid::new().child(props.children).into_any_element()
}

struct YearViewGrid {
    key: Key,
    children: Vec<AnyElement>,
}

component!(YearViewGrid);

impl YearViewGrid {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for YearViewGrid {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for YearViewGrid {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { children, .. } = self;

        let year_view = use_year_view(window, cx);
        let is_open = (year_view.is_open)();

        div()
            .look(Look::new().relative())
            .children(children)
            .when(is_open, |parent| parent.child(YearList::new()))
    }
}

struct YearList {
    key: Key,
}

component!(YearList);

impl YearList {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for YearList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let year_view = use_year_view(window, cx);
        let list_id = use_id(window, cx);
        let opening_month = use_hook(window, cx, || *year_view.month.peek());
        let current_month_node = use_signal(window, cx, || None::<FocusHandle>);
        let scroll_list_id = list_id.clone();
        use_effect(window, cx, {
            let current_month_node = current_month_node.clone();
            let opening_month = opening_month.clone();
            move || {
                let year_index = opening_month.year() - FIRST_YEAR;
                scroll_to_year(&scroll_list_id, year_index);
                let focus = {
                    let current_month_node = current_month_node.clone();
                    move || {
                        let node = current_month_node.peek().clone();
                        let Some(node) = node else {
                            return;
                        };
                        spawn(async move {
                            control::focus(&node);
                        });
                    }
                };
                start_timeout(focus, FOCUS_DELAY_MS);
            }
        });
        let rows = (FIRST_YEAR..=LAST_YEAR)
            .map(|year| year_row(&list_id, year, opening_month, current_month_node));

        div()
            .look(year_list_look())
            .child(ScrollArea::new().look(Look::new().h_full()).children(rows))
    }
}

fn year_row(
    list_id: &str,
    year: i32,
    opening_month: CalendarDate,
    current_month_node: Signal<Option<FocusHandle>>,
) -> AnyElement {
    let is_current_year = year == opening_month.year();
    let year_index = year - FIRST_YEAR;
    div()
        .id(year)
        .child(page::name_place(year_row_name(list_id, year_index)))
        .child(
            YearSection::new(opening_month, current_month_node)
                .year(year)
                .default_open(is_current_year),
        )
        .into_any_element()
}

struct YearSection {
    key: Key,
    year: i32,
    default_open: bool,
    opening_month: CalendarDate,
    current_month_node: Signal<Option<FocusHandle>>,
}

component!(YearSection);

impl YearSection {
    #[track_caller]
    pub fn new(
        opening_month: CalendarDate,
        current_month_node: Signal<Option<FocusHandle>>,
    ) -> Self {
        Self {
            key: Key::here(),
            year: 0,
            default_open: false,
            opening_month,
            current_month_node,
        }
    }

    pub fn year(mut self, year: i32) -> Self {
        self.year = year;
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }
}

impl RenderOnce for YearSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            year,
            default_open,
            opening_month,
            current_month_node,
            ..
        } = self;

        let year_view = use_year_view(window, cx);
        let shown = (year_view.month)();
        let button_looks = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
        let trigger_look = cn([button_looks, year_trigger_look()]);
        let months = months_of(year);
        let buttons = months
            .into_iter()
            .map(|month| month_button(month, shown, opening_month, current_month_node, year_view));

        Collapsible::new()
            .look(year_section_look())
            .default_open(default_open)
            .child(
                CollapsibleTrigger::new()
                    .look(trigger_look)
                    .child(ChevronDownIcon::new().look(caption_chevron_look()))
                    .child(year.to_string()),
            )
            .child(CollapsibleContent::new().child(div().look(month_grid_look()).children(buttons)))
    }
}

fn month_button(
    month: CalendarDate,
    shown: CalendarDate,
    opening_month: CalendarDate,
    current_month_node: Signal<Option<FocusHandle>>,
    year_view: YearView,
) -> AnyElement {
    let is_current_month = shown.is_same_month(month);
    let takes_focus = opening_month.is_same_month(month);
    let variant = month_variant_of(is_current_month);
    let is_disabled = is_outside_range(month);
    let label = short_month_of(month);
    let key = month.days_since_epoch();
    let keep_node = move |event: FocusHandle| {
        if !takes_focus {
            return;
        }
        current_month_node.set(Some(event));
    };

    Button::new()
        .key(key.to_string())
        .variant(variant)
        .size(ButtonSize::Sm)
        .disabled(is_disabled)
        .on_click(move |_| year_view.select_month(month))
        .on_mounted(keep_node)
        .child(label)
        .into_any_element()
}

pub struct CalendarDatePicker18 {
    key: Key,
}

component!(CalendarDatePicker18);
ndekoui_gpui::default_new!(CalendarDatePicker18);

#[allow(dead_code)]
impl CalendarDatePicker18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_hook(window, cx, clock_today);
        let month = use_signal(window, cx, || today);
        let date = use_signal(window, cx, || DaySelection::Single(Some(today)));
        let is_open = use_signal(window, cx, || false);

        let root = AnimatedCalendar::new(today)
            .look(card_look())
            .mode(DayPickerMode::Single)
            .selected(date())
            .on_select(move |next| date.set(next))
            .month(month())
            .on_month_change({
                let month = month.clone();
                move |next| month.set(next)
            })
            .start_month(start_month())
            .end_month(end_month())
            .class_names(navigation_on_the_right())
            .caption_label(CaptionLabel(year_view_caption))
            .month_grid(MonthGrid(year_view_grid));
        provide(YearView { is_open, month }, root)
    }
}

fn year_row_name(list_id: &str, year_index: i32) -> String {
    format!("{list_id}-year-{year_index}")
}

fn scroll_to_year(list_id: &str, year_index: i32) {
    let name = year_row_name(list_id, year_index);
    page::start_on(&format!("#{name}"), 0.0, false);
}
