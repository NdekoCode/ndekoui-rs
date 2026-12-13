//! One layer for reading and changing an event. A click on an event opens
//! it here, ready to edit; a click on an empty slot opens it as a new event
//! at that time.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::date::CalendarDate;
use ndekoui_leptos::day_picker::{DayPickerMode, DaySelection, Matcher};
use ndekoui_leptos::icons::{CalendarIcon, TrashIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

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
    #[prop(into)] date: Signal<CalendarDate>,
    #[prop(into, optional)] disabled_before: Signal<Option<CalendarDate>>,
    #[prop(into)] on_pick: Callback<CalendarDate>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let trigger_label = move || long_date(start_of(date.get()));
    let pick = move |selection: DaySelection| {
        let Some(picked) = picked_day_of(selection) else {
            return;
        };
        on_pick.run(picked);
        is_open.set(false);
    };
    let label_for = id.clone();
    view! {
        <div class="flex flex-1 flex-col gap-1.5">
            <Label attr:r#for=label_for>{label}</Label>
            <Popover
                open=is_open
                on_open_change=move |(open, _reason): (bool, OpenChangeReason)| is_open.set(open)
            >
                <PopoverTrigger id=id class=date_trigger_class()>
                    <span class="truncate">{trigger_label}</span>
                    <CalendarIcon class="text-muted-foreground size-4 shrink-0" />
                </PopoverTrigger>
                <PopoverContent class="w-auto p-2" align=Align::Start>
                    <AnimatedSize>
                        <Calendar
                            mode=DayPickerMode::Single
                            selected=Signal::derive(move || DaySelection::Single(Some(date.get())))
                            default_month=date.get_untracked()
                            disabled=Signal::derive(move || disabled_matchers_of(disabled_before.get()))
                            on_select=pick
                        />
                    </AnimatedSize>
                </PopoverContent>
            </Popover>
        </div>
    }
    .into_any()
}

/// A time field: a quarter hour picked from a list.
#[component]
fn TimeSelectField(id: String, label: &'static str, value: RwSignal<String>) -> impl IntoView {
    let pick = move |next_value: Option<String>| {
        if let Some(next_value) = next_value {
            value.set(next_value);
        }
    };
    let label_for = id.clone();
    let selected = Signal::derive(move || Some(value.get()));
    let options = time_options();
    let items = StoredValue::new(options.clone());
    view! {
        <div class="flex min-w-28 flex-col gap-1.5">
            <Label attr:r#for=label_for>{label}</Label>
            <Select items=options value=selected on_value_change=pick>
                <SelectTrigger id=id.clone() class="tabular-nums">
                    <SelectValue placeholder="Pick a time" />
                </SelectTrigger>
                <SelectContent>
                    {move || {
                        items
                            .get_value()
                            .into_iter()
                            .map(|option| {
                                view! {
                                    <SelectItem value=option.value.clone() class="tabular-nums">
                                        {option.label.clone()}
                                    </SelectItem>
                                }
                            })
                            .collect_view()
                    }}
                </SelectContent>
            </Select>
        </div>
    }
    .into_any()
}

/// A label that swaps with a blur and a shrink as it changes.
#[component]
fn SwappingLabel(#[prop(into)] label: Signal<String>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let swap = use_swap(label, |label: &String| label.clone());
    view! {
        <span class="relative inline-flex">
            <For each=move || swap.rows() key=|row| row.key.clone() let:row>
                <SwapRow presence=row.presence motion=variants text=row.key />
            </For>
        </span>
    }
}

/// One value of a swapping label, entering and leaving its place.
#[component]
fn SwapRow(presence: PresenceRow, motion: Signal<PresenceMotion>, text: String) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {text}
        </span>
    }
}

