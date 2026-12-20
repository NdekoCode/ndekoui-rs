use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    CaptionLabel, CaptionLabelProps, DayPickerMode, DayPickerPart, DaySelection, MonthGrid,
    MonthGridProps,
};
use ndekoui_dioxus::effect::start_timeout;
use ndekoui_dioxus::icons::ChevronDownIcon;
use ndekoui_dioxus::use_id;

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::scroll_area::ScrollArea;

const CARD: &str = "bg-card hairline-ring ring-border overflow-hidden rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// 1 July 1980, in days since 1970-01-01.
const START_MONTH_DAYS: i64 = 3834;

/// 1 July 2030, in days since 1970-01-01.
const END_MONTH_DAYS: i64 = 22096;

const FIRST_YEAR: i32 = 1980;

const LAST_YEAR: i32 = 2030;

const FOCUS_DELAY_MS: u64 = 100;

const MONTHS_PER_YEAR: i32 = 12;

const SHORT_MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

const CAPTION_BUTTON: &str = "-ms-2 text-[13px] font-medium";

const CAPTION_CHEVRON: &str = "text-muted-foreground shrink-0 transition-transform duration-200";

const OPEN_CHEVRON: &str = "rotate-180";

const YEAR_LIST: &str = "bg-card absolute inset-0 z-20 -mx-2 -mb-2";

const YEAR_SECTION: &str = "hairline-t border-border px-2 py-1.5";

const YEAR_TRIGGER: &str =
    "w-full justify-start text-[13px] font-medium [&[data-panel-open]>svg]:rotate-180";

const MONTH_GRID: &str = "grid grid-cols-3 gap-2 px-3 py-1";

/// Scrolls the list so the current year sits at its top: the year's row
/// holds the section whose place among the sections is the year's.
const SCROLL_TO_YEAR: &str = r#"
const [listId, yearIndex] = await dioxus.recv();
const list = document.getElementById(listId);
if (!list) {
  return;
}
const viewport = list.querySelector("[data-slot=scroll-area-viewport]");
const sections = list.querySelectorAll("[data-slot=collapsible]");
const section = sections[yearIndex];
if (!viewport || !section) {
  return;
}
viewport.scrollTop = section.parentElement.offsetTop;
"#;

/// Whether the year view is open, and the month on show, which the caption
/// and the grid share.
#[derive(Clone, Copy)]
struct YearView {
    is_open: Signal<bool>,
    month: Signal<CalendarDate>,
}

impl YearView {
    fn toggle(self) {
        let mut is_open = self.is_open;
        let was_open = *is_open.peek();
        is_open.set(!was_open);
    }

    fn select_month(self, month: CalendarDate) {
        let mut shown = self.month;
        let mut is_open = self.is_open;
        shown.set(month);
        is_open.set(false);
    }
}

fn use_year_view() -> YearView {
    let state = try_use_context::<YearView>();
    state.expect("The year view parts must sit inside its provider.")
}

fn start_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(START_MONTH_DAYS)
}

fn end_month() -> CalendarDate {
    CalendarDate::from_days_since_epoch(END_MONTH_DAYS)
}

/// The month's name on the left, the buttons on the right.
fn navigation_on_the_right() -> Vec<(DayPickerPart, String)> {
    vec![
        (
            DayPickerPart::MonthCaption,
            "ms-2.5 me-20 justify-start".to_string(),
        ),
        (DayPickerPart::Nav, "justify-end".to_string()),
    ]
}

fn expanded_text(is_open: bool) -> &'static str {
    if is_open {
        return "true";
    }
    "false"
}

fn turn_of(is_open: bool) -> &'static str {
    if is_open {
        return OPEN_CHEVRON;
    }
    ""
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

/// The first day of each month of `year`.
fn months_of(year: i32) -> Vec<CalendarDate> {
    let Some(january) = CalendarDate::new(year, 1, 1) else {
        return Vec::new();
    };
    let months = (0..MONTHS_PER_YEAR).map(|index| january.add_months(index));
    months.collect()
}

/// `MMM`: `Jul`.
fn short_month_of(month: CalendarDate) -> &'static str {
    let index = month.month() - 1;
    SHORT_MONTH_NAMES[index as usize]
}

/// The calendar's `CaptionLabel`: the picker draws it while it draws, so
/// the caption with its state is a component.
fn year_view_caption(props: CaptionLabelProps) -> Element {
    rsx! {
        YearViewCaption { text: props.text }
    }
}

/// The month's caption as a button that opens and closes the year view.
#[component]
fn YearViewCaption(text: String) -> Element {
    let year_view = use_year_view();
    let is_open = (year_view.is_open)();
    let turn = turn_of(is_open);
    let chevron_class = cn(&[CAPTION_CHEVRON, turn]);

    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Sm,
            class: CAPTION_BUTTON,
            aria_expanded: expanded_text(is_open),
            onclick: move |_| year_view.toggle(),
            {text}
            ChevronDownIcon { class: chevron_class }
        }
    }
}

