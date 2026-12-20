use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::date::CalendarDate;
use ndekoui_dioxus::day_picker::{DayPickerMode, DaySelection, Matcher};
use ndekoui_dioxus::icons::CalendarIcon;
use ndekoui_dioxus::use_id;

use self::parts::animated_calendar::AnimatedCalendar;
use self::parts::clock::clock_today;
use self::parts::today::use_today;
use self::parts::typed_date::{TypedDate, describe_typed_date, weekday_date_of};
use self::parts::use_typed_date::{
    DayLimits, TypedDatePicker, TypedDatePreview, UNREADABLE_MESSAGE, blocked_reason_of,
    use_typed_date,
};
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::use_kept_height::use_kept_height;
use crate::components::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::input::Input;
use crate::components::label::Label;
use crate::components::live_region::LiveRegion;
use crate::components::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

const REST_TEXT: &str = "next fri 3pm";

const LATEST_DAYS_AHEAD: i64 = 90;

const SUNDAY: u32 = 0;

const MONDAY: u32 = 1;

const CALENDAR_TRIGGER: &str =
    "text-muted-foreground hover:text-foreground absolute end-0.5 top-0.5 size-7";

const TIME_HINT: &str = "Try “next fri 3pm” or “in 3 days”";

const DAY_HINT: &str = "Try “next fri”, “in 3 days” or “14 nov”";

/// A day the buttons under the field pick in one press.
#[derive(Clone, Copy, PartialEq, Eq)]
enum QuickPickId {
    Today,
    Tomorrow,
    Monday,
}

struct QuickPickLabel {
    id: QuickPickId,
    label: &'static str,
}

const QUICK_PICK_LABELS: [QuickPickLabel; 3] = [
    QuickPickLabel {
        id: QuickPickId::Today,
        label: "Today",
    },
    QuickPickLabel {
        id: QuickPickId::Tomorrow,
        label: "Tomorrow",
    },
    QuickPickLabel {
        id: QuickPickId::Monday,
        label: "Next Monday",
    },
];

/// What the line under the field says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Error,
    Preview,
    Stale,
    Hint,
}

struct Line {
    kind: LineKind,
    text: String,
}

fn line_tone_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Error => "text-destructive-ink",
        LineKind::Preview => "text-foreground",
        LineKind::Stale => "text-muted-foreground",
        LineKind::Hint => "text-muted-foreground",
    }
}

/// The Monday after today, a week on when today is a Monday.
fn next_monday(today: CalendarDate) -> CalendarDate {
    weekday_date_of(today, MONDAY, true)
}

fn quick_date_of(id: QuickPickId, today: Option<CalendarDate>) -> Option<CalendarDate> {
    let today = today?;
    let date = match id {
        QuickPickId::Today => today,
        QuickPickId::Tomorrow => today.add_days(1),
        QuickPickId::Monday => next_monday(today),
    };
    Some(date)
}

fn is_date_blocked(date: Option<CalendarDate>, limits: &DayLimits) -> bool {
    let Some(date) = date else {
        return true;
    };
    let reason = blocked_reason_of(date, limits);
    reason.is_some()
}

/// The days the calendar cannot pick.
fn disabled_matchers_of(limits: &DayLimits) -> Vec<Matcher> {
    let mut matchers = Vec::new();
    if let Some(min) = limits.min {
        matchers.push(Matcher::Before(min));
    }
    if let Some(max) = limits.max {
        matchers.push(Matcher::After(max));
    }
    let has_closed_weekdays = !limits.disabled_weekdays.is_empty();
    if has_closed_weekdays {
        let weekdays = limits.disabled_weekdays.clone();
        matchers.push(Matcher::DaysOfWeek(weekdays));
    }
    matchers
}

fn line_of(error: Option<String>, preview: Option<TypedDatePreview>, hint: &str) -> Line {
    if let Some(text) = error {
        return Line {
            kind: LineKind::Error,
            text,
        };
    }
    let Some(preview) = preview else {
        return Line {
            kind: LineKind::Hint,
            text: hint.to_string(),
        };
    };
    if preview.is_stale {
        return Line {
            kind: LineKind::Stale,
            text: preview.text,
        };
    }
    Line {
        kind: LineKind::Preview,
        text: preview.text,
    }
}

