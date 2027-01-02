use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::switch::Switch;

use super::parts::looks::{bar_look, card_look, fact_name_look, ms_text_of};

#[derive(Clone)]
struct Measure {
    name: &'static str,
    before: f64,
    after: f64,
    unit: &'static str,
}

const MEASURES: [Measure; 4] = [
    Measure {
        name: "Time",
        before: 18.4,
        after: 11.2,
        unit: "s",
    },
    Measure {
        name: "Tokens",
        before: 9.6,
        after: 7.1,
        unit: "k",
    },
    Measure {
        name: "Tool calls",
        before: 6.0,
        after: 4.0,
        unit: "",
    },
    Measure {
        name: "Stops missed",
        before: 1.0,
        after: 2.0,
        unit: "",
    },
];

#[derive(Clone)]
struct Step {
    name: &'static str,
    before: Option<u32>,
    after: Option<u32>,
    note: &'static str,
}

const STEPS: [Step; 7] = [
    Step {
        name: "Read the request",
        before: Some(2100),
        after: Some(2050),
        note: "The same words came back both times.",
    },
    Step {
        name: "List the orders",
        before: Some(640),
        after: Some(660),
        note: "The same 41 orders.",
    },
    Step {
        name: "Measure the roads, all at once",
        before: Some(3000),
        after: None,
        note: "It failed in the first run. The second run knows the limit.",
    },
    Step {
        name: "Measure the roads in two halves",
        before: Some(2600),
        after: Some(2400),
        note: "The same 820 distances.",
    },
    Step {
        name: "Order the stops",
        before: Some(5700),
        after: Some(3100),
        note: "The second run skipped the opening hours of two customers.",
    },
    Step {
        name: "Check the opening hours",
        before: None,
        after: Some(900),
        note: "New in the second run, it found two stops that would be missed.",
    },
    Step {
        name: "Write the summary",
        before: Some(3200),
        after: Some(2100),
        note: "Shorter, and it names the two missed stops.",
    },
];

const LONGEST_MS: f64 = 5700.0;

const SMALL_CHANGE: f64 = 0.1;

fn row_look() -> Look {
    Look::new()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Fr(1.0), Track::Auto])
        .items_center()
        .gap_x_4()
        .gap_y_2()
        .px_4()
        .py_3()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.inset_ring(px(2.0), theme().ring.opacity(0.4)))
        .sm(|look| look.grid_columns(&[Track::Rem(13.0), Track::Fr(1.0), Track::Rem(5.0)]))
}

