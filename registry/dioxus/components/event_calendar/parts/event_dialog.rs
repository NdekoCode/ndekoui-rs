//! One layer for reading and changing an event. A click on an event opens
//! it here, ready to edit; a click on an empty slot opens it as a new event
//! at that time.

use dioxus::prelude::*;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection, Matcher};
use ndekoui_dioxus::icons::{CalendarIcon, TrashIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::{CONTROL_RECIPE, ControlSize};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::calendar::Calendar;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::textarea::Textarea;

use super::calendar_time::{
    Moment, at_time, day_of, end_of, hours_of, is_same_day, long_date, minutes_of, month_day,
    month_day_time, start_of, time_label, weekday_month_day,
};
use super::constants::{END_HOUR, EVENT_COLORS, START_HOUR};
use super::types::{CalendarEvent, EventColor, EventColorOption};
use super::use_event_editor::EventEditor;

const EASE_OUT: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);
const ENTER: Transition = Transition::tween(0.15, EASE_OUT);
const EXIT: Transition = Transition::tween(0.1, EASE_OUT);
const SWAP: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP,
    delay: 0.0,
    exit_transition: SWAP,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP,
    delay: 0.0,
    exit_transition: SWAP,
    exit_delay: 0.0,
};

const ERROR_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const DATE_TRIGGER_TAIL: &str = "group flex cursor-pointer items-center justify-between gap-2 text-left data-popup-open:border-foreground/30";

const COLOR_SWATCH: &str = concat!(
    "size-6 bg-(--swatch) ring-(--swatch) shadow-none ",
    "dark:bg-(--swatch) dark:ring-(--swatch) ",
    "data-checked:bg-(--swatch) data-checked:ring-(--swatch) dark:data-checked:bg-(--swatch) dark:data-checked:ring-(--swatch)",
);

const UNTITLED: &str = "Untitled event";

const QUARTER_MINUTES: i64 = 15;

fn date_trigger_class() -> String {
    cn(&[
        CONTROL_RECIPE,
        ControlSize::Default.class(),
        DATE_TRIGGER_TAIL,
    ])
}

fn quarter_value_of(hour: i64, minute: i64) -> String {
    format!("{hour:02}:{minute:02}")
}

fn quarter_label_of(hour: i64, minute: i64) -> String {
    let reference_day = day_of(0);
    let time = at_time(reference_day, hour, minute);
    time_label(time)
}

fn time_options() -> Vec<ItemLabel> {
    let mut options = Vec::new();
    for hour in START_HOUR..=END_HOUR {
        for quarter in 0..4 {
            let minute = quarter * QUARTER_MINUTES;
            let value = quarter_value_of(hour, minute);
            let label = quarter_label_of(hour, minute);
            options.push(ItemLabel::new(value, label));
        }
    }
    options
}

fn time_for_input(time: Moment) -> String {
    let quarter = minutes_of(time) / QUARTER_MINUTES;
    quarter_value_of(hours_of(time), quarter * QUARTER_MINUTES)
}

fn hours_and_minutes_of(time: &str) -> (i64, i64) {
    let mut parts = time.split(':');
    let hours = parts.next().unwrap_or("0");
    let minutes = parts.next().unwrap_or("0");
    let hours = hours.parse().unwrap_or(0);
    let minutes = minutes.parse().unwrap_or(0);
    (hours, minutes)
}

fn is_hour_outside_day(hours: i64) -> bool {
    let is_before = hours < START_HOUR;
    let is_after = hours > END_HOUR;
    is_before || is_after
}

/// When the event runs, in a sentence: the subtitle of the dialog.
fn when_label_of(event: &CalendarEvent) -> String {
    let is_one_day = is_same_day(event.start, event.end);
    let is_all_day_on_one_day = event.all_day && is_one_day;
    if is_all_day_on_one_day {
        let day = weekday_month_day(event.start);
        return format!("{day}, all day");
    }
    if event.all_day {
        let first = month_day(event.start);
        let last = month_day(event.end);
        return format!("{first} to {last}, all day");
    }
    if is_one_day {
        let day = weekday_month_day(event.start);
        let start = time_label(event.start);
        let end = time_label(event.end);
        return format!("{day}, {start} to {end}");
    }
    let start = month_day_time(event.start);
    let end = month_day_time(event.end);
    format!("{start} to {end}")
}