fn hint_of(with_time: bool) -> &'static str {
    if with_time {
        return TIME_HINT;
    }
    DAY_HINT
}

fn invalid_text_of(has_error: bool) -> &'static str {
    if has_error {
        return "true";
    }
    "false"
}

/// From today to 90 days on, Sundays closed; none until today is known.
fn limits_of(today: Option<CalendarDate>) -> DayLimits {
    let Some(today) = today else {
        return DayLimits::default();
    };
    let latest = today.add_days(LATEST_DAYS_AHEAD);
    DayLimits {
        min: Some(today),
        max: Some(latest),
        disabled_weekdays: vec![SUNDAY],
    }
}

fn typing() -> TypingOptions {
    TypingOptions {
        start_after: 500.0,
        character_ms: 70.0,
    }
}

/// Tells screen readers the date the field now holds.
fn announce_set(
    mut announcement: Signal<String>,
    label: &str,
    value: TypedDate,
    today: Signal<Option<CalendarDate>>,
) {
    let Some(known_today) = *today.peek() else {
        return;
    };
    let spoken = describe_typed_date(value, known_today);
    let message = format!("{label} set to {spoken}");
    announcement.set(message);
}

/// Commits the text a person typed, and says what came of it.
fn commit_from_person(
    picker: TypedDatePicker,
    mut announcement: Signal<String>,
    label: &str,
    today: Signal<Option<CalendarDate>>,
) {
    let error = picker.error();
    let committed = picker.commit();
    if let Some(value) = committed {
        announce_set(announcement, label, value, today);
        return;
    }
    let text = picker.text.peek().clone();
    let trimmed = text.trim();
    let has_text = !trimmed.is_empty();
    if has_text {
        let message = error.unwrap_or_else(|| UNREADABLE_MESSAGE.to_string());
        announcement.set(message);
    }
}

/// Picks a day a person chose, and says so when it is allowed.
fn pick_from_person(
    picker: TypedDatePicker,
    announcement: Signal<String>,
    label: &str,
    today: Signal<Option<CalendarDate>>,
    date: CalendarDate,
) {
    let picked = picker.pick_day(date);
    if let Some(value) = picked {
        announce_set(announcement, label, value, today);
    }
}

