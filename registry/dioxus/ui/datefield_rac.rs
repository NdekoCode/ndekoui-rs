use dioxus::prelude::*;
use ndekoui_dioxus::aria_date_field::{
    CalendarDate, DateField as DateFieldRac, DateInput as DateInputRac, Granularity, HourCycle,
    TimeField as TimeFieldRac, TimeValue,
};
use ndekoui_dioxus::cn;

/// A field for a day: its label and its input go inside.
#[component]
pub fn DateField(
    class: Option<String>,
    #[props(default)] granularity: Granularity,
    #[props(default)] hour_cycle: HourCycle,
    value: Option<ReadSignal<Option<CalendarDate>>>,
    default_value: Option<CalendarDate>,
    on_change: Option<EventHandler<Option<CalendarDate>>>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class = cn(&[&caller_classes]);
    rsx! {
        DateFieldRac {
            class,
            granularity,
            hour_cycle,
            value,
            default_value,
            on_change,
            {children}
        }
    }
}

/// A field for a time of day: its label and its input go inside.
#[component]
pub fn TimeField(
    class: Option<String>,
    value: Option<ReadSignal<Option<TimeValue>>>,
    default_value: Option<TimeValue>,
    on_change: Option<EventHandler<Option<TimeValue>>>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let class = cn(&[&caller_classes]);
    rsx! {
        TimeFieldRac {
            class,
            value,
            default_value,
            on_change,
            {children}
        }
    }
}

pub const SEGMENT: &str = concat!(
    "inline rounded-[4px] p-0.5 tabular-nums text-foreground caret-transparent outline-none ",
    "data-placeholder:text-muted-foreground/75 data-[type=literal]:px-0 data-[type=literal]:text-muted-foreground/75 ",
    "data-focused:bg-primary/10 data-focused:text-foreground data-focused:data-placeholder:text-foreground ",
    "data-invalid:text-destructive-ink data-invalid:data-placeholder:text-destructive-ink data-invalid:data-focused:bg-destructive data-invalid:data-focused:text-white data-invalid:data-focused:data-placeholder:text-white ",
    "data-disabled:cursor-not-allowed data-disabled:opacity-50",
);

pub const DATE_INPUT_STYLE: &str = concat!(
    "relative inline-flex h-8 w-full items-center overflow-hidden whitespace-nowrap rounded-md border border-transparent bg-card px-2.5 text-[13px] ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none transition-[color,box-shadow,border-color] dark:bg-foreground/[0.04] dark:ring-foreground/15 ",
    "data-focus-within:border-foreground/30 data-focus-within:ring-[3px] data-focus-within:ring-ring/25 dark:data-focus-within:ring-ring/25 ",
    "data-focus-within:has-aria-invalid:border-destructive/60 data-focus-within:has-aria-invalid:ring-destructive/20 dark:data-focus-within:has-aria-invalid:ring-destructive/40",
);

/// The field's segments in a box, styled unless `unstyled`. In a range
/// picker, `field_slot` (React's `slot`) says which end it holds.
#[component]
pub fn DateInput(
    class: Option<String>,
    #[props(default)] unstyled: bool,
    field_slot: Option<&'static str>,
) -> Element {
    let is_styled = !unstyled;
    let caller_classes = class.unwrap_or_default();
    let mut style = "";
    if is_styled {
        style = DATE_INPUT_STYLE;
    }
    let class = cn(&[style, &caller_classes]);
    let segment_class = cn(&[SEGMENT]);
    rsx! {
        DateInputRac { class, segment_class, field_slot }
    }
}
