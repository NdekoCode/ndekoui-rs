use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{
    CaptionDropdowns, CaptionLabel, Chevron, ChevronOrientation, ChevronProps, CustomModifier,
    DayButtonContent, DayPicker, DayPickerClassNames, DayPickerMode, DayPickerPart, DaySelection,
    DayStyle, Matcher, MonthFrame, MonthGrid, WeekNumberContent,
};
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

const NAV_BUTTON_TONE: &str = "text-muted-foreground hover:text-foreground";

const DAY_BUTTON: &str = concat!(
    "relative flex size-9 items-center justify-center whitespace-nowrap rounded-md p-0 text-[13px] tabular-nums text-foreground outline-none ",
    "transition-[color,background-color,border-radius,box-shadow,scale] duration-150 ease-(--ease-out-strong) hover:not-in-data-selected:bg-foreground/5 active:scale-90 ",
    "focus-visible:z-10 focus-visible:ring-[3px] focus-visible:ring-ring/25 ",
    "group-data-selected:bg-primary group-data-selected:text-primary-foreground ",
    "group-data-disabled:pointer-events-none group-data-disabled:text-foreground/30 group-data-disabled:line-through ",
    "group-data-outside:text-foreground/30 group-data-selected:group-data-outside:text-primary-foreground ",
    "group-[.range-start:not(.range-end)]:rounded-e-none group-[.range-end:not(.range-start)]:rounded-s-none ",
    "group-[.range-middle]:rounded-none group-[.range-middle]:group-data-selected:bg-primary/[0.08] group-[.range-middle]:group-data-selected:text-foreground",
);

const TODAY: &str = concat!(
    "*:after:pointer-events-none *:after:absolute *:after:bottom-1 *:after:start-1/2 *:after:z-10 *:after:size-[3px] *:after:-translate-x-1/2 *:after:rounded-full *:after:bg-primary *:after:transition-colors ",
    "[&[data-selected]:not(.range-middle)>*]:after:bg-primary-foreground [&[data-disabled]>*]:after:bg-foreground/30",
);

const MONTHS: &str = "relative flex flex-col gap-4 sm:flex-row";
const MONTH: &str = "w-full";
const MONTH_CAPTION: &str = "relative z-20 mx-10 mb-1 flex h-9 items-center justify-center";
const CAPTION_LABEL: &str = "text-[13px] font-medium";
const NAV: &str = "absolute top-0 z-10 flex w-full justify-between";
const WEEKDAY: &str = "size-9 p-0 text-xs font-medium text-muted-foreground";
const DAY: &str = "group size-9 px-0 py-px text-[13px]";
const RANGE_START: &str = "range-start";
const RANGE_END: &str = "range-end";
const RANGE_MIDDLE: &str = "range-middle";
const OUTSIDE: &str =
    "text-muted-foreground data-selected:bg-primary/[0.08] data-selected:text-muted-foreground";
const HIDDEN: &str = "invisible";
const WEEK_NUMBER: &str = "size-9 p-0 text-xs font-medium text-muted-foreground";
const ROOT: &str = "w-fit";
const CHEVRON: &str = "size-4";

fn nav_button() -> String {
    let variant_classes = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    cn(&[&variant_classes, NAV_BUTTON_TONE])
}

/// The calendar's own class for `part`, none where react-day-picker's
/// `rdp-` class stays.
fn default_class_of(part: DayPickerPart) -> Option<String> {
    let class = match part {
        DayPickerPart::Months => MONTHS,
        DayPickerPart::Month => MONTH,
        DayPickerPart::MonthCaption => MONTH_CAPTION,
        DayPickerPart::CaptionLabel => CAPTION_LABEL,
        DayPickerPart::Nav => NAV,
        DayPickerPart::ButtonPrevious | DayPickerPart::ButtonNext => return Some(nav_button()),
        DayPickerPart::Weekday => WEEKDAY,
        DayPickerPart::DayButton => DAY_BUTTON,
        DayPickerPart::Day => DAY,
        DayPickerPart::RangeStart => RANGE_START,
        DayPickerPart::RangeEnd => RANGE_END,
        DayPickerPart::RangeMiddle => RANGE_MIDDLE,
        DayPickerPart::Today => TODAY,
        DayPickerPart::Outside => OUTSIDE,
        DayPickerPart::Hidden => HIDDEN,
        DayPickerPart::WeekNumber => WEEK_NUMBER,
        _ => return None,
    };
    Some(class.to_string())
}

/// The calendar's classes, each caller's class merged after the calendar's
/// own for its part.
fn merged_class_names(overrides: &[(DayPickerPart, String)]) -> DayPickerClassNames {
    let mut names = DayPickerClassNames::default();
    for part in DayPickerPart::ALL {
        if let Some(class) = default_class_of(part) {
            names.set(part, class);
        }
    }
    for (part, value) in overrides {
        let own = default_class_of(*part);
        let own = own.unwrap_or_default();
        let merged = cn(&[&own, value]);
        names.set(*part, merged);
    }
    names
}

