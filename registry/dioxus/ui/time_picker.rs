#![allow(dead_code, reason = "a project uses only some of the parts")]

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ClockIcon;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Align, Popover, PopoverClose, PopoverContent, PopoverTrigger,
};

const TRIGGER: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 data-popup-open:text-foreground absolute inset-y-0 right-0 flex w-8 cursor-pointer items-center justify-center rounded-md transition-colors duration-150 outline-none focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50";

const COLUMN: &str = "focus-visible:ring-ring/25 relative flex h-48 w-14 flex-col overflow-y-auto overscroll-contain rounded-md scroll-smooth outline-none [scrollbar-width:none] focus-visible:ring-[3px] motion-reduce:scroll-auto";

const OPTION: &str = "flex h-8 shrink-0 cursor-pointer items-center justify-center rounded-md text-[13px] tabular-nums transition-colors duration-150 select-none";

const OPTION_ON: &str = "bg-primary text-primary-foreground font-medium";

const OPTION_OFF: &str = "text-foreground hover:bg-foreground/5";

const OPTION_DISABLED: &str = "pointer-events-none opacity-35";

const PROBLEM: &str = "text-destructive-ink text-xs transition-[opacity,translate] duration-200 ease-(--ease-out-strong) starting:-translate-y-0.5 starting:opacity-0 motion-reduce:transition-none";

const OPTION_HEIGHT: usize = 32;

const COLUMN_HEIGHT: usize = 192;

const MINUTES_IN_HOUR: u16 = 60;

const HALF_DAY: u16 = 12;

const LAST_MINUTE: u16 = 1439;

const FALLBACK_MINUTES: u16 = 540;

const UNREADABLE: &str = "Type a time such as 9:30 pm or 21:30.";

const CENTER_OPTION: &str = r#"
const [id, top] = await dioxus.recv();
const column = document.getElementById(id);
if (column) {
  column.scrollTop = top;
}
"#;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HourCycle {
    #[default]
    Twelve,
    TwentyFour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Bounds {
    min: u16,
    max: u16,
}

impl Bounds {
    fn new(min: Option<u16>, max: Option<u16>) -> Self {
        Self {
            min: min.unwrap_or_default(),
            max: max.unwrap_or(LAST_MINUTE),
        }
    }

    fn holds(self, minutes: u16) -> bool {
        let is_late_enough = minutes >= self.min;
        let is_early_enough = minutes <= self.max;
        is_late_enough && is_early_enough
    }

    fn holds_part(self, from: u16, to: u16) -> bool {
        let starts_in_time = from <= self.max;
        let ends_in_time = to >= self.min;
        starts_in_time && ends_in_time
    }

