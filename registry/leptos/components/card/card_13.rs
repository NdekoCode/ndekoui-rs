use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::card::Card;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::deck::wrap_index;
use super::parts::keys::side_step_of;
use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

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

#[component]
fn NightColumn(
    night: Night,
    hours: Vec<u32>,
    label: String,
    #[prop(into)] is_picked: Signal<bool>,
    #[prop(into)] is_pressed: Signal<bool>,
    #[prop(into)] on_pick: Callback<()>,
) -> impl IntoView {
    let minutes = night.minutes;
    let classes = move || {
        let pressed = is_pressed.get();
        let quiet = pressed_quiet_of(pressed);
        cn(&[COLUMN, quiet])
    };
    let lights = hours
        .into_iter()
        .map(|hour| {
            let level = level_of(minutes, hour);
            let base_tone = base_tone_of(level);
            let base_class = cn(&["relative size-2.5 rounded-full", base_tone]);
            let glow_style = move || {
                let picked = is_picked.get();
                fill_delay_of(hour, picked)
            };
            let glow_class = move || {
                let picked = is_picked.get();
                let glow = glow_of(level, picked);
                cn(&[GLOW, glow])
            };
            view! {
                <span class=base_class>
                    <span style=glow_style class=glow_class></span>
                </span>
            }
        })
        .collect_view();
    let checked = move || {
        let picked = is_picked.get();
        picked.to_string()
    };
    let tab_stop = move || {
        let picked = is_picked.get();
        tab_stop_of(picked)
    };
    let day_tone = move || {
        let picked = is_picked.get();
        day_tone_of(picked)
    };
    view! {
        <button
            type="button"
            role="radio"
            aria-checked=checked
            aria-label=label
            tabindex=tab_stop
            on:click=move |_| on_pick.run(())
            class=classes
        >
            <span aria-hidden="true" class="flex flex-col-reverse gap-1">
                {lights}
            </span>
            <span aria-hidden="true" class=day_tone>
                {night.day}
            </span>
        </button>
    }
}