fn calendar_chevron(props: ChevronProps) -> AnyView {
    let class = cn(&[CHEVRON, &props.class]);
    match props.orientation {
        ChevronOrientation::Left => view! { <ChevronLeftIcon class=class /> }.into_any(),
        ChevronOrientation::Right => view! { <ChevronRightIcon class=class /> }.into_any(),
    }
}

/// A month grid to pick a day, several days or a range, with the days of
/// the months around shown by default. `class_names` adds classes to the
/// calendar's own, part by part.
#[component]
pub fn Calendar(
    #[prop(into, optional)] mode: MaybeProp<DayPickerMode>,
    #[prop(into, optional)] required: MaybeProp<bool>,
    #[prop(into, optional)] selected: MaybeProp<DaySelection>,
    #[prop(into, optional)] on_select: Option<Callback<DaySelection>>,
    #[prop(into, optional)] today: MaybeProp<CalendarDate>,
    #[prop(into, optional)] month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] default_month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] on_month_change: Option<Callback<CalendarDate>>,
    #[prop(into, optional)] number_of_months: MaybeProp<u32>,
    #[prop(into, optional)] week_starts_on: MaybeProp<u32>,
    #[prop(into, optional)] show_outside_days: MaybeProp<bool>,
    #[prop(into, optional)] fixed_weeks: Signal<bool>,
    #[prop(into, optional)] show_week_number: Signal<bool>,
    #[prop(into, optional)] hide_navigation: Signal<bool>,
    #[prop(into, optional)] hide_weekdays: Signal<bool>,
    #[prop(into, optional)] disable_navigation: Signal<bool>,
    #[prop(into, optional)] paged_navigation: Signal<bool>,
    #[prop(into, optional)] start_month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] end_month: MaybeProp<CalendarDate>,
    #[prop(into, optional)] disabled: Signal<Vec<Matcher>>,
    #[prop(into, optional)] hidden: Signal<Vec<Matcher>>,
    #[prop(into, optional)] modifiers: Signal<Vec<CustomModifier>>,
    #[prop(into, optional)] modifiers_class_names: Signal<Vec<(String, String)>>,
    #[prop(into, optional)] min: Signal<u32>,
    #[prop(into, optional)] max: Signal<u32>,
    #[prop(into, optional)] dir: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] class_names: Signal<Vec<(DayPickerPart, String)>>,
    #[prop(optional)] chevron: Option<Chevron>,
    #[prop(optional)] month_frame: Option<MonthFrame>,
    #[prop(optional)] day_style: Option<DayStyle>,
    #[prop(into, optional)] exclude_disabled: Signal<bool>,
    #[prop(optional)] caption_label: Option<CaptionLabel>,
    #[prop(optional)] month_grid: Option<MonthGrid>,
    #[prop(optional)] day_button_content: Option<DayButtonContent>,
    #[prop(optional)] week_number_content: Option<WeekNumberContent>,
    #[prop(optional)] caption_dropdowns: Option<CaptionDropdowns>,
) -> impl IntoView {
    let shows_outside_days = Signal::derive(move || {
        let given = show_outside_days.get();
        given.unwrap_or(true)
    });
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    });
    let names = Signal::derive(move || class_names.with(|overrides| merged_class_names(overrides)));
    let drawn_chevron = chevron.unwrap_or(calendar_chevron);

    view! {
        <DayPicker
            mode=mode
            required=required
            selected=selected
            nostrip:on_select=on_select
            today=today
            month=month
            default_month=default_month
            nostrip:on_month_change=on_month_change
            number_of_months=number_of_months
            week_starts_on=week_starts_on
            show_outside_days=shows_outside_days
            fixed_weeks=fixed_weeks
            show_week_number=show_week_number
            hide_navigation=hide_navigation
            hide_weekdays=hide_weekdays
            disable_navigation=disable_navigation
            paged_navigation=paged_navigation
            start_month=start_month
            end_month=end_month
            disabled=disabled
            hidden=hidden
            modifiers=modifiers
            modifiers_class_names=modifiers_class_names
            min=min
            max=max
            dir=dir
            class=classes
            class_names=names
            chevron=drawn_chevron
            nostrip:month_frame=month_frame
            nostrip:day_style=day_style
            exclude_disabled=exclude_disabled
            nostrip:caption_label=caption_label
            nostrip:month_grid=month_grid
            nostrip:day_button_content=day_button_content
            nostrip:week_number_content=week_number_content
            nostrip:caption_dropdowns=caption_dropdowns
        />
    }
}
