use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::{cn, use_id};

use crate::components::motion_number::MotionNumber;
use crate::components::motion_word_roll::WordRoll;
use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::card::Card;
use crate::components::chat_motion::Swap;
use crate::components::live_region::LiveRegion;

use self::parts::deck::wrap_index;
use self::parts::keys::side_step_of;
use self::parts::sample_note::SampleNote;
use self::parts::use_card_demo::use_card_demo;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Night {
    pub id: &'static str,
    /// The day the night ended on, short for the column and whole for the
    /// detail: "Thu", "Thursday".
    pub day: &'static str,
    pub day_name: &'static str,
    /// Minutes asleep.
    pub minutes: u32,
    /// When the lights went out, as it reads: "22:40".
    pub bedtime: &'static str,
}

const DEFAULT_MAX_HOURS: u32 = 10;

const LIGHT_PX: f64 = 10.0;

const LIGHT_GAP_PX: f64 = 4.0;

/// Each light of the picked night comes on this long after the one under
/// it.
const FILL_STEP_MS: u32 = 45;

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

/// Under 16rem the seven columns share the width equally, with no padding
/// of their own, so Sunday stays in the card.
const COLUMN: &str = "flex cursor-pointer flex-col items-center gap-2 rounded-lg px-1.5 py-1.5 text-xs outline-none @max-3xs:flex-1 @max-3xs:px-0 transition-[background-color,scale,color] duration-150 ease-(--ease-out-strong) hover:bg-foreground/[0.04] focus-visible:ring-ring/25 focus-visible:ring-[3px]";

const GLOW: &str = "bg-primary absolute inset-0 rounded-full transition-[opacity,scale] duration-300 ease-(--ease-out-strong)";

const GLOW_OFF: &str = "scale-50 opacity-0";

const GLOW_ON: &str = "scale-100 opacity-100";

const GLOW_PART: &str = "scale-100 opacity-50";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LightLevel {
    Off,
    Part,
    Full,
}

/// How much of the hour with this number was slept: all of it, some of it,
/// none.
fn level_of(minutes: u32, hour: u32) -> LightLevel {
    let hours_slept = f64::from(minutes) / 60.0;
    let hour_number = f64::from(hour);
    let hours_before = hour_number - 1.0;
    if hours_slept >= hour_number {
        return LightLevel::Full;
    }
    if hours_slept > hours_before {
        return LightLevel::Part;
    }
    LightLevel::Off
}

fn base_tone_of(level: LightLevel) -> &'static str {
    match level {
        LightLevel::Off => "bg-foreground/[0.07]",
        LightLevel::Part => "bg-foreground/15",
        LightLevel::Full => "bg-foreground/25",
    }
}

fn glow_tone_of(level: LightLevel) -> &'static str {
    match level {
        LightLevel::Off => GLOW_OFF,
        LightLevel::Part => GLOW_PART,
        LightLevel::Full => GLOW_ON,
    }
}

fn glow_of(level: LightLevel, is_picked: bool) -> &'static str {
    if is_picked {
        return glow_tone_of(level);
    }
    GLOW_OFF
}

/// The lights of the picked night come on from the bottom up. A night that
/// is left goes dark at once.
fn fill_delay_of(hour: u32, is_picked: bool) -> String {
    if !is_picked {
        return "transition-delay:0ms".to_string();
    }
    let steps = hour - 1;
    let delay = steps * FILL_STEP_MS;
    format!("transition-delay:{delay}ms")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Duration {
    hours: i64,
    rest: i64,
}

fn duration_of(minutes: f64) -> Duration {
    let whole = minutes.round() as i64;
    let hours = whole.div_euclid(60);
    let rest = whole % 60;
    Duration { hours, rest }
}

fn span_of(minutes: f64) -> String {
    let Duration { hours, rest } = duration_of(minutes);
    if hours == 0 {
        return format!("{rest} min");
    }
    if rest == 0 {
        return format!("{hours}h");
    }
    format!("{hours}h {rest}m")
}

fn goal_line_of(minutes: u32, goal_minutes: u32) -> String {
    let exact_difference = f64::from(minutes) - f64::from(goal_minutes);
    let difference = exact_difference.round();
    let goal = span_of(f64::from(goal_minutes));
    if difference == 0.0 {
        return format!("Right on the {goal} goal");
    }
    let distance = difference.abs();
    let gap = span_of(distance);
    if difference < 0.0 {
        return format!("{gap} short of the {goal} goal");
    }
    format!("{gap} over the {goal} goal")
}

fn average_of(nights: &[Night]) -> f64 {
    if nights.is_empty() {
        return 0.0;
    }
    let mut total = 0.0;
    for night in nights {
        total += f64::from(night.minutes);
    }
    let count = nights.len() as f64;
    total / count
}

fn spoken_night_of(night: &Night, goal_minutes: u32) -> String {
    let minutes = f64::from(night.minutes);
    let Duration { hours, rest } = duration_of(minutes);
    let goal_line = goal_line_of(night.minutes, goal_minutes);
    format!(
        "{}: {hours} hours {rest} minutes, lights out at {}, {goal_line}",
        night.day_name, night.bedtime
    )
}

fn day_tone_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "font-medium";
    }
    "text-muted-foreground"
}

