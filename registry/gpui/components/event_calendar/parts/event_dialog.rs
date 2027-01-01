use gpui::{ClickEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::date::CalendarDate;
use ndekoui_gpui::day_picker::{DayPickerMode, DaySelection, Matcher};
use ndekoui_gpui::icons::{CalendarIcon, TrashIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::lib::recipes::{ControlSize, control_recipe};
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

fn date_trigger_tail_look() -> Look {
    Look::new()
        .group("group")
        .flex()
        .cursor_pointer()
        .items_center()
        .justify_between()
        .gap_2()
        .text_left()
        .when_data("popup-open", |look| {
            look.border_color(theme().foreground.opacity(0.3))
        })
}

fn color_swatch_look() -> Look {
    Look::new()
        .size_6()
        .using(|look, vars| {
            look.bg(vars.color("swatch"))
                .ring_color(vars.color("swatch"))
        })
        .shadow_none()
        .when_data("checked", |look| {
            look.using(|look, vars| {
                look.bg(vars.color("swatch"))
                    .ring_color(vars.color("swatch"))
            })
        })
        .dark(|look| {
            look.using(|look, vars| {
                look.bg(vars.color("swatch"))
                    .ring_color(vars.color("swatch"))
            })
            .when_data("checked", |look| {
                look.using(|look, vars| {
                    look.bg(vars.color("swatch"))
                        .ring_color(vars.color("swatch"))
                })
            })
        })
}

const UNTITLED: &str = "Untitled event";

const QUARTER_MINUTES: i64 = 15;

fn date_trigger_look() -> Look {
    cn([
        control_recipe(),
        ControlSize::Default.look(),
        date_trigger_tail_look(),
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

struct DatePickerField {
    key: Key,
    id: String,
    label: &'static str,
    date: CalendarDate,
    disabled_before: Option<CalendarDate>,
    on_pick: EventHandler<CalendarDate>,
}

component!(DatePickerField);

impl DatePickerField {
    #[track_caller]
    pub fn new(date: CalendarDate) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            label: "",
            date,
            disabled_before: None,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn disabled_before(mut self, disabled_before: CalendarDate) -> Self {
        self.disabled_before = Some(disabled_before);
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(CalendarDate) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for DatePickerField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label,
            date,
            disabled_before,
            on_pick,
            ..
        } = self;

        let is_open = use_signal(window, cx, || false);
        let trigger_label = long_date(start_of(date));
        let pick = {
            let is_open = is_open.clone();
            move |selection: DaySelection| {
                let Some(picked) = picked_day_of(selection) else {
                    return;
                };
                on_pick.call(picked);
                is_open.set(false);
            }
        };
        div()
            .look(Look::new().flex().flex_1().flex_col().gap_1p5())
            .child(Label::new().r#for(id.clone()).child(label))
            .child(
                Popover::new()
                    .open(is_open())
                    .on_open_change(move |(open, _reason): (bool, OpenChangeReason)| {
                        is_open.set(open)
                    })
                    .child(
                        PopoverTrigger::new()
                            .look(date_trigger_look())
                            .id(id.clone())
                            .child(div().look(Look::new().truncate()).child(trigger_label))
                            .child(
                                CalendarIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            ),
                    )
                    .child(
                        PopoverContent::new()
                            .look(Look::new().w_auto().p_2())
                            .align(Align::Start)
                            .child(
                                AnimatedSize::new().child(
                                    Calendar::new()
                                        .mode(DayPickerMode::Single)
                                        .selected(DaySelection::Single(Some(date)))
                                        .default_month(date)
                                        .disabled(disabled_matchers_of(disabled_before))
                                        .on_select(pick),
                                ),
                            ),
                    ),
            )
    }
}

struct TimeSelectField {
    key: Key,
    id: String,
    label: &'static str,
    value: Signal<String>,
}

component!(TimeSelectField);

impl TimeSelectField {
    #[track_caller]
    pub fn new(value: Signal<String>) -> Self {
        Self {
            key: Key::here(),
            id: String::new(),
            label: "",
            value,
        }
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for TimeSelectField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            id, label, value, ..
        } = self;

        let value = value;
        let pick = {
            let value = value.clone();
            move |next_value: Option<String>| {
                if let Some(next_value) = next_value {
                    value.set(next_value);
                }
            }
        };
        let options = time_options();
        let selected = Some(value());
        div()
            .look(Look::new().flex().min_w(rems(7.0)).flex_col().gap_1p5())
            .child(Label::new().r#for(id.clone()).child(label))
            .child(
                Select::new()
                    .items(options.clone())
                    .value(selected)
                    .on_value_change(pick)
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().tabular())
                            .id(id.clone())
                            .child(SelectValue::new().placeholder("Pick a time")),
                    )
                    .child(
                        SelectContent::new().children(options.into_iter().map(|option| {
                            SelectItem::new()
                                .key(option.value.clone())
                                .look(Look::new().tabular())
                                .value(option.value.clone())
                                .child(option.label.clone())
                        })),
                    ),
            )
    }
}

struct SwappingLabel {
    key: Key,
    label: String,
}

component!(SwappingLabel);

impl SwappingLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for SwappingLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { label, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let swap = use_swap(window, cx, &label, |label: &String| label.clone());
        let rows = swap.rows();
        div()
            .look(Look::new().relative().flex())
            .children(rows.into_iter().map(|row| {
                SwapRow::new(row.presence, variants)
                    .key(row.key.clone())
                    .text(row.key.clone())
            }))
    }
}

struct SwapRow {
    key: Key,
    presence: PresenceRow,
    motion: PresenceMotion,
    text: String,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            motion,
            text: String::new(),
        }
    }

    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            motion,
            text,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(text).carried(presence)
    }
}