    fn pull(self, minutes: u16) -> u16 {
        minutes.clamp(self.min, self.max)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TimeOption {
    value: u16,
    label: String,
    is_disabled: bool,
}

fn twelve_of(hour: u16) -> u16 {
    let rest = hour % HALF_DAY;
    if rest == 0 {
        return HALF_DAY;
    }
    rest
}

fn period_of(hour: u16) -> &'static str {
    if hour < HALF_DAY {
        return "AM";
    }
    "PM"
}

pub fn time_text_of(minutes: u16, cycle: HourCycle) -> String {
    let hour = minutes / MINUTES_IN_HOUR;
    let minute = minutes % MINUTES_IN_HOUR;
    match cycle {
        HourCycle::Twelve => {
            let shown = twelve_of(hour);
            let period = period_of(hour);
            format!("{shown}:{minute:02} {period}")
        }
        HourCycle::TwentyFour => format!("{hour:02}:{minute:02}"),
    }
}

fn shifted_hour_of(hour: u16, is_morning: bool, is_evening: bool) -> Option<u16> {
    let names_period = is_morning || is_evening;
    if !names_period {
        return Some(hour);
    }
    let is_on_clock = (1..=HALF_DAY).contains(&hour);
    if !is_on_clock {
        return None;
    }
    let base = hour % HALF_DAY;
    if is_evening {
        return Some(base + HALF_DAY);
    }
    Some(base)
}

pub fn parse_time(text: &str) -> Option<u16> {
    let lowered = text.trim().to_lowercase();
    let is_morning = lowered.contains('a');
    let is_evening = lowered.contains('p');
    let groups = lowered.split(|character: char| !character.is_ascii_digit());
    let groups: Vec<&str> = groups.filter(|group| !group.is_empty()).collect();
    let (hour_text, minute_text) = match groups.as_slice() {
        [whole] if whole.len() <= 2 => (*whole, "0"),
        [whole] => whole.split_at(whole.len() - 2),
        [hour, minute] => (*hour, *minute),
        _ => return None,
    };
    let hour = hour_text.parse::<u16>().ok()?;
    let minute = minute_text.parse::<u16>().ok()?;
    let hour = shifted_hour_of(hour, is_morning, is_evening)?;
    let is_real = hour < 24 && minute < MINUTES_IN_HOUR;
    is_real.then_some(hour * MINUTES_IN_HOUR + minute)
}

fn read_time(text: &str, bounds: Bounds, cycle: HourCycle) -> Result<Option<u16>, String> {
    let is_blank = text.trim().is_empty();
    if is_blank {
        return Ok(None);
    }
    let Some(minutes) = parse_time(text) else {
        return Err(UNREADABLE.to_string());
    };
    if bounds.holds(minutes) {
        return Ok(Some(minutes));
    }
    let from = time_text_of(bounds.min, cycle);
    let to = time_text_of(bounds.max, cycle);
    Err(format!("Pick a time between {from} and {to}."))
}

fn hour_label_of(hour: u16, cycle: HourCycle) -> String {
    match cycle {
        HourCycle::Twelve => twelve_of(hour).to_string(),
        HourCycle::TwentyFour => format!("{hour:02}"),
    }
}

fn hour_options_of(current: u16, cycle: HourCycle, bounds: Bounds) -> Vec<TimeOption> {
    let is_evening = current / MINUTES_IN_HOUR >= HALF_DAY;
    let hours = match (cycle, is_evening) {
        (HourCycle::TwentyFour, _) => 0..24,
        (HourCycle::Twelve, false) => 0..HALF_DAY,
        (HourCycle::Twelve, true) => HALF_DAY..24,
    };
    let options = hours.map(|hour| {
        let from = hour * MINUTES_IN_HOUR;
        let to = from + MINUTES_IN_HOUR - 1;
        TimeOption {
            value: hour,
            label: hour_label_of(hour, cycle),
            is_disabled: !bounds.holds_part(from, to),
        }
    });
    options.collect()
}

fn minute_options_of(current: u16, step: u16, bounds: Bounds) -> Vec<TimeOption> {
    let hour_start = current - current % MINUTES_IN_HOUR;
    let minutes = (0..MINUTES_IN_HOUR).step_by(usize::from(step.max(1)));
    let options = minutes.map(|minute| TimeOption {
        value: minute,
        label: format!("{minute:02}"),
        is_disabled: !bounds.holds(hour_start + minute),
    });
    options.collect()
}

fn period_options_of(bounds: Bounds) -> Vec<TimeOption> {
    let noon = HALF_DAY * MINUTES_IN_HOUR;
    let morning = TimeOption {
        value: 0,
        label: "AM".to_string(),
        is_disabled: !bounds.holds_part(0, noon - 1),
    };
    let evening = TimeOption {
        value: 1,
        label: "PM".to_string(),
        is_disabled: !bounds.holds_part(noon, LAST_MINUTE),
    };
    vec![morning, evening]
}

fn with_hour(current: u16, hour: u16) -> u16 {
    let minute = current % MINUTES_IN_HOUR;
    hour * MINUTES_IN_HOUR + minute
}

fn with_minute(current: u16, minute: u16) -> u16 {
    let hour_start = current - current % MINUTES_IN_HOUR;
    hour_start + minute
}

fn with_period(current: u16, period: u16) -> u16 {
    let half = HALF_DAY * MINUTES_IN_HOUR;
    current % half + period * half
}

fn stepped_of(current: u16, key: &str, step: u16, bounds: Bounds) -> Option<u16> {
    let next = match key {
        "ArrowUp" => current.saturating_add(step),
        "ArrowDown" => current.saturating_sub(step),
        _ => return None,
    };
    Some(bounds.pull(next))
}

fn position_of(options: &[TimeOption], selected: Option<u16>) -> Option<usize> {
    let selected = selected?;
    options.iter().position(|option| option.value == selected)
}

fn neighbour_of(options: &[TimeOption], selected: Option<u16>, key: &str) -> Option<u16> {
    let at = position_of(options, selected);
    let next_index = at.map_or(0, |at| at + 1);
    let found = match key {
        "ArrowDown" => options
            .iter()
            .skip(next_index)
            .find(|option| !option.is_disabled),
        "ArrowUp" => options
            .iter()
            .take(at.unwrap_or_default())
            .rfind(|option| !option.is_disabled),
        "Home" => options.iter().find(|option| !option.is_disabled),
        "End" => options.iter().rfind(|option| !option.is_disabled),
        _ => None,
    };
    found.map(|option| option.value)
}

fn is_column_key(key: &str) -> bool {
    matches!(key, "ArrowDown" | "ArrowUp" | "Home" | "End")
}

fn scroll_top_of(position: usize) -> usize {
    let top = position * OPTION_HEIGHT;
    let margin = (COLUMN_HEIGHT - OPTION_HEIGHT) / 2;
    top.saturating_sub(margin)
}

fn option_tone_of(is_selected: bool, is_disabled: bool) -> &'static str {
    if is_selected {
        return OPTION_ON;
    }
    if is_disabled {
        return OPTION_DISABLED;
    }
    OPTION_OFF
}