fn title_of(is_existing: bool) -> &'static str {
    if is_existing {
        return "Edit event";
    }
    "New event"
}

fn save_label_of(is_existing: bool) -> &'static str {
    if is_existing {
        return "Save changes";
    }
    "Create event"
}

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn label_of_color(color: EventColor, options: &[EventColorOption]) -> String {
    let option = options.iter().find(|option| option.value == color);
    let label = option.map(|option| option.label);
    label.unwrap_or_default().to_string()
}

fn disabled_matchers_of(disabled_before: Option<CalendarDate>) -> Vec<Matcher> {
    let Some(before) = disabled_before else {
        return Vec::new();
    };
    vec![Matcher::Before(before)]
}

fn picked_day_of(selection: DaySelection) -> Option<CalendarDate> {
    let DaySelection::Single(picked) = selection else {
        return None;
    };
    picked
}

/// A date field: the date as a button that opens a month to pick another.
#[component]
fn DatePickerField(
    id: String,
    label: &'static str,
    date: CalendarDate,
    disabled_before: Option<CalendarDate>,
    on_pick: EventHandler<CalendarDate>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let trigger_label = long_date(start_of(date));
    let pick = move |selection: DaySelection| {
        let Some(picked) = picked_day_of(selection) else {
            return;
        };
        on_pick.call(picked);
        is_open.set(false);
    };
    rsx! {
        div { class: "flex flex-1 flex-col gap-1.5",
            Label { r#for: "{id}", "{label}" }
            Popover {
                open: is_open(),
                on_open_change: move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open),
                PopoverTrigger { id: id.clone(), class: date_trigger_class(),
                    span { class: "truncate", "{trigger_label}" }
                    CalendarIcon { class: "text-muted-foreground size-4 shrink-0" }
                }
                PopoverContent { class: "w-auto p-2", align: Align::Start,
                    AnimatedSize {
                        Calendar {
                            mode: DayPickerMode::Single,
                            selected: DaySelection::Single(Some(date)),
                            default_month: date,
                            disabled: disabled_matchers_of(disabled_before),
                            on_select: pick,
                        }
                    }
                }
            }
        }
    }
}

/// A time field: a quarter hour picked from a list.
#[component]
fn TimeSelectField(id: String, label: &'static str, value: Signal<String>) -> Element {
    let mut value = value;
    let pick = move |next_value: Option<String>| {
        if let Some(next_value) = next_value {
            value.set(next_value);
        }
    };
    let options = time_options();
    let selected = Some(value());
    rsx! {
        div { class: "flex min-w-28 flex-col gap-1.5",
            Label { r#for: "{id}", "{label}" }
            Select {
                items: options.clone(),
                value: selected,
                on_value_change: pick,
                SelectTrigger { id: id.clone(), class: "tabular-nums",
                    SelectValue { placeholder: "Pick a time" }
                }
                SelectContent {
                    for option in options {
                        SelectItem {
                            key: "{option.value}",
                            value: option.value.clone(),
                            class: "tabular-nums",
                            "{option.label}"
                        }
                    }
                }
            }
        }
    }
}

/// A label that swaps with a blur and a shrink as it changes.
#[component]
fn SwappingLabel(label: String) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let swap = use_swap(&label, |label: &String| label.clone());
    let rows = swap.rows();
    rsx! {
        span { class: "relative inline-flex",
            for row in rows {
                SwapRow {
                    key: "{row.key}",
                    presence: row.presence,
                    motion: variants,
                    text: row.key.clone(),
                }
            }
        }
    }
}

/// One value of a swapping label, entering and leaving its place.
#[component]
fn SwapRow(presence: PresenceRow, motion: PresenceMotion, text: String) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

fn swatch_style_of(color: EventColor) -> String {
    let token = color.token();
    format!("--swatch:var(--{token})")
}

fn swatch_of(option: &EventColorOption) -> Element {
    let token = option.value.token();
    let style = swatch_style_of(option.value);
    rsx! {
        RadioGroupItem {
            key: "{token}",
            value: token,
            aria_label: option.label,
            class: COLOR_SWATCH,
            style,
        }
    }
}