fn swatch_style_of(color: EventColor) -> Look {
    let token = color.token();
    Look::new().var("swatch", css_color(token))
}

fn swatch_of(option: &EventColorOption) -> AnyElement {
    let token = option.value.token();
    let style = swatch_style_of(option.value);
    RadioGroupItem::new()
        .key(token)
        .look(cn([color_swatch_look(), style]))
        .value(token)
        .aria_label(option.label)
        .into_any_element()
}

struct ColorField {
    key: Key,
    color: Signal<EventColor>,
    options: &'static [EventColorOption],
    legend: &'static str,
}

component!(ColorField);

impl ColorField {
    #[track_caller]
    pub fn new(color: Signal<EventColor>, options: &'static [EventColorOption]) -> Self {
        Self {
            key: Key::here(),
            color,
            options,
            legend: "",
        }
    }

    pub fn legend(mut self, legend: &'static str) -> Self {
        self.legend = legend;
        self
    }
}

impl RenderOnce for ColorField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            color,
            options,
            legend,
            ..
        } = self;

        let color = color;
        let pick_color = {
            let color = color.clone();
            move |value: String| {
                if let Some(picked) = EventColor::from_token(&value) {
                    color.set(picked);
                }
            }
        };
        let picked_label = label_of_color(color(), options);
        let value = color().token().to_string();
        div()
            .look(Look::new())
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .mb_3()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(legend)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .data("aria-hidden", true)
                            .child(SwappingLabel::new().label(picked_label)),
                    ),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .value(value)
                    .on_value_change(pick_color)
                    .children(options.iter().map(|option| swatch_of(option))),
            )
    }
}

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

struct EventForm {
    key: Key,
    editor: EventEditor,
    event: CalendarEvent,
    color_options: &'static [EventColorOption],
    color_legend: &'static str,
}

component!(EventForm);

impl EventForm {
    #[track_caller]
    pub fn new(
        editor: EventEditor,
        event: CalendarEvent,
        color_options: &'static [EventColorOption],
    ) -> Self {
        Self {
            key: Key::here(),
            editor,
            event,
            color_options,
            color_legend: "",
        }
    }