#[component]
fn Column(
    label: &'static str,
    options: Vec<TimeOption>,
    selected: Option<u16>,
    on_select: EventHandler<u16>,
) -> Element {
    let id = use_id();
    let position = position_of(&options, selected);
    let active = position.map(|position| format!("{id}-{position}"));
    let column_id = id.clone();
    use_effect(use_reactive((&position,), move |(position,)| {
        let Some(position) = position else {
            return;
        };
        let script = document::eval(CENTER_OPTION);
        let _ = script.send((column_id.clone(), scroll_top_of(position)));
    }));
    let listed = options.clone();
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if !is_column_key(&key) {
            return;
        }
        event.prevent_default();
        let next = neighbour_of(&listed, selected, &key);
        if let Some(next) = next {
            on_select.call(next);
        }
    };
    rsx! {
        div {
            id: "{id}",
            role: "listbox",
            tabindex: "0",
            aria_label: label,
            aria_activedescendant: active,
            class: COLUMN,
            onkeydown: press_key,
            for (index , option) in options.into_iter().enumerate() {
                div {
                    key: "{option.value}",
                    id: "{id}-{index}",
                    role: "option",
                    aria_selected: "{selected == Some(option.value)}",
                    aria_disabled: "{option.is_disabled}",
                    class: cn(&[
                        OPTION,
                        option_tone_of(selected == Some(option.value), option.is_disabled),
                    ]),
                    onclick: move |_| on_select.call(option.value),
                    "{option.label}"
                }
            }
        }
    }
}