fn tab_stop_of(is_picked: bool) -> i32 {
    if is_picked {
        return 0;
    }
    -1
}

/// One light of a column, ready to draw.
#[derive(Clone, Debug, PartialEq)]
struct Light {
    hour: u32,
    base_class: String,
    glow_style: String,
    glow_class: String,
}

fn light_of(minutes: u32, hour: u32, is_picked: bool) -> Light {
    let level = level_of(minutes, hour);
    let base_tone = base_tone_of(level);
    let base_class = cn(&["relative size-2.5 rounded-full", base_tone]);
    let glow_style = fill_delay_of(hour, is_picked);
    let glow = glow_of(level, is_picked);
    let glow_class = cn(&[GLOW, glow]);
    Light {
        hour,
        base_class,
        glow_style,
        glow_class,
    }
}

fn lights_of(minutes: u32, hours: &[u32], is_picked: bool) -> Vec<Light> {
    let mut lights = Vec::new();
    for hour in hours {
        let light = light_of(minutes, *hour, is_picked);
        lights.push(light);
    }
    lights
}

#[component]
fn NightColumn(
    night: Night,
    hours: Vec<u32>,
    label: String,
    is_picked: bool,
    is_pressed: bool,
    on_select: EventHandler<String>,
    on_mounted: EventHandler<Rc<MountedData>>,
) -> Element {
    let quiet = pressed_quiet_of(is_pressed);
    let classes = cn(&[COLUMN, quiet]);
    let tab_stop = tab_stop_of(is_picked);
    let day_tone = day_tone_of(is_picked);
    let lights = lights_of(night.minutes, &hours, is_picked);
    let night_id = night.id;
    rsx! {
        button {
            r#type: "button",
            role: "radio",
            "aria-checked": "{is_picked}",
            "aria-label": label,
            tabindex: "{tab_stop}",
            onclick: move |_| on_select.call(night_id.to_string()),
            onmounted: move |event: MountedEvent| on_mounted.call(event.data()),
            class: classes,
            span { "aria-hidden": "true", class: "flex flex-col-reverse gap-1",
                for light in lights {
                    span { key: "{light.hour}", class: light.base_class,
                        span { style: light.glow_style, class: light.glow_class }
                    }
                }
            }
            span { "aria-hidden": "true", class: day_tone, "{night.day}" }
        }
    }
}

/// Keeps the element of the column at this place, so the arrow keys can
/// move the focus to it.
fn keep_column(columns: &mut Vec<Option<Rc<MountedData>>>, index: usize, element: Rc<MountedData>) {
    let needed = index + 1;
    if columns.len() < needed {
        columns.resize(needed, None);
    }
    columns[index] = Some(element);
}

fn index_of(nights: &[Night], night_id: &str) -> Option<usize> {
    nights.iter().position(|night| night.id == night_id)
}

