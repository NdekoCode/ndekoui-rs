#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::ClockIcon;
use ndekoui_leptos::{cn, use_id};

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
    #[prop(into)] options: Signal<Vec<TimeOption>>,
    #[prop(into)] selected: Signal<Option<u16>>,
    #[prop(into)] on_select: Callback<u16>,
) -> impl IntoView {
    let id = StoredValue::new(use_id());
    let column = NodeRef::<html::Div>::new();
    let position = Memo::new(move |_| options.with(|options| position_of(options, selected.get())));
    let active = move || {
        let position = position.get()?;
        Some(format!("{}-{position}", id.get_value()))
    };
    Effect::new(move |_| {
        let Some(column) = column.get() else {
            return;
        };
        let Some(position) = position.get() else {
            return;
        };
        let top = i32::try_from(scroll_top_of(position)).unwrap_or_default();
        column.set_scroll_top(top);
    });
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if !is_column_key(&key) {
            return;
        }
        event.prevent_default();
        let at = selected.get_untracked();
        let next = options.with_untracked(|options| neighbour_of(options, at, &key));
        if let Some(next) = next {
            on_select.run(next);
        }
    };
    let rows = move || {
        let listed = options.get();
        let rows = listed.into_iter().enumerate().map(move |(index, option)| {
            let is_selected = move || selected.get() == Some(option.value);
            let tone = move || option_tone_of(is_selected(), option.is_disabled);
            view! {
                <div
                    id=format!("{}-{index}", id.get_value())
                    role="option"
                    aria-selected=move || is_selected().to_string()
                    aria-disabled=option.is_disabled.to_string()
                    class=move || cn(&[OPTION, tone()])
                    on:click=move |_| on_select.run(option.value)
                >
                    {option.label}
                </div>
            }
        });
        rows.collect_view()
    };
    view! {
        <div
            node_ref=column
            id=id.get_value()
            role="listbox"
            tabindex="0"
            aria-label=label
            aria-activedescendant=active
            class=COLUMN
            on:keydown=press_key
        >
            {rows}
        </div>
    }
}

