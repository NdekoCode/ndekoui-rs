use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{AlarmClockIcon, PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::time_picker::{HourCycle, TimePicker, time_text_of};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(28.0))
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .absolute()
        .top_1_2()
        .size_2p5()
        .translate(relative(-0.5), relative(-0.5))
        .rounded_full()
        .transition(Moves::SIZE | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.scale(0.0))
}

const NOW: u16 = 13 * 60 + 20;

const DAY: u16 = 24 * 60;

const FIRST_DOSES: [u16; 3] = [8 * 60, 14 * 60, 21 * 60 + 30];

const MOST: usize = 6;

const CLOSE_GAP: u16 = 180;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Dose {
    id: u32,
    time: Option<u16>,
}

fn first_doses() -> Vec<Dose> {
    let doses = FIRST_DOSES.into_iter().zip(1..);
    let doses = doses.map(|(time, id)| Dose {
        id,
        time: Some(time),
    });
    doses.collect()
}

fn with_one_more(doses: &[Dose]) -> Vec<Dose> {
    let highest = doses.iter().map(|dose| dose.id).max();
    let mut next = doses.to_vec();
    next.push(Dose {
        id: highest.unwrap_or_default() + 1,
        time: None,
    });
    next
}

fn times_of(doses: &[Dose]) -> Vec<u16> {
    let mut times: Vec<u16> = doses.iter().filter_map(|dose| dose.time).collect();
    times.sort_unstable();
    times
}

fn next_text_of(doses: &[Dose]) -> String {
    let times = times_of(doses);
    let Some(first) = times.first().copied() else {
        return "No reminder is set.".to_string();
    };
    let today = times.iter().find(|time| **time > NOW).copied();
    let Some(next) = today else {
        return format!(
            "Next one tomorrow at {}.",
            time_text_of(first, HourCycle::Twelve)
        );
    };
    let wait = next - NOW;
    format!("Next one in {} h {}.", wait / 60, wait % 60)
}

fn warning_of(doses: &[Dose], dose: Dose) -> Option<String> {
    let time = dose.time?;
    let others = doses.iter().filter(|other| other.id != dose.id);
    let mut times = others.filter_map(|other| other.time);
    let near = times.find(|other| other.abs_diff(time) < CLOSE_GAP)?;
    let other = time_text_of(near, HourCycle::Twelve);
    Some(format!("Less than 3 hours from {other}"))
}

fn place_of(time: u16) -> Look {
    let share = f64::from(time) / f64::from(DAY) * 100.0;
    Look::new().left(relative(share as f32 / 100.0))
}

pub struct TimePicker03 {
    key: Key,
}

component!(TimePicker03);
ndekoui_gpui::default_new!(TimePicker03);

#[allow(dead_code)]
impl TimePicker03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TimePicker03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let doses = use_signal(window, cx, first_doses);
        let next_text = next_text_of(&doses.read());
        let is_full = doses.read().len() >= MOST;
        let is_empty = doses.read().is_empty();
        let set_time = {
            let doses = doses.clone();
            move |id: u32, time: Option<u16>| {
                let mut listed = doses.write();
                let found = listed.iter_mut().find(|dose| dose.id == id);
                if let Some(dose) = found {
                    dose.time = time;
                }
            }
        };
        let add = {
            let doses = doses.clone();
            move |_: ClickEvent| {
                let next = with_one_more(&doses.read());
                doses.set(next);
            }
        };
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Medicine reminders")
            .child(
                div()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Eye drops, left eye"),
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
                            .child(format!(
                                "It is {}. {next_text}",
                                time_text_of(NOW, HourCycle::Twelve)
                            )),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .relative()
                            .mx_1()
                            .h_1()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .child(
                        div().look(cn([
                            Look::new()
                                .bg(theme().foreground.opacity(0.5))
                                .absolute()
                                .top_neg_1p5()
                                .bottom_neg_1p5()
                                .w_px(),
                            place_of(NOW),
                        ])),
                    )
                    .children(doses.cloned().into_iter().filter_map(|dose| {
                        if let Some(time) = dose.time {
                            return Some(
                                div()
                                    .id(dose.id.to_string())
                                    .look(cn([dot_look(), place_of(time)])),
                            );
                        }
                        None
                    })),
            )
            .when(is_empty, |parent| {
                parent.child(
                    EmptyState::new()
                        .title("No reminder left")
                        .description("Add a time and the phone rings then.")
                        .icon(AlarmClockIcon::new().into_any_element()),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(doses.cloned().into_iter().map(|dose| {
                        div()
                            .id(dose.id.to_string())
                            .look(
                                Look::new()
                                    .flex()
                                    .items_end()
                                    .gap_2()
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                TimePicker::new()
                                    .look(Look::new().min_w_0().flex_1())
                                    .label("Reminder")
                                    .when_some(dose.time, |parent, value| parent.value(value))
                                    .hour_cycle(HourCycle::Twelve)
                                    .when_some(
                                        warning_of(&doses.read(), dose),
                                        |parent, description| parent.description(description),
                                    )
                                    .on_value_change({
                                        let dose = dose.clone();
                                        let set_time = set_time.clone();
                                        move |next: Option<u16>| set_time(dose.id, next)
                                    }),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().mt_6().flex_shrink_0().self_start())
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Remove this reminder")
                                    .on_click({
                                        let doses = doses.clone();
                                        move |_| doses.write().retain(|listed| listed.id != dose.id)
                                    })
                                    .child(XIcon::new()),
                            )
                    })),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .disabled(is_full)
                    .on_click(add)
                    .child(PlusIcon::new())
                    .child("Add a reminder"),
            )
    }
}