/// A week of sleep as columns of lights, one light per hour slept, against
/// a dashed goal line. Picking a night, with a click or the arrow keys,
/// lights its column from the bottom up and rolls its figures in.
#[component]
fn NightsCard(
    nights: Vec<Night>,
    goal_minutes: u32,
    #[props(into)] selected_id: String,
    on_select: EventHandler<String>,
    /// How many hours a column holds, one light each.
    max_hours: Option<u32>,
    /// Says the nights are made up. Leave it out for real ones.
    #[props(into)]
    note: Option<String>,
    /// The night a demonstration picks, shown held down.
    pressed_id: Option<String>,
    #[props(into)] class: Option<String>,
) -> Element {
    let title_id = use_id();
    let mut columns = use_signal(Vec::<Option<Rc<MountedData>>>::new);
    let max_hours = max_hours.unwrap_or(DEFAULT_MAX_HOURS);
    let hours: Vec<u32> = (1..=max_hours).collect();
    let step = LIGHT_PX + LIGHT_GAP_PX;
    let half_gap = LIGHT_GAP_PX / 2.0;
    let goal = f64::from(goal_minutes);
    let goal_hours = goal / 60.0;
    let goal_top = goal_hours * step;
    let goal_rise = goal_top - half_gap;
    let goal_style = format!("bottom:{goal_rise}px");
    let goal_label = span_of(goal);
    let average_minutes = average_of(&nights);
    let average = span_of(average_minutes);
    let Some(selected_index) = index_of(&nights, &selected_id) else {
        return rsx! {};
    };
    let selected = nights[selected_index].clone();
    let night_ids: Vec<&'static str> = nights.iter().map(|night| night.id).collect();
    let pressed = pressed_id.unwrap_or_default();
    let pick_with_arrows = move |event: KeyboardEvent| {
        let key = event.key();
        let direction = side_step_of(&key);
        if direction == 0 {
            return;
        }
        event.prevent_default();
        let from = selected_index as isize;
        let step = direction as isize;
        let stepped_index = from + step;
        let next_index = wrap_index(stepped_index, night_ids.len());
        let Some(next_id) = night_ids.get(next_index) else {
            return;
        };
        on_select.call(next_id.to_string());
        let kept = columns.peek();
        let Some(Some(column)) = kept.get(next_index) else {
            return;
        };
        let column = column.clone();
        spawn(async move {
            let _ = column.set_focus(true).await;
        });
    };
    let minutes = f64::from(selected.minutes);
    let slept = duration_of(minutes);
    let slept_hours = slept.hours as f64;
    let slept_rest = slept.rest as f64;
    let goal_line = goal_line_of(selected.minutes, goal_minutes);
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&["@container w-full gap-4 p-5", &caller_classes]);
    let labelled_by = title_id.clone();
    let goal_line_style = goal_style.clone();
    let shown_goal_label = goal_label.clone();
    rsx! {
        Card { role: "group", aria_labelledby: labelled_by, class: classes,
            div { class: "flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1",
                div { class: "flex min-w-0 items-baseline gap-2",
                    h3 { id: title_id, class: "text-sm font-medium", "Sleep" }
                    if let Some(text) = note {
                        SampleNote { text, class: "truncate" }
                    }
                }
                p { class: "text-muted-foreground text-xs tabular-nums", "Average {average}" }
            }
            div { class: "flex items-start gap-2",
                div {
                    "aria-hidden": "true",
                    class: "text-muted-foreground relative mt-1.5 h-[8.5rem] shrink-0 text-xs whitespace-nowrap tabular-nums",
                    span { class: "invisible", "{goal_label}" }
                    span {
                        style: goal_style,
                        class: "absolute start-0 translate-y-1/2",
                        "{shown_goal_label}"
                    }
                }
                div {
                    role: "radiogroup",
                    "aria-label": "Night",
                    onkeydown: pick_with_arrows,
                    class: "relative flex min-w-0 flex-1 justify-between",
                    div {
                        "aria-hidden": "true",
                        class: "pointer-events-none absolute inset-x-0 top-1.5 h-[8.5rem]",
                        span {
                            style: goal_line_style,
                            class: "hairline-t border-foreground/35 absolute inset-x-0 border-dashed",
                        }
                    }
                    for (index, night) in nights.iter().enumerate() {
                        NightColumn {
                            key: "{night.id}",
                            night: night.clone(),
                            hours: hours.clone(),
                            label: spoken_night_of(night, goal_minutes),
                            is_picked: night.id == selected.id,
                            is_pressed: night.id == pressed,
                            on_select,
                            on_mounted: move |element: Rc<MountedData>| {
                                let mut kept = columns.write();
                                keep_column(&mut kept, index, element);
                            },
                        }
                    }
                }
            }
            div { class: "flex items-end justify-between gap-3 @max-2xs:flex-col @max-2xs:items-start @max-2xs:gap-2",
                div { class: "min-w-0",
                    p { class: "text-muted-foreground text-xs",
                        Swap { swap_key: selected.id, "{selected.day_name}" }
                    }
                    p {
                        "aria-hidden": "true",
                        class: "flex items-baseline text-[28px] leading-8 font-semibold",
                        MotionNumber { value: slept_hours, suffix: "h" }
                        MotionNumber {
                            value: slept_rest,
                            suffix: "m",
                            format: TWO_DIGITS,
                            class: "ms-1.5",
                        }
                    }
                }
                div { class: "flex min-w-0 flex-col items-end text-xs @max-2xs:items-start",
                    p { class: "tabular-nums",
                        span { class: "text-muted-foreground", "Lights out " }
                        Swap { swap_key: selected.id, "{selected.bedtime}" }
                    }
                    WordRoll { text: goal_line, class: "text-muted-foreground" }
                }
            }
        }
    }
}

