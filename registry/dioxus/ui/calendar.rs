use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{
    CaptionDropdowns, CaptionLabel, Chevron, ChevronOrientation, ChevronProps, CustomModifier,
    DayButtonContent, DayPicker, DayPickerClassNames, DayPickerMode, DayPickerPart, DaySelection,
    DayStyle, Matcher, MonthFrame, MonthGrid, WeekNumberContent,
};
use ndekoui_dioxus::icons::{ChevronLeftIcon, ChevronRightIcon};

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

fn calendar_chevron(props: ChevronProps) -> Element {
    let class = cn(&[CHEVRON, &props.class]);
    match props.orientation {
        ChevronOrientation::Left => rsx! {
            ChevronLeftIcon { class }
        },
        ChevronOrientation::Right => rsx! {
            ChevronRightIcon { class }
        },
    }
}

/// A month grid to pick a day, several days or a range, with the days of
/// the months around shown by default. `class_names` adds classes to the
/// calendar's own, part by part.
#[component]
pub fn Calendar(
    mode: Option<DayPickerMode>,
    required: Option<bool>,
    selected: Option<DaySelection>,
    on_select: Option<EventHandler<DaySelection>>,
    today: Option<CalendarDate>,
    month: Option<CalendarDate>,
    default_month: Option<CalendarDate>,
    on_month_change: Option<EventHandler<CalendarDate>>,
    number_of_months: Option<u32>,
    week_starts_on: Option<u32>,
    show_outside_days: Option<bool>,
    #[props(default)] fixed_weeks: bool,
    #[props(default)] show_week_number: bool,
    #[props(default)] hide_navigation: bool,
    #[props(default)] hide_weekdays: bool,
    #[props(default)] disable_navigation: bool,
    #[props(default)] paged_navigation: bool,
    start_month: Option<CalendarDate>,
    end_month: Option<CalendarDate>,
    #[props(default)] disabled: Vec<Matcher>,
    #[props(default)] hidden: Vec<Matcher>,
    #[props(default)] modifiers: Vec<CustomModifier>,
    #[props(default)] modifiers_class_names: Vec<(String, String)>,
    #[props(default)] min: u32,
    #[props(default)] max: u32,
    #[props(into)] dir: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(default)] class_names: Vec<(DayPickerPart, String)>,
    chevron: Option<Chevron>,
    month_frame: Option<MonthFrame>,
    day_style: Option<DayStyle>,
    #[props(default)] exclude_disabled: bool,
    caption_label: Option<CaptionLabel>,
    month_grid: Option<MonthGrid>,
    day_button_content: Option<DayButtonContent>,
    week_number_content: Option<WeekNumberContent>,
    caption_dropdowns: Option<CaptionDropdowns>,
) -> Element {
    let shows_outside_days = show_outside_days.unwrap_or(true);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ROOT, &caller_classes]);
    let names = merged_class_names(&class_names);
    let drawn_chevron = chevron.unwrap_or(Chevron(calendar_chevron));

    rsx! {
        DayPicker {
            mode,
            required,
            selected,
            on_select,
            today,
            month,
            default_month,
            on_month_change,
            number_of_months,
            week_starts_on,
            show_outside_days: shows_outside_days,
            fixed_weeks,
            show_week_number,
            hide_navigation,
            hide_weekdays,
            disable_navigation,
            paged_navigation,
            start_month,
            end_month,
            disabled,
            hidden,
            modifiers,
            modifiers_class_names,
            min,
            max,
            dir,
            class: classes,
            class_names: names,
            chevron: drawn_chevron,
            month_frame,
            day_style,
            exclude_disabled,
            caption_label,
            month_grid,
            day_button_content,
            week_number_content,
            caption_dropdowns,
        }
    }
}