/// The colours to pick from, with the name of the picked one beside the legend.
#[component]
fn ColorField(
    color: Signal<EventColor>,
    options: &'static [EventColorOption],
    legend: &'static str,
) -> Element {
    let mut color = color;
    let pick_color = move |value: String| {
        if let Some(picked) = EventColor::from_token(&value) {
            color.set(picked);
        }
    };
    let picked_label = label_of_color(color(), options);
    let value = color().token().to_string();
    rsx! {
        fieldset {
            legend { class: "text-foreground mb-3 flex items-baseline gap-2 text-[13px] leading-none font-medium",
                "{legend}"
                span {
                    aria_hidden: "true",
                    class: "text-muted-foreground font-normal",
                    SwappingLabel { label: picked_label }
                }
            }
            RadioGroup {
                class: "flex flex-wrap gap-1.5",
                value,
                on_value_change: pick_color,
                for option in options.iter() {
                    {swatch_of(option)}
                }
            }
        }
    }
}

/// The values the form starts from, read from the event it opens.
#[derive(Clone)]
struct FormStart {
    title: String,
    description: String,
    start_date: CalendarDate,
    end_date: CalendarDate,
    start_time: String,
    end_time: String,
    all_day: bool,
    location: String,
    color: EventColor,
    is_existing: bool,
    subtitle: String,
    id: String,
}

fn form_start_of(event: &CalendarEvent) -> FormStart {
    FormStart {
        title: event.title.clone(),
        description: event.description.clone(),
        start_date: day_of(event.start),
        end_date: day_of(event.end),
        start_time: time_for_input(event.start),
        end_time: time_for_input(event.end),
        all_day: event.all_day,
        location: event.location.clone(),
        color: event.color,
        is_existing: !event.id.is_empty(),
        subtitle: when_label_of(event),
        id: event.id.clone(),
    }
}

/// The start and end the form describes, or the message that says why it cannot be saved.
fn times_of(
    start_date: CalendarDate,
    end_date: CalendarDate,
    start_time: &str,
    end_time: &str,
    all_day: bool,
) -> Result<(Moment, Moment), String> {
    if all_day {
        let start = at_time(start_date, 0, 0);
        let end = end_of(end_date);
        return Ok((start, end));
    }
    let (start_hours, start_minutes) = hours_and_minutes_of(start_time);
    let (end_hours, end_minutes) = hours_and_minutes_of(end_time);
    let start_is_outside = is_hour_outside_day(start_hours);
    let end_is_outside = is_hour_outside_day(end_hours);
    if start_is_outside || end_is_outside {
        return Err(format!(
            "Pick times between {START_HOUR}:00 and {END_HOUR}:00."
        ));
    }
    let start = at_time(start_date, start_hours, start_minutes);
    let end = at_time(end_date, end_hours, end_minutes);
    Ok((start, end))
}

fn title_or_untitled(title: String) -> String {
    if title.trim().is_empty() {
        return UNTITLED.to_string();
    }
    title
}