    pub fn color_legend(mut self, color_legend: &'static str) -> Self {
        self.color_legend = color_legend;
        self
    }
}

impl RenderOnce for EventForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            editor,
            event,
            color_options,
            color_legend,
            ..
        } = self;

        let id = use_id(window, cx);
        let start = use_hook(window, cx, || form_start_of(&event));
        let title = use_signal(window, cx, || start.title.clone());
        let description = use_signal(window, cx, || start.description.clone());
        let start_date = use_signal(window, cx, || start.start_date);
        let end_date = use_signal(window, cx, || start.end_date);
        let start_time = use_signal(window, cx, || start.start_time.clone());
        let end_time = use_signal(window, cx, || start.end_time.clone());
        let all_day = use_signal(window, cx, || start.all_day);
        let location = use_signal(window, cx, || start.location.clone());
        let color = use_signal(window, cx, || start.color);
        let has_error = use_signal(window, cx, || false);
        let error_text = use_signal(window, cx, String::new);
        let is_existing = start.is_existing;
        let event_id = start.id.clone();
        let has_times = !all_day();
        let error_presence = use_presence(window, cx, has_error(), ERROR_FADE);
        let show_error = {
            let error_text = error_text.clone();
            let has_error = has_error.clone();
            move |message: String| {
                error_text.set(message);
                has_error.set(true);
            }
        };
        let pick_start_date = {
            let end_date = end_date.clone();
            let has_error = has_error.clone();
            let start_date = start_date.clone();
            move |date: CalendarDate| {
                start_date.set(date);
                if *end_date.peek() < date {
                    end_date.set(date);
                }
                has_error.set(false);
            }
        };
        let pick_end_date = {
            let end_date = end_date.clone();
            move |date: CalendarDate| {
                end_date.set(date);
                has_error.set(false);
            }
        };
        let saved_id = event_id.clone();
        let handle_save = {
            let all_day = all_day.clone();
            let color = color.clone();
            let description = description.clone();
            let editor = editor.clone();
            let end_date = end_date.clone();
            let end_time = end_time.clone();
            let location = location.clone();
            let start_date = start_date.clone();
            let start_time = start_time.clone();
            let title = title.clone();
            move |_: FormEvent| {
                prevent_default();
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
            }
        };
        let delete = {
            let editor = editor.clone();
            move |_: ClickEvent| editor.remove(&event_id)
        };
        let cancel = move |_: ClickEvent| editor.close();
        let subtitle = start.subtitle.clone();
        control::form(
            handle_save,
            div()
                .look(Look::new().flex().flex_col().gap_4())
                .child(
                    DialogHeader::new()
                        .child(DialogTitle::new().child(title_of(is_existing)))
                        .child(DialogDescription::new().child(subtitle)),
                )
                .when(error_presence.is_mounted(), |parent| {
                    parent.child(
                        div()
                            .look(cn([
                                Look::new()
                                    .bg(theme().destructive.opacity(0.1))
                                    .text_color(theme().destructive_ink)
                                    .rounded(theme().radius_md)
                                    .px_3()
                                    .py_2()
                                    .text_size(px(13.0)),
                                error_presence.look(),
                            ]))
                            .role(Role::Alert)
                            .child(error_text.to_string())
                            .carried(error_presence),
                    )
                })
                .child(
                    div()
                        .look(Look::new().grid().gap_4())
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(Label::new().r#for(format!("{id}-title")).child("Title"))
                                .child(
                                    Input::new()
                                        .id(format!("{id}-title"))
                                        .value(title())
                                        .placeholder(UNTITLED)
                                        .on_value_change(move |value: String| title.set(value)),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_4())
                                .child(
                                    DatePickerField::new(start_date())
                                        .id(format!("{id}-start-date"))
                                        .label("Start date")
                                        .on_pick(pick_start_date),
                                )
                                .when(has_times, |parent| {
                                    parent.child(
                                        TimeSelectField::new(start_time)
                                            .id(format!("{id}-start-time"))
                                            .label("Start time"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_4())
                                .child(
                                    DatePickerField::new(end_date())
                                        .id(format!("{id}-end-date"))
                                        .label("End date")
                                        .disabled_before(start_date())
                                        .on_pick(pick_end_date),
                                )
                                .when(has_times, |parent| {
                                    parent.child(
                                        TimeSelectField::new(end_time)
                                            .id(format!("{id}-end-time"))
                                            .label("End time"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    Checkbox::new()
                                        .id(format!("{id}-all-day"))
                                        .checked(all_day())
                                        .on_checked_change(move |checked: bool| {
                                            all_day.set(checked)
                                        }),
                                )
                                .child(
                                    Label::new().r#for(format!("{id}-all-day")).child("All day"),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    Label::new()
                                        .r#for(format!("{id}-location"))
                                        .child("Location"),
                                )
                                .child(
                                    Input::new()
                                        .id(format!("{id}-location"))
                                        .value(location())
                                        .on_value_change(move |value: String| location.set(value)),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_1p5())
                                .child(
                                    Label::new()
                                        .r#for(format!("{id}-description"))
                                        .child("Description"),
                                )
                                .child(
                                    Textarea::new()
                                        .id(format!("{id}-description"))
                                        .value(description())
                                        .on_value_change(move |value: String| {
                                            description.set(value)
                                        })
                                        .rows(3),
                                ),
                        )
                        .child(ColorField::new(color, color_options).legend(color_legend)),
                )
                .child(
                    DialogFooter::new()
                        .look(Look::new().flex_row().sm(|look| look.justify_between()))
                        .when(is_existing, |parent| {
                            parent.child(
                                Button::new()
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .on_click(delete)
                                    .aria_label("Delete event")
                                    .child(TrashIcon::new()),
                            )
                        })
                        .child(
                            div()
                                .look(Look::new().flex().flex_1().justify_end().gap_2())
                                .child(
                                    Button::new()
                                        .r#type("button")
                                        .variant(ButtonVariant::Outline)
                                        .on_click(cancel)
                                        .child("Cancel"),
                                )
                                .child(
                                    Button::new()
                                        .r#type("submit")
                                        .child(save_label_of(is_existing)),
                                ),
                        ),
                ),
        )
    }
}

pub struct EventDialog {
    key: Key,
    editor: EventEditor,
    color_options: &'static [EventColorOption],
    color_legend: &'static str,
}

component!(EventDialog);

#[allow(dead_code)]
impl EventDialog {
    #[track_caller]
    pub fn new(editor: EventEditor) -> Self {
        Self {
            key: Key::here(),
            editor,
            color_options: EVENT_COLORS,
            color_legend: "Colour",
        }
    }

    pub fn color_options(mut self, color_options: &'static [EventColorOption]) -> Self {
        self.color_options = color_options;
        self
    }

    pub fn color_legend(mut self, color_legend: &'static str) -> Self {
        self.color_legend = color_legend;
        self
    }
}

impl RenderOnce for EventDialog {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            editor,
            color_options,
            color_legend,
            ..
        } = self;

        let handle_open_change = {
            let editor = editor.clone();
            move |open: bool| {
                if !open {
                    editor.close();
                }
            }
        };
        let is_open = editor.is_open;
        let session = editor.session;
        let shown_event = editor.event;
        let event = shown_event();
        Dialog::new()
            .open(is_open())
            .on_open_change(handle_open_change)
            .child(
                DialogContent::new()
                    .look(Look::new().sm(|look| look.max_w(rems(28.0))))
                    .when_some(event, |parent, event| {
                        parent.child(
                            EventForm::new(editor, event, color_options)
                                .key(session.to_string())
                                .color_legend(color_legend),
                        )
                    }),
            )
    }
}
