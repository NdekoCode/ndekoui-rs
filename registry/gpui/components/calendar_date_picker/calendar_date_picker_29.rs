use gpui::{ClickEvent, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection, Matcher};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::CalendarIcon;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{
    AutoplayOptions, AutoplayStep, TypingOptions, typing_steps, use_autoplay,
};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::label::Label;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTrigger,
};

use super::parts::animated_calendar::AnimatedCalendar;
use super::parts::clock::clock_today;
use super::parts::today::use_today;
use super::parts::typed_date::{TypedDate, describe_typed_date, weekday_date_of};
use super::parts::use_typed_date::{
    DayLimits, TypedDatePicker, TypedDatePreview, UNREADABLE_MESSAGE, blocked_reason_of,
    use_typed_date,
};

const REST_TEXT: &str = "next fri 3pm";

const LATEST_DAYS_AHEAD: i64 = 90;

const SUNDAY: u32 = 0;

const MONDAY: u32 = 1;

fn calendar_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .right_0p5()
        .top_0p5()
        .size_7()
        .hover(|look| look.text_color(theme().foreground))
}

const TIME_HINT: &str = "Try “next fri 3pm” or “in 3 days”";

const DAY_HINT: &str = "Try “next fri”, “in 3 days” or “14 nov”";

#[derive(Clone, Copy, PartialEq, Eq)]
enum QuickPickId {
    Today,
    Tomorrow,
    Monday,
}

#[derive(Clone)]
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineKind {
    Error,
    Preview,
    Stale,
    Hint,
}

#[derive(Clone)]
struct Line {
    kind: LineKind,
    text: String,
}

fn line_tone_of(kind: LineKind) -> Look {
    match kind {
        LineKind::Error => Look::new().text_color(theme().destructive_ink),
        LineKind::Preview => Look::new().text_color(theme().foreground),
        LineKind::Stale => Look::new().text_color(theme().muted_foreground),
        LineKind::Hint => Look::new().text_color(theme().muted_foreground),
    }
}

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