/// The calendar's `MonthGrid`, a component for its state.
fn year_view_grid(props: MonthGridProps) -> Element {
    rsx! {
        YearViewGrid { {props.children} }
    }
}

/// The month's grid, with the year view over it while it is open.
#[component]
fn YearViewGrid(children: Element) -> Element {
    let year_view = use_year_view();
    let is_open = (year_view.is_open)();

    rsx! {
        div { class: "relative",
            {children}
            if is_open {
                YearList {}
            }
        }
    }
}

/// Every year from 1980 to 2030, the current one open, scrolled to and
/// with its month focused.
#[component]
fn YearList() -> Element {
    let year_view = use_year_view();
    let list_id = use_id();
    let opening_month = use_hook(|| *year_view.month.peek());
    let current_month_node = use_signal(|| None::<Rc<MountedData>>);
    let scroll_list_id = list_id.clone();
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let year_index = opening_month.year() - FIRST_YEAR;
        let script = document::eval(SCROLL_TO_YEAR);
        let _ = script.send((scroll_list_id.clone(), year_index));
        let focus = move || {
            let node = current_month_node.peek().clone();
            let Some(node) = node else {
                return;
            };
            spawn(async move {
                let _ = node.set_focus(true).await;
            });
        };
        start_timeout(focus, FOCUS_DELAY_MS);
    });
    let rows =
        (FIRST_YEAR..=LAST_YEAR).map(|year| year_row(year, opening_month, current_month_node));

    rsx! {
        div { id: list_id, class: YEAR_LIST,
            ScrollArea { class: "h-full", {rows} }
        }
    }
}

/// A year's row.
fn year_row(
    year: i32,
    opening_month: CalendarDate,
    current_month_node: Signal<Option<Rc<MountedData>>>,
) -> Element {
    let is_current_year = year == opening_month.year();
    rsx! {
        div { key: "{year}",
            YearSection {
                year,
                default_open: is_current_year,
                opening_month,
                current_month_node,
            }
        }
    }
}

/// A year that opens to its months.
#[component]
fn YearSection(
    year: i32,
    default_open: bool,
    opening_month: CalendarDate,
    current_month_node: Signal<Option<Rc<MountedData>>>,
) -> Element {
    let year_view = use_year_view();
    let shown = (year_view.month)();
    let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let trigger_class = cn(&[&button_classes, YEAR_TRIGGER]);
    let months = months_of(year);
    let buttons = months
        .into_iter()
        .map(|month| month_button(month, shown, opening_month, current_month_node, year_view));

    rsx! {
        Collapsible { default_open, class: YEAR_SECTION,
            CollapsibleTrigger { class: trigger_class,
                ChevronDownIcon { class: CAPTION_CHEVRON }
                "{year}"
            }
            CollapsibleContent {
                div { class: MONTH_GRID, {buttons} }
            }
        }
    }
}

/// A month of the year view, filled while it is the month on show. The
/// month that was on show as the view opened keeps its node to take the
/// focus.
fn month_button(
    month: CalendarDate,
    shown: CalendarDate,
    opening_month: CalendarDate,
    mut current_month_node: Signal<Option<Rc<MountedData>>>,
    year_view: YearView,
) -> Element {
    let is_current_month = shown.is_same_month(month);
    let takes_focus = opening_month.is_same_month(month);
    let variant = month_variant_of(is_current_month);
    let is_disabled = is_outside_range(month);
    let label = short_month_of(month);
    let key = month.days_since_epoch();
    let keep_node = move |event: MountedEvent| {
        if !takes_focus {
            return;
        }
        current_month_node.set(Some(event.data()));
    };

    rsx! {
        Button {
            key: "{key}",
            variant,
            size: ButtonSize::Sm,
            disabled: is_disabled,
            onclick: move |_| year_view.select_month(month),
            onmounted: keep_node,
            {label}
        }
    }
}

/// A month to pick one day whose caption opens a year view: every year
/// from 1980 to 2030, each opening to its months.
#[component]
pub fn CalendarDatePicker18() -> Element {
    let today = use_hook(clock_today);
    let mut month = use_signal(|| today);
    let mut date = use_signal(|| DaySelection::Single(Some(today)));
    let is_open = use_signal(|| false);
    use_context_provider(|| YearView { is_open, month });

    rsx! {
        AnimatedCalendar {
            today,
            mode: DayPickerMode::Single,
            selected: date(),
            on_select: move |next| date.set(next),
            month: month(),
            on_month_change: move |next| month.set(next),
            start_month: start_month(),
            end_month: end_month(),
            class: CARD,
            class_names: navigation_on_the_right(),
            caption_label: CaptionLabel(year_view_caption),
            month_grid: MonthGrid(year_view_grid),
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
