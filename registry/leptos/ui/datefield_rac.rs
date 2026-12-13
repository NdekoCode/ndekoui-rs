use leptos::prelude::*;
use ndekoui_leptos::aria_date_field::{
    CalendarDate, DateField as DateFieldRac, DateInput as DateInputRac, Granularity, HourCycle,
    TimeField as TimeFieldRac, TimeValue,
};
use ndekoui_leptos::cn;

/// A field for a day: its label and its input go inside.
#[component]
pub fn DateField(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] granularity: Granularity,
    #[prop(optional)] hour_cycle: HourCycle,
    #[prop(into, optional)] value: Option<Signal<Option<CalendarDate>>>,
    #[prop(optional)] default_value: Option<CalendarDate>,
    #[prop(into, optional)] on_change: Option<Callback<Option<CalendarDate>>>,
    children: Children,
) -> impl IntoView {
    let class = cn(&[&class.get_untracked().unwrap_or_default()]);
    view! {
        <DateFieldRac
            class=class
            granularity=granularity
            hour_cycle=hour_cycle
            nostrip:value=value
            nostrip:default_value=default_value
            nostrip:on_change=on_change
        >
            {children()}
        </DateFieldRac>
    }
}

/// A field for a time of day: its label and its input go inside.
#[component]
pub fn TimeField(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] value: Option<Signal<Option<TimeValue>>>,
    #[prop(optional)] default_value: Option<TimeValue>,
    #[prop(into, optional)] on_change: Option<Callback<Option<TimeValue>>>,
    children: Children,
) -> impl IntoView {
    let class = cn(&[&class.get_untracked().unwrap_or_default()]);
    view! {
        <TimeFieldRac
            class=class
            nostrip:value=value
            nostrip:default_value=default_value
            nostrip:on_change=on_change
        >
            {children()}
        </TimeFieldRac>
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
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] unstyled: bool,
    #[prop(optional)] field_slot: Option<&'static str>,
) -> impl IntoView {
    let is_styled = !unstyled;
    let caller_classes = class.get_untracked().unwrap_or_default();
    let mut style = "";
    if is_styled {
        style = DATE_INPUT_STYLE;
    }
    let class = cn(&[style, &caller_classes]);
    let segment_class = cn(&[SEGMENT]);
    view! {
        <DateInputRac class=class segment_class=segment_class nostrip:field_slot=field_slot />
    }
}