/// The colours to pick from, with the name of the picked one beside the legend.
#[component]
fn ColorField(
    color: RwSignal<EventColor>,
    options: &'static [EventColorOption],
    legend: &'static str,
) -> impl IntoView {
    let pick_color = move |value: String| {
        if let Some(picked) = EventColor::from_token(&value) {
            color.set(picked);
        }
    };
    let picked_label = Signal::derive(move || label_of_color(color.get(), options));
    let value = Signal::derive(move || color.get().token().to_string());
    // Built lazily, inside the radio group, so each item sees the group.
    let swatches = move || {
        options
            .iter()
            .map(|option| {
                let swatch_style = format!("--swatch:var(--{})", option.value.token());
                view! {
                    <RadioGroupItem
                        value=option.value.token()
                        attr:aria-label=option.label
                        class=COLOR_SWATCH
                        attr:style=swatch_style
                    />
                }
            })
            .collect_view()
    };
    view! {
        <fieldset>
            <legend class="text-foreground mb-3 flex items-baseline gap-2 text-[13px] leading-none font-medium">
                {legend}
                <span aria-hidden="true" class="text-muted-foreground font-normal">
                    <SwappingLabel label=picked_label />
                </span>
            </legend>
            <RadioGroup class="flex flex-wrap gap-1.5" value=value on_value_change=pick_color>
                {swatches}
            </RadioGroup>
        </fieldset>
    }
    .into_any()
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
) -> impl IntoView {
    let id = use_id();
    let start = form_start_of(&event);
    let title = RwSignal::new(start.title);
    let description = RwSignal::new(start.description);
    let start_date = RwSignal::new(start.start_date);
    let end_date = RwSignal::new(start.end_date);
    let start_time = RwSignal::new(start.start_time);
    let end_time = RwSignal::new(start.end_time);
    let all_day = RwSignal::new(start.all_day);
    let location = RwSignal::new(start.location);
    let color = RwSignal::new(start.color);
    let has_error = RwSignal::new(false);
    let error_text = RwSignal::new(String::new());
    let is_existing = start.is_existing;
    let event_id = StoredValue::new(start.id);
    let has_times = move || !all_day.get();
    let error_presence = use_presence(has_error, Signal::stored(ERROR_FADE));
    let show_error = move |message: String| {
        error_text.set(message);
        has_error.set(true);
    };
    let pick_start_date = move |date: CalendarDate| {
        start_date.set(date);
        if end_date.get_untracked() < date {
            end_date.set(date);
        }
        has_error.set(false);
    };
    let pick_end_date = move |date: CalendarDate| {
        end_date.set(date);
        has_error.set(false);
    };
    let handle_save = move |submit: ev::SubmitEvent| {
        submit.prevent_default();
        let times = times_of(
            start_date.get_untracked(),
            end_date.get_untracked(),
            &start_time.get_untracked(),
            &end_time.get_untracked(),
            all_day.get_untracked(),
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
            id: event_id.get_value(),
            title: title_or_untitled(title.get_untracked()),
            description: description.get_untracked(),
            start,
            end,
            all_day: all_day.get_untracked(),
            color: color.get_untracked(),
            location: location.get_untracked(),
        };
        editor.save(saved);
    };
    let delete = move |_: ev::MouseEvent| editor.remove(&event_id.get_value());
    let cancel = move |_: ev::MouseEvent| editor.close();
    let title_id = format!("{id}-title");
    let start_date_id = format!("{id}-start-date");
    let start_time_id = format!("{id}-start-time");
    let end_date_id = format!("{id}-end-date");
    let end_time_id = format!("{id}-end-time");
    let all_day_id = format!("{id}-all-day");
    let location_id = format!("{id}-location");
    let description_id = format!("{id}-description");
    let start_time_id = StoredValue::new(start_time_id);
    let end_time_id = StoredValue::new(end_time_id);
    let disabled_before = Signal::derive(move || Some(start_date.get()));
    view! {
        <form class="flex flex-col gap-4" on:submit=handle_save novalidate>
            <DialogHeader>
                <DialogTitle>{title_of(is_existing)}</DialogTitle>
                <DialogDescription>{start.subtitle}</DialogDescription>
            </DialogHeader>
            <Show when=move || error_presence.is_mounted()>
                <p
                    role="alert"
                    class="bg-destructive/10 text-destructive-ink rounded-md px-3 py-2 text-[13px]"
                    style=move || error_presence.style()
                    node_ref=error_presence.node()
                >
                    {move || error_text.get()}
                </p>
            </Show>
            <div class="grid gap-4">
                <div class="flex flex-col gap-1.5">
                    <Label attr:r#for=title_id.clone()>"Title"</Label>
                    <Input
                        id=title_id
                        value=title
                        attr:placeholder=UNTITLED
                        on_value_change=move |value: String| title.set(value)
                    />
                </div>
                <div class="flex gap-4">
                    <DatePickerField
                        id=start_date_id
                        label="Start date"
                        date=start_date
                        on_pick=pick_start_date
                    />
                    <Show when=has_times>
                        <TimeSelectField
                            id=start_time_id.get_value()
                            label="Start time"
                            value=start_time
                        />
                    </Show>
                </div>
                <div class="flex gap-4">
                    <DatePickerField
                        id=end_date_id
                        label="End date"
                        date=end_date
                        disabled_before=disabled_before
                        on_pick=pick_end_date
                    />
                    <Show when=has_times>
                        <TimeSelectField
                            id=end_time_id.get_value()
                            label="End time"
                            value=end_time
                        />
                    </Show>
                </div>
                <div class="flex items-center gap-2">
                    <Checkbox
                        id=all_day_id.clone()
                        checked=all_day
                        on_checked_change=move |checked: bool| all_day.set(checked)
                    />
                    <Label attr:r#for=all_day_id>"All day"</Label>
                </div>
                <div class="flex flex-col gap-1.5">
                    <Label attr:r#for=location_id.clone()>"Location"</Label>
                    <Input
                        id=location_id
                        value=location
                        on_value_change=move |value: String| location.set(value)
                    />
                </div>
                <div class="flex flex-col gap-1.5">
                    <Label attr:r#for=description_id.clone()>"Description"</Label>
                    <Textarea
                        attr:id=description_id
                        value=description
                        on_value_change=move |value: String| description.set(value)
                        attr:rows=3
                    />
                </div>
                <ColorField color=color options=color_options legend=color_legend />
            </div>
            <DialogFooter class="flex-row sm:justify-between">
                <Show when=move || is_existing>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Icon
                        on_click=delete
                        attr:aria-label="Delete event"
                    >
                        <TrashIcon />
                    </Button>
                </Show>
                <div class="flex flex-1 justify-end gap-2">
                    <Button r#type="button" variant=ButtonVariant::Outline on_click=cancel>
                        "Cancel"
                    </Button>
                    <Button r#type="submit">{save_label_of(is_existing)}</Button>
                </div>
            </DialogFooter>
        </form>
    }
    .into_any()
}

/// The dialog that reads and edits the event the editor opened.
#[component]
pub fn EventDialog(
    editor: EventEditor,
    /// Named colours to pick from, such as the calendars of an app.
    #[prop(default = EVENT_COLORS)]
    color_options: &'static [EventColorOption],
    #[prop(default = "Colour")] color_legend: &'static str,
) -> impl IntoView {
    let handle_open_change = move |open: bool| {
        if !open {
            editor.close();
        }
    };
    view! {
        <Dialog open=editor.is_open on_open_change=handle_open_change>
            <DialogContent class="sm:max-w-md">
                {move || {
                    editor.session.get();
                    let event = editor.event.get_untracked();
                    event.map(|event| {
                        view! {
                            <EventForm
                                editor=editor
                                event=event
                                color_options=color_options
                                color_legend=color_legend
                            />
                        }
                    })
                }}
            </DialogContent>
        </Dialog>
    }
    .into_any()
}