fn track_fill_look() -> Look {
    Look::new().block().h_1p5().origin(0.0, 0.5).rounded_full()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Change {
    Same,
    Faster,
    Slower,
    Gone,
    New,
}

fn change_of(step: &Step) -> Change {
    let (Some(before), Some(after)) = (step.before, step.after) else {
        if step.after.is_some() {
            return Change::New;
        }
        return Change::Gone;
    };
    let ratio = f64::from(after) / f64::from(before) - 1.0;
    if ratio.abs() < SMALL_CHANGE {
        return Change::Same;
    }
    if ratio < 0.0 {
        return Change::Faster;
    }
    Change::Slower
}

fn change_variant_of(change: Change) -> BadgeVariant {
    match change {
        Change::Same => BadgeVariant::Outline,
        Change::Faster => BadgeVariant::Success,
        Change::Slower => BadgeVariant::Warning,
        Change::Gone => BadgeVariant::Secondary,
        Change::New => BadgeVariant::Info,
    }
}

fn change_text_of(step: &Step) -> String {
    let (Some(before), Some(after)) = (step.before, step.after) else {
        if step.after.is_some() {
            return "New".to_string();
        }
        return "Gone".to_string();
    };
    let percent = (f64::from(after) / f64::from(before) - 1.0) * 100.0;
    signed_text_of(percent)
}

fn signed_text_of(percent: f64) -> String {
    let rounded = percent.round();
    if rounded > 0.0 {
        return format!("+{rounded}%");
    }
    format!("{rounded}%")
}

fn bar_style_of(time: Option<u32>) -> Look {
    let share = f64::from(time.unwrap_or_default()) / LONGEST_MS;
    let width = share * 100.0;
    Look::new().w(relative(width as f32 / 100.0))
}

fn time_text_of(time: Option<u32>) -> String {
    match time {
        Some(time) => ms_text_of(time),
        None => "Absent".to_string(),
    }
}

fn measure_text_of(value: f64, unit: &str) -> String {
    let is_whole = value.fract() == 0.0;
    let mut number = format!("{value:.1}");
    if is_whole {
        number = format!("{value:.0}");
    }
    if unit.is_empty() {
        return number;
    }
    format!("{number} {unit}")
}

fn measure_change_of(measure: &Measure) -> String {
    let percent = (measure.after / measure.before - 1.0) * 100.0;
    signed_text_of(percent)
}

fn measure_look_of(measure: &Measure) -> Look {
    if measure.after <= measure.before {
        return Look::new()
            .text_color(theme().success_foreground)
            .text_xs()
            .line_height(rems(1.0))
            .font_weight(FontWeight::MEDIUM)
            .tabular();
    }
    Look::new()
        .text_color(theme().destructive_ink)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn shown_steps(only_changes: bool) -> Vec<usize> {
    let indexes = 0..STEPS.len();
    indexes
        .filter(|index| !only_changes || change_of(&STEPS[*index]) != Change::Same)
        .collect()
}

fn toggled(open: Option<usize>, index: usize) -> Option<usize> {
    Some(index).filter(|index| open != Some(*index))
}

fn legend_dot_of(is_after: bool) -> Look {
    if is_after {
        return Look::new().bg(theme().primary).size_2().rounded_full();
    }
    Look::new()
        .bg(theme().foreground.opacity(0.25))
        .size_2()
        .rounded_full()
}

pub struct Trace06 {
    key: Key,
}

component!(Trace06);
ndekoui_gpui::default_new!(Trace06);

#[allow(dead_code)]
impl Trace06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trace06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let only_changes = use_signal(window, cx, || true);
        let open = use_signal(window, cx, || Some(4_usize));
        let toggle = {
            let open = open.clone();
            move |index: usize| {
                let current = *open.peek();
                open.set(toggled(current, index));
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("Two runs compared")
            .child(
                div()
                    .look(bar_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Run 18 and run 19"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .gap_3()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .role(Role::List)
                            .data("aria-hidden", true)
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(div().look(legend_dot_of(false)))
                                    .child("Run 18"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(div().look(legend_dot_of(true)))
                                    .child("Run 19"),
                            ),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .flex()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Changes only")
                            .child(
                                Switch::new()
                                    .checked(*only_changes.read())
                                    .on_checked_change({
                                        let only_changes = only_changes.clone();
                                        move |next: bool| only_changes.set(next)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .grid()
                            .grid_cols(2)
                            .gap_x_4()
                            .gap_y_4()
                            .p_4()
                            .sm(|look| look.grid_cols(4)),
                    )
                    .children((0..MEASURES.len()).map(|index| {
                        div()
                            .id(index)
                            .look(Look::new().flex().flex_col())
                            .child(div().look(fact_name_look()).child(MEASURES[index].name))
                            .child(
                                div()
                                    .look(Look::new().flex().items_baseline().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .tabular(),
                                            )
                                            .child(measure_text_of(
                                                MEASURES[index].after,
                                                MEASURES[index].unit,
                                            )),
                                    )
                                    .child(
                                        div()
                                            .look(measure_look_of(&MEASURES[index]))
                                            .child(measure_change_of(&MEASURES[index])),
                                    ),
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
                                        "was {}",
                                        measure_text_of(
                                            MEASURES[index].before,
                                            MEASURES[index].unit
                                        )
                                    )),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Steps")
                    .children(shown_steps(*only_changes.read()).into_iter().map(|index| {
                        div()
                            .id(index)
                            .look(
                                Look::new()
                                    .hairline_b()
                                    .border_color(theme().border)
                                    .transition(Moves::OPACITY, 200, Curve::Default)
                                    .last(|look| look.border_b_0())
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .child(
                                html::button()
                                    .look(row_look())
                                    .aria_expanded(*open.read() == Some(index))
                                    .on_click({
                                        let index = index.clone();
                                        let toggle = toggle.clone();
                                        move |_| toggle(index)
                                    })
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(STEPS[index].name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .col_span(2)
                                                    .flex()
                                                    .flex_col()
                                                    .gap_1()
                                                    .max_sm(|look| look.order(3))
                                                    .sm(|look| look.col_span(1)),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_2())
                                                    .child(
                                                        div().look(Look::new().flex_1()).child(
                                                            div().look(cn([
                                                                cn([
                                                                    track_fill_look(),
                                                                    Look::new().bg(theme()
                                                                        .foreground
                                                                        .opacity(0.25)),
                                                                ]),
                                                                bar_style_of(STEPS[index].before),
                                                            ])),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .w(rems(3.5))
                                                                    .text_right()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(time_text_of(
                                                                STEPS[index].before,
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().items_center().gap_2())
                                                    .child(div().look(Look::new().flex_1()).child(
                                                        div().look(cn([
                                                            cn([
                                                                track_fill_look(),
                                                                Look::new().bg(theme().primary),
                                                            ]),
                                                            bar_style_of(STEPS[index].after),
                                                        ])),
                                                    ))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .w(rems(3.5))
                                                                    .text_right()
                                                                    .text_xs()
                                                                    .line_height(rems(1.0))
                                                                    .tabular(),
                                                            )
                                                            .child(time_text_of(
                                                                STEPS[index].after,
                                                            )),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div().look(Look::new().flex().justify_end()).child(
                                            Badge::new()
                                                .variant(change_variant_of(change_of(
                                                    &STEPS[index],
                                                )))
                                                .child(change_text_of(&STEPS[index])),
                                        ),
                                    ),
                            )
                            .child(
                                Fold::new().open(*open.read() == Some(index)).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .px_4()
                                                .pb_3()
                                                .text_size(px(13.0)),
                                        )
                                        .child(STEPS[index].note),
                                ),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .hairline_t()
                            .border_color(theme().border)
                            .px_4()
                            .py_2p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Illustrative figures"),
            )
    }
}
