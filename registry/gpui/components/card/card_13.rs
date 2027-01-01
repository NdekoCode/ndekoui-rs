use gpui::{Empty, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::number_format::NumberFormatOptions;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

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
    pub day: &'static str,
    pub day_name: &'static str,
    pub minutes: u32,
    pub bedtime: &'static str,
}

const DEFAULT_MAX_HOURS: u32 = 10;

const LIGHT_PX: f64 = 10.0;

const LIGHT_GAP_PX: f64 = 4.0;

const FILL_STEP_MS: u32 = 45;

const TWO_DIGITS: NumberFormatOptions = NumberFormatOptions {
    minimum_integer_digits: Some(2),
    ..NumberFormatOptions::new()
};

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn column_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .flex_col()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .px_1p5()
        .py_1p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .below_container(px(256.0), |look| look.flex_1().px_0())
}

fn glow_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .inset_0()
        .rounded_full()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
}

fn glow_off_look() -> Look {
    Look::new().scale(0.5).opacity(0.0)
}

fn glow_on_look() -> Look {
    Look::new().scale(1.0).opacity(1.0)
}

fn glow_part_look() -> Look {
    Look::new().scale(1.0).opacity(0.5)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LightLevel {
    Off,
    Part,
    Full,
}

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

fn base_tone_of(level: LightLevel) -> Look {
    match level {
        LightLevel::Off => Look::new().bg(theme().foreground.opacity(0.07)),
        LightLevel::Part => Look::new().bg(theme().foreground.opacity(0.15)),
        LightLevel::Full => Look::new().bg(theme().foreground.opacity(0.25)),
    }
}

fn glow_tone_of(level: LightLevel) -> Look {
    match level {
        LightLevel::Off => glow_off_look(),
        LightLevel::Part => glow_part_look(),
        LightLevel::Full => glow_on_look(),
    }
}

fn glow_of(level: LightLevel, is_picked: bool) -> Look {
    if is_picked {
        return glow_tone_of(level);
    }
    glow_off_look()
}

fn fill_delay_of(hour: u32, is_picked: bool) -> Look {
    if !is_picked {
        return Look::new().transition_delay(0);
    }
    let steps = hour - 1;
    let delay = steps * FILL_STEP_MS;
    Look::new().transition_delay(delay as u64)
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

fn day_tone_of(is_picked: bool) -> Look {
    if is_picked {
        return Look::new().font_weight(FontWeight::MEDIUM);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn tab_stop_of(is_picked: bool) -> i32 {
    if is_picked {
        return 0;
    }
    -1
}

#[derive(Clone)]
struct Light {
    hour: u32,
    base_look: Look,
    glow_style: Look,
    glow_look: Look,
}

fn light_of(minutes: u32, hour: u32, is_picked: bool) -> Light {
    let level = level_of(minutes, hour);
    let base_tone = base_tone_of(level);
    let base_look = cn([Look::new().relative().size_2p5().rounded_full(), base_tone]);
    let glow_style = fill_delay_of(hour, is_picked);
    let glow = glow_of(level, is_picked);
    let own_glow_look = cn([glow_look(), glow]);
    Light {
        hour,
        base_look,
        glow_style,
        glow_look: own_glow_look,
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

struct NightColumn {
    key: Key,
    night: Night,
    hours: Vec<u32>,
    label: String,
    is_picked: bool,
    is_pressed: bool,
    on_select: EventHandler<String>,
    on_mounted: EventHandler<FocusHandle>,
}

component!(NightColumn);

impl NightColumn {
    #[track_caller]
    pub fn new(night: Night, hours: Vec<u32>) -> Self {
        Self {
            key: Key::here(),
            night,
            hours,
            label: String::new(),
            is_picked: false,
            is_pressed: false,
            on_select: Callback::new(|_| {}),
            on_mounted: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn on_mounted(mut self, on_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_mounted = Callback::new(on_mounted);
        self
    }
}

impl RenderOnce for NightColumn {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            night,
            hours,
            label,
            is_picked,
            is_pressed,
            on_select,
            on_mounted,
            ..
        } = self;

        let quiet = pressed_quiet_of(is_pressed);
        let looks = cn([column_look(), quiet]);
        let tab_stop = tab_stop_of(is_picked);
        let day_tone = day_tone_of(is_picked);
        let lights = lights_of(night.minutes, &hours, is_picked);
        let night_id = night.id;
        html::button()
            .look(looks)
            .role(Role::RadioButton)
            .aria_checked(is_picked)
            .aria_label(label)
            .tabindex(tab_stop)
            .on_click(move |_| on_select.call(night_id.to_string()))
            .on_mounted(move |event: FocusHandle| on_mounted.call(event))
            .child(
                div()
                    .look(Look::new().flex().flex_col_reverse().gap_1())
                    .data("aria-hidden", true)
                    .children(lights.into_iter().map(|light| {
                        div()
                            .id(light.hour.to_string())
                            .look(light.base_look.clone())
                            .child(
                                div().look(cn([light.glow_style.clone(), light.glow_look.clone()])),
                            )
                    })),
            )
            .child(
                div()
                    .look(day_tone)
                    .data("aria-hidden", true)
                    .child(night.day),
            )
    }
}

fn keep_column(columns: &mut Vec<Option<FocusHandle>>, index: usize, element: FocusHandle) {
    let needed = index + 1;
    if columns.len() < needed {
        columns.resize(needed, None);
    }
    columns[index] = Some(element);
}

fn index_of(nights: &[Night], night_id: &str) -> Option<usize> {
    nights.iter().position(|night| night.id == night_id)
}

struct NightsCard {
    key: Key,
    nights: Vec<Night>,
    goal_minutes: u32,
    selected_id: String,
    on_select: EventHandler<String>,
    max_hours: Option<u32>,
    note: Option<String>,
    pressed_id: Option<String>,
    look: Option<Look>,
}

component!(NightsCard);

impl NightsCard {
    #[track_caller]
    pub fn new(nights: Vec<Night>) -> Self {
        Self {
            key: Key::here(),
            nights,
            goal_minutes: 0,
            selected_id: String::new(),
            on_select: Callback::new(|_| {}),
            max_hours: None,
            note: None,
            pressed_id: None,
            look: None,
        }
    }

    pub fn goal_minutes(mut self, goal_minutes: u32) -> Self {
        self.goal_minutes = goal_minutes;
        self
    }

    pub fn selected_id(mut self, selected_id: impl Into<String>) -> Self {
        self.selected_id = selected_id.into();
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(String) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }

    pub fn max_hours(mut self, max_hours: u32) -> Self {
        self.max_hours = Some(max_hours);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn pressed_id(mut self, pressed_id: impl Into<String>) -> Self {
        self.pressed_id = Some(pressed_id.into());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for NightsCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            nights,
            goal_minutes,
            selected_id,
            on_select,
            max_hours,
            note,
            pressed_id,
            look,
            ..
        } = self;

        let columns = use_signal(window, cx, Vec::<Option<FocusHandle>>::new);
        let max_hours = max_hours.unwrap_or(DEFAULT_MAX_HOURS);
        let hours: Vec<u32> = (1..=max_hours).collect();
        let step = LIGHT_PX + LIGHT_GAP_PX;
        let half_gap = LIGHT_GAP_PX / 2.0;
        let goal = f64::from(goal_minutes);
        let goal_hours = goal / 60.0;
        let goal_top = goal_hours * step;
        let goal_rise = goal_top - half_gap;
        let goal_style = Look::new().bottom(px(goal_rise as f32));
        let goal_label = span_of(goal);
        let average_minutes = average_of(&nights);
        let average = span_of(average_minutes);
        let Some(selected_index) = index_of(&nights, &selected_id) else {
            return Empty.into_any_element();
        };
        let selected = nights[selected_index].clone();
        let night_ids: Vec<&'static str> = nights.iter().map(|night| night.id).collect();
        let pressed = pressed_id.unwrap_or_default();
        let pick_with_arrows = {
            let columns = columns.clone();
            let on_select = on_select.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                let direction = side_step_of(&key);
                if direction == 0 {
                    return;
                }
                prevent_default();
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
                    control::focus(&column);
                });
            }
        };
        let minutes = f64::from(selected.minutes);
        let slept = duration_of(minutes);
        let slept_hours = slept.hours as f64;
        let slept_rest = slept.rest as f64;
        let goal_line = goal_line_of(selected.minutes, goal_minutes);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([Look::new().container().w_full().gap_4().p_5(), caller_looks]);
        let goal_line_style = goal_style.clone();
        let shown_goal_label = goal_label.clone();
        Card::new()
            .look(looks)
            .role(Role::Group)
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_baseline()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_baseline().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Sleep"),
                            )
                            .when_some(note, |parent, text| {
                                parent.child(
                                    SampleNote::new().look(Look::new().truncate()).text(text),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("Average {average}")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .relative()
                                    .mt_1p5()
                                    .h(rems(8.5))
                                    .flex_shrink_0()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .whitespace_nowrap()
                                    .tabular(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(Look::new().invisible()).child(goal_label))
                            .child(
                                div()
                                    .look(cn([
                                        goal_style,
                                        Look::new().absolute().left_0().translate_y(relative(0.5)),
                                    ]))
                                    .child(shown_goal_label),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .justify_between(),
                            )
                            .role(Role::RadioGroup)
                            .aria_label("Night")
                            .on_key_down(pick_with_arrows)
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .pointer_events_none()
                                            .absolute()
                                            .left_0()
                                            .right_0()
                                            .top_1p5()
                                            .h(rems(8.5)),
                                    )
                                    .data("aria-hidden", true)
                                    .child(
                                        div().look(cn([
                                            goal_line_style,
                                            Look::new()
                                                .hairline_t()
                                                .border_color(theme().foreground.opacity(0.35))
                                                .absolute()
                                                .left_0()
                                                .right_0()
                                                .border_dashed(),
                                        ])),
                                    ),
                            )
                            .children(nights.iter().enumerate().map(|(index, night)| {
                                NightColumn::new(night.clone(), hours.clone())
                                    .key(night.id)
                                    .label(spoken_night_of(night, goal_minutes))
                                    .is_picked(night.id == selected.id)
                                    .is_pressed(night.id == pressed)
                                    .on_select({
                                        let on_select = on_select.clone();
                                        move |event| on_select.call(event)
                                    })
                                    .on_mounted({
                                        let columns = columns.clone();
                                        move |element: FocusHandle| {
                                            let mut kept = columns.write();
                                            keep_column(&mut kept, index, element);
                                        }
                                    })
                            })),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_end()
                            .justify_between()
                            .gap_3()
                            .below_container(px(288.0), |look| {
                                look.flex_col().items_start().gap_2()
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(Swap::new().swap_key(selected.id).content({
                                        let selected = selected.clone();
                                        move || selected.day_name
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .text_size(px(28.0))
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .data("aria-hidden", true)
                                    .child(MotionNumber::new().value(slept_hours).suffix("h"))
                                    .child(
                                        MotionNumber::new()
                                            .look(Look::new().ml_1p5())
                                            .value(slept_rest)
                                            .suffix("m")
                                            .format(TWO_DIGITS),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .items_end()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .below_container(px(288.0), |look| look.items_start()),
                            )
                            .child(
                                html::inline()
                                    .look(Look::new().tabular())
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child("Lights out "),
                                    )
                                    .child(
                                        Swap::new()
                                            .swap_key(selected.id)
                                            .content(move || selected.bedtime),
                                    ),
                            )
                            .child(
                                WordRoll::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .text(goal_line),
                            ),
                    ),
            )
            .into_any_element()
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

pub struct Card13 {
    key: Key,
}

component!(Card13);
ndekoui_gpui::default_new!(Card13);

#[allow(dead_code)]
impl Card13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected_id = use_signal(window, cx, || LAST_NIGHT_ID.to_string());
        let (pressed, press) = use_press::<String>(window, cx);
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(2200.0, {
                    let press = press.clone();
                    move || press.call("wed".to_string())
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set("wed".to_string())
                }),
                AutoplayStep::new(2200.0, {
                    let press = press.clone();
                    move || press.call("thu".to_string())
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set("thu".to_string())
                }),
                AutoplayStep::new(2200.0, {
                    let press = press.clone();
                    move || press.call("sat".to_string())
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set("sat".to_string())
                }),
                AutoplayStep::new(2200.0, move || press.call(LAST_NIGHT_ID.to_string())),
                AutoplayStep::new(PRESS_LEAD, {
                    let selected_id = selected_id.clone();
                    move || selected_id.set(LAST_NIGHT_ID.to_string())
                }),
            ],
            AutoplayOptions::new().loop_after(400.0),
        );
        let current = selected_id();
        let announcement = announcement_of(&current);
        let is_autoplaying = demo.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let pressed_id = pressed();
        div()
            .look(cn([
                Look::new().min_h(rems(19.5)).w_full().max_w(rems(22.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                NightsCard::new(nights())
                    .goal_minutes(GOAL_MINUTES)
                    .selected_id(current)
                    .on_select(move |next: String| selected_id.set(next))
                    .note("Sample week")
                    .when_some(pressed_id, |parent, pressed_id| {
                        parent.pressed_id(pressed_id)
                    }),
            )
            .child(LiveRegion::new().message(message))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