/// A field that reads a typed date, with a calendar, a line that says what
/// it reads as and three quick picks.
#[component]
fn TypedDateField(
    label: &'static str,
    picker: TypedDatePicker,
    today: Signal<Option<CalendarDate>>,
    limits: Memo<DayLimits>,
    with_time: bool,
    pressed_pick: Option<QuickPickId>,
) -> Element {
    let id = use_id();
    let line_id = format!("{id}-line");
    let mut is_calendar_open = use_signal(|| false);
    let announcement = use_signal(String::new);
    let calendar_today = use_hook(clock_today);
    let hint = hint_of(with_time);
    let error = picker.error();
    let has_error = error.is_some();
    let invalid_text = invalid_text_of(has_error);
    let preview = picker.preview();
    let line = line_of(error, preview, hint);
    let line_tone = line_tone_of(line.kind);
    let known_today = today();
    let current_limits = limits();
    let matchers = disabled_matchers_of(&current_limits);
    let value = (picker.value)();
    let selected_date = value.map(|value| value.date);
    let selected = DaySelection::Single(selected_date);
    let calendar_month = selected_date.or(known_today);
    let text = (picker.text)();
    let button_classes = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let calendar_trigger = cn(&[&button_classes, CALENDAR_TRIGGER]);
    let change_open = move |(open, _reason): (bool, OpenChangeReason)| is_calendar_open.set(open);
    let select_in_calendar = move |selection: DaySelection| {
        let DaySelection::Single(Some(date)) = selection else {
            return;
        };
        pick_from_person(picker, announcement, label, today, date);
        is_calendar_open.set(false);
    };
    let commit_on_enter = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        if !is_enter {
            return;
        }
        event.prevent_default();
        commit_from_person(picker, announcement, label, today);
    };
    let picks = QUICK_PICK_LABELS.iter().map(|pick| {
        let pick_id = pick.id;
        let pick_label = pick.label;
        let date = quick_date_of(pick_id, known_today);
        let is_blocked = is_date_blocked(date, &current_limits);
        let is_pressed = pressed_pick == Some(pick_id);
        let pressed_class = pressed_quiet_of(is_pressed);
        let pick_quick = move |_: MouseEvent| {
            let clicked_today = *today.peek();
            let date = quick_date_of(pick_id, clicked_today);
            let Some(date) = date else {
                return;
            };
            pick_from_person(picker, announcement, label, today, date);
        };
        rsx! {
            Button {
                key: "{pick_label}",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                disabled: is_blocked,
                onclick: pick_quick,
                class: pressed_class,
                "{pick_label}"
            }
        }
    });

    rsx! {
        div { class: "flex w-full flex-col gap-2",
            Label { r#for: "{id}", "{label}" }
            div { class: "relative",
                Input {
                    id: id.clone(),
                    value: text,
                    on_value_change: move |next: String| picker.change_text(next),
                    onkeydown: commit_on_enter,
                    onblur: move |_| commit_from_person(picker, announcement, label, today),
                    placeholder: "Type a date",
                    autocomplete: "off",
                    "spellcheck": "false",
                    aria_invalid: invalid_text,
                    aria_describedby: line_id.clone(),
                    class: "pe-10",
                }
                Popover { open: is_calendar_open(), on_open_change: change_open,
                    PopoverTrigger {
                        class: calendar_trigger,
                        aria_label: "Open the calendar",
                        CalendarIcon { class: "size-4" }
                    }
                    PopoverContent { class: "w-auto p-2", align: Align::End,
                        AnimatedCalendar {
                            today: calendar_today,
                            mode: DayPickerMode::Single,
                            selected,
                            on_select: select_in_calendar,
                            default_month: calendar_month,
                            disabled: matchers,
                        }
                    }
                }
            }
            div { id: line_id, class: "flex min-h-5 items-center text-xs",
                WordRoll { text: line.text, class: line_tone }
            }
            div { class: "flex flex-wrap gap-1.5", {picks} }
            LiveRegion { message: announcement() }
        }
    }
}

/// A due date typed in words, read as it is typed, with a calendar and
/// quick picks: from today to 90 days on, Sundays closed.
#[component]
pub fn CalendarDatePicker29() -> Element {
    let today = use_today();
    let (pressed, press) = use_press::<QuickPickId>();
    let limits = use_memo(move || {
        let known_today = today();
        limits_of(known_today)
    });
    let picker = use_typed_date(today, limits, true, REST_TEXT);
    let pick_next_monday = move || {
        let Some(known_today) = *today.peek() else {
            return;
        };
        let monday = next_monday(known_today);
        picker.pick_day(monday);
    };
    let clear_text = move || picker.change_text(String::new());
    let commit = move || {
        picker.commit();
    };
    let write_text = move |next: String| picker.change_text(next);
    let lead = PRESS_LEAD_MS as f64;
    let mut steps = vec![AutoplayStep::new(2400.0, clear_text)];
    steps.extend(typing_steps("in 3 days", write_text, typing()));
    steps.extend([
        AutoplayStep::new(1000.0, commit),
        AutoplayStep::new(1800.0, move || press.call(QuickPickId::Monday)),
        AutoplayStep::new(lead, pick_next_monday),
        AutoplayStep::new(1800.0, clear_text),
    ]);
    steps.extend(typing_steps("someday", write_text, typing()));
    steps.extend([
        AutoplayStep::new(1000.0, commit),
        AutoplayStep::new(1800.0, clear_text),
    ]);
    steps.extend(typing_steps(REST_TEXT, write_text, typing()));
    let options = AutoplayOptions::new()
        .loop_after(3200.0)
        .on_reset(move || picker.reset(REST_TEXT));
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let pressed_pick = pressed();

    rsx! {
        div {
            class: "min-h-[10rem] w-full max-w-xs",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            TypedDateField {
                label: "Due date",
                picker,
                today,
                limits,
                with_time: true,
                pressed_pick,
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
