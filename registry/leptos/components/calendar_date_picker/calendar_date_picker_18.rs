use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlDivElement, HtmlElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{
    CaptionLabelProps, DayPickerMode, DayPickerPart, DaySelection, MonthGridProps,
};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::ChevronDownIcon;

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::scroll_area::ScrollArea;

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

const VIEWPORT: &str = "[data-slot=scroll-area-viewport]";

const MONTH_BUTTON: &str = "[data-slot=button]";

/// Whether the year view is open, and the month on show, which the caption
/// and the grid share.
#[derive(Clone, Copy)]
struct YearView {
    is_open: RwSignal<bool>,
    month: RwSignal<CalendarDate>,
}

impl YearView {
    fn toggle(self) {
        self.is_open.update(|is_open| *is_open = !*is_open);
    }

    fn select_month(self, month: CalendarDate) {
        self.month.set(month);
        self.is_open.set(false);
    }
}

fn use_year_view() -> YearView {
    let state = use_context::<YearView>();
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

/// The month's caption as a button that opens and closes the year view.
fn year_view_caption(props: CaptionLabelProps) -> AnyView {
    let year_view = use_year_view();
    let text = props.text;
    let toggle = move |_: ev::MouseEvent| year_view.toggle();
    let expanded = move || {
        let is_open = year_view.is_open.get();
        expanded_text(is_open)
    };
    let chevron_class = move || {
        let is_open = year_view.is_open.get();
        let turn = turn_of(is_open);
        cn(&[CAPTION_CHEVRON, turn])
    };

    view! {
        <Button
            variant=ButtonVariant::Ghost
            size=ButtonSize::Sm
            class=CAPTION_BUTTON
            attr:aria-expanded=expanded
            on_click=toggle
        >
            {text}
            <ChevronDownIcon class=Signal::derive(chevron_class) />
        </Button>
    }
    .into_any()
}

/// The month's grid, with the year view over it while it is open.
fn year_view_grid(props: MonthGridProps) -> AnyView {
    let year_view = use_year_view();
    let table = props.children;
    let list = move || {
        let is_open = year_view.is_open.get();
        if !is_open {
            return None;
        }
        Some(view! { <YearList /> })
    };

    view! {
        <div class="relative">
            {table()}
            {list}
        </div>
    }
    .into_any()
}

/// Scrolls the list so the current year sits at its top.
fn scroll_to_current_year(list: &HtmlDivElement, current_year: NodeRef<html::Div>) {
    let Ok(Some(viewport)) = list.query_selector(VIEWPORT) else {
        return;
    };
    let Some(year_element) = current_year.get_untracked() else {
        return;
    };
    let top = year_element.offset_top();
    viewport.set_scroll_top(top);
}

/// Focuses the button of `month` in the current year's section.
fn focus_current_month(current_year: NodeRef<html::Div>, month: CalendarDate) {
    let Some(year_element) = current_year.get_untracked() else {
        return;
    };
    let Ok(buttons) = year_element.query_selector_all(MONTH_BUTTON) else {
        return;
    };
    let index = month.month() - 1;
    let Some(button) = buttons.item(index) else {
        return;
    };
    let Ok(button) = button.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = button.focus();
}

/// Every year from 1980 to 2030, the current one open, scrolled to and
/// with its month focused.
#[component]
fn YearList() -> impl IntoView {
    let year_view = use_year_view();
    let list = NodeRef::<html::Div>::new();
    let current_year = NodeRef::<html::Div>::new();
    let opening_month = year_view.month.get_untracked();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(list_element) = list.get() else {
            return;
        };
        scroll_to_current_year(&list_element, current_year);
        let focus = move || focus_current_month(current_year, opening_month);
        let timeout = start_timeout(focus, FOCUS_DELAY_MS);
        on_cleanup(move || timeout.clear());
    });
    let years = move || {
        let rows = (FIRST_YEAR..=LAST_YEAR).map(|year| year_row(year, opening_month, current_year));
        rows.collect_view()
    };

    view! {
        <div node_ref=list class=YEAR_LIST>
            <ScrollArea class="h-full">{years}</ScrollArea>
        </div>
    }
}

/// A year's row, which holds the current year's node.
fn year_row(year: i32, opening_month: CalendarDate, current_year: NodeRef<html::Div>) -> AnyView {
    let is_current_year = year == opening_month.year();
    let section = view! { <YearSection year=year default_open=is_current_year /> };
    if is_current_year {
        return view! { <div node_ref=current_year>{section}</div> }.into_any();
    }
    view! { <div>{section}</div> }.into_any()
}

/// A year that opens to its months.
#[component]
fn YearSection(year: i32, default_open: bool) -> impl IntoView {
    let title = year.to_string();
    let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let trigger_class = cn(&[&button_classes, YEAR_TRIGGER]);
    let months = move || {
        let buttons = months_of(year).into_iter().map(month_button);
        buttons.collect_view()
    };

    view! {
        <Collapsible default_open=default_open class=YEAR_SECTION>
            <CollapsibleTrigger class=trigger_class>
                <ChevronDownIcon class=CAPTION_CHEVRON />
                {title}
            </CollapsibleTrigger>
            <CollapsibleContent>
                <div class=MONTH_GRID>{months}</div>
            </CollapsibleContent>
        </Collapsible>
    }
}

/// A month of the year view, filled while it is the month on show.
fn month_button(month: CalendarDate) -> impl IntoView {
    let year_view = use_year_view();
    let variant = Signal::derive(move || {
        let shown = year_view.month.get();
        let is_current_month = shown.is_same_month(month);
        month_variant_of(is_current_month)
    });
    let is_disabled = is_outside_range(month);
    let label = short_month_of(month);
    let select = move |_: ev::MouseEvent| year_view.select_month(month);

    view! {
        <Button variant=variant size=ButtonSize::Sm disabled=is_disabled on_click=select>
            {label}
        </Button>
    }
}

/// A month to pick one day whose caption opens a year view: every year
/// from 1980 to 2030, each opening to its months.
#[component]
pub fn CalendarDatePicker18() -> impl IntoView {
    let today = clock_today();
    let month = RwSignal::new(today);
    let date = RwSignal::new(DaySelection::Single(Some(today)));
    let year_view = YearView {
        is_open: RwSignal::new(false),
        month,
    };
    provide_context(year_view);

    view! {
        <AnimatedCalendar
            today=today
            mode=DayPickerMode::Single
            selected=date
            on_select=move |next| date.set(next)
            month=month
            on_month_change=move |next| month.set(next)
            start_month=start_month()
            end_month=end_month()
            class=CARD
            class_names=navigation_on_the_right()
            caption_label=year_view_caption
            month_grid=year_view_grid
        />
    }
}