#[component]
pub fn TimePicker(
    #[props(into)] label: String,
    value: Option<u16>,
    on_value_change: EventHandler<Option<u16>>,
    #[props(default)] hour_cycle: HourCycle,
    #[props(default = 5)] minute_step: u16,
    min: Option<u16>,
    max: Option<u16>,
    #[props(into)] description: Option<String>,
    #[props(into)] error: Option<String>,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
) -> Element {
    let mut draft = use_signal(|| None::<String>);
    let mut problem = use_signal(|| None::<String>);
    let bounds = Bounds::new(min, max);
    let base = bounds.pull(value.unwrap_or(FALLBACK_MINUTES));
    let written = value.map(|minutes| time_text_of(minutes, hour_cycle));
    let shown = draft().or(written).unwrap_or_default();
    let choose = use_callback(move |next: Option<u16>| {
        draft.set(None);
        problem.set(None);
        on_value_change.call(next);
    });
    let settle = use_callback(move |_: ()| {
        let Some(text) = draft.cloned() else {
            return;
        };
        match read_time(&text, bounds, hour_cycle) {
            Ok(next) => choose.call(next),
            Err(message) => problem.set(Some(message)),
        }
    });
    let press_key = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key == "Enter" {
            settle.call(());
            return;
        }
        let stepped = stepped_of(base, &key, minute_step, bounds);
        if stepped.is_some() {
            event.prevent_default();
            choose.call(stepped);
        }
    };
    let shown_problem = error.or(problem());
    let is_invalid = shown_problem.is_some();
    let hour = value.map(|minutes| minutes / MINUTES_IN_HOUR);
    let minute = value.map(|minutes| minutes % MINUTES_IN_HOUR);
    let period = value.map(|minutes| minutes / (HALF_DAY * MINUTES_IN_HOUR));
    let is_twelve = hour_cycle == HourCycle::Twelve;
    let is_empty = value.is_none();
    let clear_class = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let done_class = button_variants(ButtonVariant::Secondary, ButtonSize::Sm);
    rsx! {
        Field { class, disabled, invalid: is_invalid,
            FieldLabel { "{label}" }
            div { class: "relative",
                Input {
                    class: "pe-8 tabular-nums",
                    disabled,
                    value: shown,
                    autocomplete: "off",
                    placeholder: time_text_of(FALLBACK_MINUTES, hour_cycle),
                    on_value_change: move |text: String| {
                        problem.set(None);
                        draft.set(Some(text));
                    },
                    onblur: move |_| settle.call(()),
                    onkeydown: press_key,
                }
                Popover {
                    PopoverTrigger {
                        class: TRIGGER,
                        disabled,
                        aria_label: "Choose {label}",
                        ClockIcon { class: "size-4" }
                    }
                    PopoverContent { align: Align::End, class: "w-auto p-2",
                        div { class: "flex gap-1",
                            Column {
                                label: "Hour",
                                options: hour_options_of(base, hour_cycle, bounds),
                                selected: hour,
                                on_select: move |hour: u16| {
                                    let next = bounds.pull(with_hour(base, hour));
                                    choose.call(Some(next));
                                },
                            }
                            Column {
                                label: "Minute",
                                options: minute_options_of(base, minute_step, bounds),
                                selected: minute,
                                on_select: move |minute: u16| {
                                    let next = bounds.pull(with_minute(base, minute));
                                    choose.call(Some(next));
                                },
                            }
                            if is_twelve {
                                Column {
                                    label: "Morning or afternoon",
                                    options: period_options_of(bounds),
                                    selected: period,
                                    on_select: move |period: u16| {
                                        let next = bounds.pull(with_period(base, period));
                                        choose.call(Some(next));
                                    },
                                }
                            }
                        }
                        div { class: "mt-2 flex items-center justify-between gap-2",
                            button {
                                r#type: "button",
                                disabled: is_empty,
                                class: clear_class,
                                onclick: move |_| choose.call(None),
                                "Clear"
                            }
                            PopoverClose { class: done_class, "Done" }
                        }
                    }
                }
            }
            if let Some(description) = description {
                FieldDescription { "{description}" }
            }
            if let Some(problem) = shown_problem {
                p { role: "alert", class: PROBLEM, "{problem}" }
            }
        }
    }
}