fn nights() -> Vec<Night> {
    vec![
        Night {
            id: "mon",
            day: "Mon",
            day_name: "Monday",
            minutes: 412,
            bedtime: "23:48",
        },
        Night {
            id: "tue",
            day: "Tue",
            day_name: "Tuesday",
            minutes: 455,
            bedtime: "23:10",
        },
        Night {
            id: "wed",
            day: "Wed",
            day_name: "Wednesday",
            minutes: 388,
            bedtime: "00:35",
        },
        Night {
            id: "thu",
            day: "Thu",
            day_name: "Thursday",
            minutes: 502,
            bedtime: "22:40",
        },
        Night {
            id: "fri",
            day: "Fri",
            day_name: "Friday",
            minutes: 431,
            bedtime: "23:55",
        },
        Night {
            id: "sat",
            day: "Sat",
            day_name: "Saturday",
            minutes: 538,
            bedtime: "23:20",
        },
        Night {
            id: "sun",
            day: "Sun",
            day_name: "Sunday",
            minutes: 468,
            bedtime: "23:05",
        },
    ]
}

const GOAL_MINUTES: u32 = 480;

const LAST_NIGHT_ID: &str = "sun";

fn announcement_of(night_id: &str) -> String {
    let all = nights();
    let found = all.iter().find(|candidate| candidate.id == night_id);
    let Some(night) = found else {
        return String::new();
    };
    spoken_night_of(night, GOAL_MINUTES)
}

/// A week of sleep: picking a night lights its column hour by hour and
/// rolls its time asleep and its distance from the goal. The
/// demonstration picks a few nights in turn.
#[component]
pub fn Card13() -> Element {
    let mut selected_id = use_signal(|| LAST_NIGHT_ID.to_string());
    let (pressed, press) = use_press::<String>();
    let demo = use_card_demo(
        vec![
            AutoplayStep::new(2200.0, move || press.call("wed".to_string())),
            AutoplayStep::new(PRESS_LEAD, move || selected_id.set("wed".to_string())),
            AutoplayStep::new(2200.0, move || press.call("thu".to_string())),
            AutoplayStep::new(PRESS_LEAD, move || selected_id.set("thu".to_string())),
            AutoplayStep::new(2200.0, move || press.call("sat".to_string())),
            AutoplayStep::new(PRESS_LEAD, move || selected_id.set("sat".to_string())),
            AutoplayStep::new(2200.0, move || press.call(LAST_NIGHT_ID.to_string())),
            AutoplayStep::new(PRESS_LEAD, move || {
                selected_id.set(LAST_NIGHT_ID.to_string())
            }),
        ],
        AutoplayOptions::new().loop_after(400.0),
    );
    let current = selected_id();
    let announcement = announcement_of(&current);
    let is_autoplaying = demo.is_autoplaying();
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    let pressed_id = pressed();
    rsx! {
        div {
            class: "min-h-[19.5rem] w-full max-w-[22rem]",
            "data-ndekoui-autoplay": demo.autoplay_mark(),
            "data-ndekoui-kept-height": demo.kept_mark(),
            onmounted: move |event| demo.on_mounted(event),
            NightsCard {
                nights: nights(),
                goal_minutes: GOAL_MINUTES,
                selected_id: current,
                on_select: move |next: String| selected_id.set(next),
                note: "Sample week",
                pressed_id,
            }
            LiveRegion { message }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