/// Moves the focus to the column at this place in the group the key was
/// pressed in.
fn focus_column(event: &KeyboardEvent, index: usize) {
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(group) = target.dyn_into::<Element>() else {
        return;
    };
    let Ok(columns) = group.query_selector_all("[role=\"radio\"]") else {
        return;
    };
    let Ok(position) = u32::try_from(index) else {
        return;
    };
    let Some(column) = columns.item(position) else {
        return;
    };
    let Ok(column) = column.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = column.focus();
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
    #[prop(into)] selected_id: Signal<String>,
    #[prop(into)] on_select: Callback<String>,
    /// How many hours a column holds, one light each.
    #[prop(optional)]
    max_hours: Option<u32>,
    /// Says the nights are made up. Leave it out for real ones.
    #[prop(into, optional)]
    note: Option<String>,
    /// The night a demonstration picks, shown held down.
    #[prop(into, optional)]
    pressed_id: Signal<Option<String>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let title_id = use_id();
    let max_hours = max_hours.unwrap_or(DEFAULT_MAX_HOURS);
    let hours: Vec<u32> = (1..=max_hours).collect();
    let hours = StoredValue::new(hours);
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
    let average = StoredValue::new(average);
    let nights = StoredValue::new(nights);
    let selected_index = Memo::new(move |_| {
        let current = selected_id.get();
        nights.with_value(|all| index_of(all, &current))
    });
    let has_selected = move || selected_index.with(Option::is_some);
    let selected = Memo::new(move |_| {
        let index = selected_index.get();
        let found = index.and_then(|at| nights.with_value(|all| all.get(at).cloned()));
        found.unwrap_or_default()
    });
    let pick_with_arrows = move |event: KeyboardEvent| {
        let key = event.key();
        let direction = side_step_of(&key);
        if direction == 0 {
            return;
        }
        event.prevent_default();
        let Some(index) = selected_index.get_untracked() else {
            return;
        };
        let count = nights.with_value(Vec::len);
        let from = index as isize;
        let step = direction as isize;
        let stepped_index = from + step;
        let next_index = wrap_index(stepped_index, count);
        let next = nights.with_value(|all| all.get(next_index).map(|night| night.id));
        let Some(next_id) = next else {
            return;
        };
        on_select.run(next_id.to_string());
        focus_column(&event, next_index);
    };
    let swap_key = Signal::derive(move || selected.with(|night| night.id.to_string()));
    let day_name = move || selected.with(|night| night.day_name);
    let bedtime = move || selected.with(|night| night.bedtime);
    let slept_hours = Signal::derive(move || {
        let minutes = selected.with(|night| f64::from(night.minutes));
        let slept = duration_of(minutes);
        let hours = slept.hours;
        hours as f64
    });
    let slept_rest = Signal::derive(move || {
        let minutes = selected.with(|night| f64::from(night.minutes));
        let slept = duration_of(minutes);
        let rest = slept.rest;
        rest as f64
    });
    let goal_line = Signal::derive(move || {
        let minutes = selected.with(|night| night.minutes);
        goal_line_of(minutes, goal_minutes)
    });
    let classes = move || {
        let caller_classes = class.get().unwrap_or_default();
        cn(&["@container w-full gap-4 p-5", &caller_classes])
    };
    let columns = move || {
        nights.with_value(|all| {
            all.iter()
                .map(|night| {
                    let night_id = night.id;
                    let label = spoken_night_of(night, goal_minutes);
                    let is_picked =
                        Signal::derive(move || selected.with(|shown| shown.id == night_id));
                    let is_pressed = Signal::derive(move || {
                        pressed_id.with(|pressed| pressed.as_deref() == Some(night_id))
                    });
                    let night_hours = hours.get_value();
                    let pick = Callback::new(move |()| on_select.run(night_id.to_string()));
                    view! {
                        <NightColumn
                            night=night.clone()
                            hours=night_hours
                            label=label
                            is_picked=is_picked
                            is_pressed=is_pressed
                            on_pick=pick
                        />
                    }
                })
                .collect_view()
        })
    };
    let title_id = StoredValue::new(title_id);
    let note = StoredValue::new(note);
    let goal_style = StoredValue::new(goal_style);
    let goal_label = StoredValue::new(goal_label);
    view! {
        <Show when=has_selected>
            <Card
                attr:role="group"
                attr:aria-labelledby=title_id.get_value()
                class=Signal::derive(classes)
            >
                <div class="flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1">
                    <div class="flex min-w-0 items-baseline gap-2">
                        <h3 id=title_id.get_value() class="text-sm font-medium">
                            "Sleep"
                        </h3>
                        {note
                            .get_value()
                            .map(|text| view! { <SampleNote text=text class="truncate" /> })}
                    </div>
                    <p class="text-muted-foreground text-xs tabular-nums">
                        "Average " {average.get_value()}
                    </p>
                </div>
                <div class="flex items-start gap-2">
                    <div
                        aria-hidden="true"
                        class="text-muted-foreground relative mt-1.5 h-[8.5rem] shrink-0 text-xs whitespace-nowrap tabular-nums"
                    >
                        <span class="invisible">{goal_label.get_value()}</span>
                        <span
                            style=goal_style.get_value()
                            class="absolute start-0 translate-y-1/2"
                        >
                            {goal_label.get_value()}
                        </span>
                    </div>
                    <div
                        role="radiogroup"
                        aria-label="Night"
                        on:keydown=pick_with_arrows
                        class="relative flex min-w-0 flex-1 justify-between"
                    >
                        <div
                            aria-hidden="true"
                            class="pointer-events-none absolute inset-x-0 top-1.5 h-[8.5rem]"
                        >
                            <span
                                style=goal_style.get_value()
                                class="hairline-t border-foreground/35 absolute inset-x-0 border-dashed"
                            ></span>
                        </div>
                        {columns}
                    </div>
                </div>
                <div class="flex items-end justify-between gap-3 @max-2xs:flex-col @max-2xs:items-start @max-2xs:gap-2">
                    <div class="min-w-0">
                        <p class="text-muted-foreground text-xs">
                            <Swap swap_key=swap_key>{day_name}</Swap>
                        </p>
                        <p
                            aria-hidden="true"
                            class="flex items-baseline text-[28px] leading-8 font-semibold"
                        >
                            <MotionNumber value=slept_hours suffix="h" />
                            <MotionNumber
                                value=slept_rest
                                suffix="m"
                                format=TWO_DIGITS
                                class="ms-1.5"
                            />
                        </p>
                    </div>
                    <div class="flex min-w-0 flex-col items-end text-xs @max-2xs:items-start">
                        <p class="tabular-nums">
                            <span class="text-muted-foreground">"Lights out "</span>
                            <Swap swap_key=swap_key>{bedtime}</Swap>
                        </p>
                        <WordRoll text=goal_line class="text-muted-foreground" />
                    </div>
                </div>
            </Card>
        </Show>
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
pub fn Card13() -> impl IntoView {
    let selected_id = RwSignal::new(LAST_NIGHT_ID.to_string());
    let (pressed, press) = use_press::<String>();
    let steps = vec![
        AutoplayStep::new(2200.0, move || press.run("wed".to_string())),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set("wed".to_string())),
        AutoplayStep::new(2200.0, move || press.run("thu".to_string())),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set("thu".to_string())),
        AutoplayStep::new(2200.0, move || press.run("sat".to_string())),
        AutoplayStep::new(PRESS_LEAD, move || selected_id.set("sat".to_string())),
        AutoplayStep::new(2200.0, move || press.run(LAST_NIGHT_ID.to_string())),
        AutoplayStep::new(PRESS_LEAD, move || {
            selected_id.set(LAST_NIGHT_ID.to_string())
        }),
    ];
    let options = AutoplayOptions::new().loop_after(400.0);
    let demo = use_card_demo(steps, options);
    let select = Callback::new(move |next: String| selected_id.set(next));
    let message = Signal::derive(move || {
        let is_autoplaying = demo.is_autoplaying.get();
        let announcement = selected_id.with(|current| announcement_of(current));
        spoken_unless(is_autoplaying, &announcement).to_string()
    });
    view! {
        <div node_ref=demo.node_ref class="min-h-[19.5rem] w-full max-w-[22rem]">
            <NightsCard
                nights=nights()
                goal_minutes=GOAL_MINUTES
                selected_id=selected_id
                on_select=select
                note="Sample week"
                pressed_id=pressed
            />
            <LiveRegion message=message />
        </div>
    }
}