fn announce_set(
    announcement: Signal<String>,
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

fn commit_from_person(
    picker: TypedDatePicker,
    announcement: Signal<String>,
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

struct TypedDateField {
    key: Key,
    label: &'static str,
    picker: TypedDatePicker,
    today: Signal<Option<CalendarDate>>,
    limits: Memo<DayLimits>,
    with_time: bool,
    pressed_pick: Option<QuickPickId>,
}

component!(TypedDateField);

impl TypedDateField {
    #[track_caller]
    pub fn new(
        picker: TypedDatePicker,
        today: Signal<Option<CalendarDate>>,
        limits: Memo<DayLimits>,
    ) -> Self {
        Self {
            key: Key::here(),
            label: "",
            picker,
            today,
            limits,
            with_time: false,
            pressed_pick: None,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn with_time(mut self, with_time: bool) -> Self {
        self.with_time = with_time;
        self
    }

    pub fn pressed_pick(mut self, pressed_pick: QuickPickId) -> Self {
        self.pressed_pick = Some(pressed_pick);
        self
    }
}

impl RenderOnce for TypedDateField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            picker,
            today,
            limits,
            with_time,
            pressed_pick,
            ..
        } = self;

        let id = use_id(window, cx);
        let is_calendar_open = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let calendar_today = use_hook(window, cx, clock_today);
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
        let button_looks = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
        let calendar_trigger = cn([button_looks, calendar_trigger_look()]);
        let change_open = {
            let is_calendar_open = is_calendar_open.clone();
            move |(open, _reason): (bool, OpenChangeReason)| is_calendar_open.set(open)
        };
        let select_in_calendar = {
            let announcement = announcement.clone();
            let is_calendar_open = is_calendar_open.clone();
            let label = label;
            let picker = picker.clone();
            let today = today.clone();
            move |selection: DaySelection| {
                let DaySelection::Single(Some(date)) = selection else {
                    return;
                };
                pick_from_person(picker, announcement, label, today, date);
                is_calendar_open.set(false);
            }
        };
        let commit_on_enter = {
            let announcement = announcement.clone();
            let label = label;
            let picker = picker.clone();
            let today = today.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event) == WebKey::Enter;
                if !is_enter {
                    return;
                }
                prevent_default();
                commit_from_person(picker, announcement, label, today);
            }
        };
        let picks = QUICK_PICK_LABELS.iter().map(|pick| {
            let pick_id = pick.id;
            let pick_label = pick.label;
            let date = quick_date_of(pick_id, known_today);
            let is_blocked = is_date_blocked(date, &current_limits);
            let is_pressed = pressed_pick == Some(pick_id);
            let pressed_look = pressed_quiet_of(is_pressed);
            let pick_quick = {
                let announcement = announcement.clone();
                let label = label;
                let picker = picker.clone();
                let today = today.clone();
                move |_: ClickEvent| {
                    let clicked_today = *today.peek();
                    let date = quick_date_of(pick_id, clicked_today);
                    let Some(date) = date else {
                        return;
                    };
                    pick_from_person(picker, announcement, label, today, date);
                }
            };
            Button::new()
                .key(pick_label)
                .look(pressed_look)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .disabled(is_blocked)
                .on_click(pick_quick)
                .child(pick_label)
                .into_any_element()
        });

        div()
            .look(Look::new().flex().w_full().flex_col().gap_2())
            .child(Label::new().r#for(id.clone()).child(label))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_10())
                            .id(id.clone())
                            .value(text)
                            .on_value_change({
                                let picker = picker.clone();
                                move |next: String| picker.change_text(next)
                            })
                            .on_key_down(commit_on_enter)
                            .on_blur({
                                let announcement = announcement.clone();
                                move |_| commit_from_person(picker, announcement, label, today)
                            })
                            .placeholder("Type a date")
                            .aria_invalid(invalid_text == "true"),
                    )
                    .child(
                        Popover::new()
                            .open(is_calendar_open())
                            .on_open_change(change_open)
                            .child(
                                PopoverTrigger::new()
                                    .look(calendar_trigger)
                                    .aria_label("Open the calendar")
                                    .child(CalendarIcon::new().look(Look::new().size_4())),
                            )
                            .child(
                                PopoverContent::new()
                                    .look(Look::new().w_auto().p_2())
                                    .align(Align::End)
                                    .child(
                                        AnimatedCalendar::new(calendar_today)
                                            .mode(DayPickerMode::Single)
                                            .selected(selected)
                                            .on_select(select_in_calendar)
                                            .when_some(calendar_month, |parent, default_month| {
                                                parent.default_month(default_month)
                                            })
                                            .disabled(matchers),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_5()
                            .items_center()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(WordRoll::new().look(line_tone).text(line.text.clone())),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .children(picks),
            )
            .child(LiveRegion::new().message(announcement()))
    }
}

pub struct CalendarDatePicker29 {
    key: Key,
}

component!(CalendarDatePicker29);
ndekoui_gpui::default_new!(CalendarDatePicker29);

#[allow(dead_code)]
impl CalendarDatePicker29 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CalendarDatePicker29 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let today = use_today(window, cx);
        let (pressed, press) = use_press::<QuickPickId>(window, cx);
        let limits = use_memo(window, cx, {
            let today = today.clone();
            move || {
                let known_today = today();
                limits_of(known_today)
            }
        });
        let picker = use_typed_date(window, cx, today, limits, true, REST_TEXT);
        let pick_next_monday = {
            let picker = picker.clone();
            let today = today.clone();
            move || {
                let Some(known_today) = *today.peek() else {
                    return;
                };
                let monday = next_monday(known_today);
                picker.pick_day(monday);
            }
        };
        let clear_text = {
            let picker = picker.clone();
            move || picker.change_text(String::new())
        };
        let commit = {
            let picker = picker.clone();
            move || {
                picker.commit();
            }
        };
        let write_text = {
            let picker = picker.clone();
            move |next: String| picker.change_text(next)
        };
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
        let options = AutoplayOptions::new().loop_after(3200.0).on_reset({
            let picker = picker.clone();
            move || picker.reset(REST_TEXT)
        });
        let autoplay = use_autoplay(window, cx, steps, options);
        let kept = use_kept_height(window, cx);
        let pressed_pick = pressed();

        div()
            .look(cn([
                Look::new().min_h_40().w_full().max_w_80(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                TypedDateField::new(picker, today, limits)
                    .label("Due date")
                    .with_time(true)
                    .when_some(pressed_pick, |parent, pressed_pick| {
                        parent.pressed_pick(pressed_pick)
                    }),
            )
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