/// The form of the dialog, started from the event it was opened for.
#[component]
fn EventForm(
    editor: EventEditor,
    event: CalendarEvent,
    color_options: &'static [EventColorOption],
    color_legend: &'static str,
) -> Element {
    let id = use_id();
    let start = use_hook(|| form_start_of(&event));
    let mut title = use_signal(|| start.title.clone());
    let mut description = use_signal(|| start.description.clone());
    let mut start_date = use_signal(|| start.start_date);
    let mut end_date = use_signal(|| start.end_date);
    let start_time = use_signal(|| start.start_time.clone());
    let end_time = use_signal(|| start.end_time.clone());
    let mut all_day = use_signal(|| start.all_day);
    let mut location = use_signal(|| start.location.clone());
    let color = use_signal(|| start.color);
    let mut has_error = use_signal(|| false);
    let mut error_text = use_signal(String::new);
    let is_existing = start.is_existing;
    let event_id = start.id.clone();
    let has_times = !all_day();
    let error_presence = use_presence(has_error(), ERROR_FADE);
    let mut show_error = move |message: String| {
        error_text.set(message);
        has_error.set(true);
    };
    let pick_start_date = move |date: CalendarDate| {
        start_date.set(date);
        if *end_date.peek() < date {
            end_date.set(date);
        }
        has_error.set(false);
    };
    let pick_end_date = move |date: CalendarDate| {
        end_date.set(date);
        has_error.set(false);
    };
    let saved_id = event_id.clone();
    let handle_save = move |submit: FormEvent| {
        submit.prevent_default();
        let times = times_of(
            start_date(),
            end_date(),
            &start_time(),
            &end_time(),
            all_day(),
        );
        let (start, end) = match times {
            Ok(times) => times,
            Err(message) => {
                show_error(message);
                return;
            }
        };
        if end < start {
            show_error("The end is before the start. Pick a later end.".to_string());
            return;
        }
        let saved = CalendarEvent {
            id: saved_id.clone(),
            title: title_or_untitled(title()),
            description: description(),
            start,
            end,
            all_day: all_day(),
            color: color(),
            location: location(),
        };
        editor.save(saved);
    };
    let delete = move |_: MouseEvent| editor.remove(&event_id);
    let cancel = move |_: MouseEvent| editor.close();
    let subtitle = start.subtitle.clone();
    rsx! {
        form {
            class: "flex flex-col gap-4",
            onsubmit: handle_save,
            novalidate: true,
            DialogHeader {
                DialogTitle { {title_of(is_existing)} }
                DialogDescription { "{subtitle}" }
            }
            if error_presence.is_mounted() {
                p {
                    role: "alert",
                    class: "bg-destructive/10 text-destructive-ink rounded-md px-3 py-2 text-[13px]",
                    style: error_presence.style(),
                    "data-ndekoui-presence": error_presence.mark(),
                    onmounted: move |event| error_presence.on_mounted(event),
                    "{error_text}"
                }
            }
            div { class: "grid gap-4",
                div { class: "flex flex-col gap-1.5",
                    Label { r#for: "{id}-title", "Title" }
                    Input {
                        id: "{id}-title",
                        value: title(),
                        placeholder: UNTITLED,
                        on_value_change: move |value: String| title.set(value),
                    }
                }
                div { class: "flex gap-4",
                    DatePickerField {
                        id: "{id}-start-date",
                        label: "Start date",
                        date: start_date(),
                        on_pick: pick_start_date,
                    }
                    if has_times {
                        TimeSelectField {
                            id: "{id}-start-time",
                            label: "Start time",
                            value: start_time,
                        }
                    }
                }
                div { class: "flex gap-4",
                    DatePickerField {
                        id: "{id}-end-date",
                        label: "End date",
                        date: end_date(),
                        disabled_before: start_date(),
                        on_pick: pick_end_date,
                    }
                    if has_times {
                        TimeSelectField {
                            id: "{id}-end-time",
                            label: "End time",
                            value: end_time,
                        }
                    }
                }
                div { class: "flex items-center gap-2",
                    Checkbox {
                        id: "{id}-all-day",
                        checked: all_day(),
                        on_checked_change: move |checked: bool| all_day.set(checked),
                    }
                    Label { r#for: "{id}-all-day", "All day" }
                }
                div { class: "flex flex-col gap-1.5",
                    Label { r#for: "{id}-location", "Location" }
                    Input {
                        id: "{id}-location",
                        value: location(),
                        on_value_change: move |value: String| location.set(value),
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    Label { r#for: "{id}-description", "Description" }
                    Textarea {
                        id: "{id}-description",
                        value: description(),
                        on_value_change: move |value: String| description.set(value),
                        rows: 3,
                    }
                }
                ColorField { color, options: color_options, legend: color_legend }
            }
            DialogFooter { class: "flex-row sm:justify-between",
                if is_existing {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Icon,
                        onclick: delete,
                        aria_label: "Delete event",
                        TrashIcon {}
                    }
                }
                div { class: "flex flex-1 justify-end gap-2",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        onclick: cancel,
                        "Cancel"
                    }
                    Button { r#type: "submit", {save_label_of(is_existing)} }
                }
            }
        }
    }
}

/// The dialog that reads and edits the event the editor opened.
#[component]
pub fn EventDialog(
    editor: EventEditor,
    /// Named colours to pick from, such as the calendars of an app.
    #[props(default = EVENT_COLORS)]
    color_options: &'static [EventColorOption],
    #[props(default = "Colour")] color_legend: &'static str,
) -> Element {
    let handle_open_change = move |open: bool| {
        if !open {
            editor.close();
        }
    };
    let is_open = editor.is_open;
    let session = editor.session;
    let shown_event = editor.event;
    let event = shown_event();
    rsx! {
        Dialog { open: is_open(), on_open_change: handle_open_change,
            DialogContent { class: "sm:max-w-md",
                if let Some(event) = event {
                    EventForm {
                        key: "{session}",
                        editor,
                        event,
                        color_options,
                        color_legend,
                    }
                }
            }
        }
    }
}