#[component]
pub fn TimePicker(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<Option<u16>>,
    #[prop(into)] on_value_change: Callback<Option<u16>>,
    #[prop(into, optional)] hour_cycle: Signal<HourCycle>,
    #[prop(optional, default = 5)] minute_step: u16,
    #[prop(into, optional)] min: MaybeProp<u16>,
    #[prop(into, optional)] max: MaybeProp<u16>,
    #[prop(into, optional)] description: MaybeProp<String>,
    #[prop(into, optional)] error: MaybeProp<String>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let draft = RwSignal::new(None::<String>);
    let problem = RwSignal::new(None::<String>);
    let bounds = Signal::derive(move || Bounds::new(min.get(), max.get()));
    let base = Signal::derive(move || {
        let minutes = value.get().unwrap_or(FALLBACK_MINUTES);
        bounds.get().pull(minutes)
    });
    let shown = Signal::derive(move || {
        let cycle = hour_cycle.get();
        let written = value.get().map(|minutes| time_text_of(minutes, cycle));
        draft.get().or(written).unwrap_or_default()
    });
    let choose = Callback::new(move |next: Option<u16>| {
        draft.set(None);
        problem.set(None);
        on_value_change.run(next);
    });
    let settle = Callback::new(move |_: ()| {
        let Some(text) = draft.get_untracked() else {
            return;
        };
        match read_time(&text, bounds.get_untracked(), hour_cycle.get_untracked()) {
            Ok(next) => choose.run(next),
            Err(message) => problem.set(Some(message)),
        }
    });
    let type_text = move |text: String| {
        problem.set(None);
        draft.set(Some(text));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            settle.run(());
            return;
        }
        let at = base.get_untracked();
        let stepped = stepped_of(at, &key, minute_step, bounds.get_untracked());
        if stepped.is_some() {
            event.prevent_default();
            choose.run(stepped);
        }
    };
    let shown_problem = Signal::derive(move || {
        let given = error.get();
        given.or_else(|| problem.get())
    });
    let is_invalid = Signal::derive(move || shown_problem.get().is_some());
    let hour = Signal::derive(move || value.get().map(|minutes| minutes / MINUTES_IN_HOUR));
    let minute = Signal::derive(move || value.get().map(|minutes| minutes % MINUTES_IN_HOUR));
    let period = Signal::derive(move || {
        let half = HALF_DAY * MINUTES_IN_HOUR;
        value.get().map(|minutes| minutes / half)
    });
    let hours = Memo::new(move |_| hour_options_of(base.get(), hour_cycle.get(), bounds.get()));
    let minutes = Memo::new(move |_| minute_options_of(base.get(), minute_step, bounds.get()));
    let periods = Memo::new(move |_| period_options_of(bounds.get()));
    let is_twelve = move || hour_cycle.get() == HourCycle::Twelve;
    let is_empty = move || value.get().is_none();
    let choose_hour = Callback::new(move |hour: u16| {
        let next = with_hour(base.get_untracked(), hour);
        choose.run(Some(bounds.get_untracked().pull(next)));
    });
    let choose_minute = Callback::new(move |minute: u16| {
        let next = with_minute(base.get_untracked(), minute);
        choose.run(Some(bounds.get_untracked().pull(next)));
    });
    let choose_period = Callback::new(move |period: u16| {
        let next = with_period(base.get_untracked(), period);
        choose.run(Some(bounds.get_untracked().pull(next)));
    });
    let placeholder = move || time_text_of(FALLBACK_MINUTES, hour_cycle.get());
    let trigger_label = format!("Choose {label}");
    let clear_class = StoredValue::new(button_variants(ButtonVariant::Ghost, ButtonSize::Sm));
    let done_class = StoredValue::new(button_variants(ButtonVariant::Secondary, ButtonSize::Sm));
    let description_line = move || {
        let text = description.get()?;
        let line = view! { <FieldDescription>{text}</FieldDescription> };
        Some(line)
    };
    let problem_line = move || {
        let text = shown_problem.get()?;
        let line = view! {
            <p role="alert" class=PROBLEM>
                {text}
            </p>
        };
        Some(line)
    };
    view! {
        <Field class=class disabled=disabled invalid=is_invalid>
            <FieldLabel>{label}</FieldLabel>
            <div class="relative">
                <Input
                    class="pe-8 tabular-nums"
                    disabled=disabled
                    value=shown
                    on_value_change=type_text
                    attr:autocomplete="off"
                    attr:placeholder=placeholder
                    on:blur=move |_| settle.run(())
                    on:keydown=press_key
                />
                <Popover>
                    <PopoverTrigger class=TRIGGER disabled=disabled attr:aria-label=trigger_label>
                        <ClockIcon class="size-4" />
                    </PopoverTrigger>
                    <PopoverContent align=Align::End class="w-auto p-2">
                        <div class="flex gap-1">
                            <Column
                                label="Hour"
                                options=hours
                                selected=hour
                                on_select=choose_hour
                            />
                            <Column
                                label="Minute"
                                options=minutes
                                selected=minute
                                on_select=choose_minute
                            />
                            <Show when=is_twelve>
                                <Column
                                    label="Morning or afternoon"
                                    options=periods
                                    selected=period
                                    on_select=choose_period
                                />
                            </Show>
                        </div>
                        <div class="mt-2 flex items-center justify-between gap-2">
                            <button
                                type="button"
                                disabled=is_empty
                                class=clear_class.get_value()
                                on:click=move |_| choose.run(None)
                            >
                                "Clear"
                            </button>
                            <PopoverClose class=done_class.get_value()>"Done"</PopoverClose>
                        </div>
                    </PopoverContent>
                </Popover>
            </div>
            {description_line}
            {problem_line}
        </Field>
    }
}
