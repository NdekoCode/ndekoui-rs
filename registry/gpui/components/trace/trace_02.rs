use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BotIcon, BrainIcon, Icon, PlugIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::switch::Switch;

use super::parts::looks::{bar_look, card_look, fact_name_look, fact_value_look, ms_text_of};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Agent,
    Model,
    Tool,
}

#[derive(Clone)]
struct Step {
    name: &'static str,
    kind: Kind,
    parent: Option<usize>,
    time: u32,
    tokens: u32,
    has_failed: bool,
    received: &'static str,
    returned: &'static str,
}

const STEPS: [Step; 8] = [
    Step {
        name: "Plan the week of deliveries",
        kind: Kind::Agent,
        parent: None,
        time: 18_400,
        tokens: 9_640,
        has_failed: false,
        received: "Plan next week for one van. Nobody waits after nine.",
        returned: "Five routes, 41 stops, one customer moved to Tuesday.",
    },
    Step {
        name: "Read the request",
        kind: Kind::Model,
        parent: Some(0),
        time: 2_100,
        tokens: 1_180,
        has_failed: false,
        received: "The request and the list of tools.",
        returned: "Look up the orders first, then the roads.",
    },
    Step {
        name: "List the orders",
        kind: Kind::Tool,
        parent: Some(0),
        time: 640,
        tokens: 0,
        has_failed: false,
        received: "{ \"from\": \"Monday\", \"to\": \"Friday\" }",
        returned: "41 orders for 23 customers.",
    },
    Step {
        name: "Draw the routes",
        kind: Kind::Agent,
        parent: Some(0),
        time: 11_900,
        tokens: 6_320,
        has_failed: false,
        received: "41 orders, one van, 60 loaves at most per trip.",
        returned: "Five routes, the longest takes 96 minutes.",
    },
    Step {
        name: "Measure the roads",
        kind: Kind::Tool,
        parent: Some(3),
        time: 3_000,
        tokens: 0,
        has_failed: true,
        received: "{ \"stops\": 41 }",
        returned: "Too many stops in one call, the limit is 25.",
    },
    Step {
        name: "Measure the roads in two halves",
        kind: Kind::Tool,
        parent: Some(3),
        time: 2_600,
        tokens: 0,
        has_failed: false,
        received: "{ \"stops\": 21 }, { \"stops\": 20 }",
        returned: "820 distances.",
    },
    Step {
        name: "Order the stops",
        kind: Kind::Model,
        parent: Some(3),
        time: 5_700,
        tokens: 6_320,
        has_failed: false,
        received: "820 distances and the opening hours.",
        returned: "Pinecrest School moves to Tuesday, the rest fits.",
    },
    Step {
        name: "Write the summary",
        kind: Kind::Model,
        parent: Some(0),
        time: 3_200,
        tokens: 2_140,
        has_failed: false,
        received: "Five routes and one change.",
        returned: "Five routes, 41 stops, one customer moved to Tuesday.",
    },
];

fn row_look() -> Look {
    Look::new()
        .flex()
        .min_h_9()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-current=true", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
}

fn icon_box_look() -> Look {
    Look::new()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_3p5())
}

fn text_box_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .rounded(theme().radius_lg)
        .p_3()
        .text_size(px(13.0))
}

fn icon_of(kind: Kind) -> Icon {
    match kind {
        Kind::Agent => BotIcon,
        Kind::Model => BrainIcon,
        Kind::Tool => PlugIcon,
    }
}

fn kind_name_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Agent => "Agent",
        Kind::Model => "Model",
        Kind::Tool => "Tool",
    }
}

fn icon_look_of(step: &Step) -> Look {
    if step.has_failed {
        return Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink);
    }
    match step.kind {
        Kind::Agent => Look::new()
            .bg(theme().primary.opacity(0.12))
            .text_color(theme().primary_ink),
        Kind::Model => Look::new()
            .bg(theme().info.opacity(0.1))
            .text_color(theme().info_foreground),
        Kind::Tool => Look::new()
            .bg(theme().foreground.opacity(0.06))
            .text_color(theme().muted_foreground),
    }
}

fn depth_of(index: usize) -> usize {
    match STEPS[index].parent {
        Some(parent) => 1 + depth_of(parent),
        None => 0,
    }
}

fn guides_of(index: usize) -> std::ops::Range<usize> {
    0..depth_of(index)
}

fn visible_steps(only_tools: bool) -> Vec<usize> {
    let indexes = 0..STEPS.len();
    indexes
        .filter(|index| !only_tools || STEPS[*index].kind == Kind::Tool)
        .collect()
}

fn tokens_text_of(tokens: u32) -> String {
    if tokens == 0 {
        return "None".to_string();
    }
    let thousands = tokens / 1000;
    let rest = tokens % 1000;
    if thousands == 0 {
        return rest.to_string();
    }
    format!("{thousands},{rest:03}")
}

fn current_of(is_current: bool) -> Option<&'static str> {
    is_current.then_some("true")
}

pub struct Trace02 {
    key: Key,
}

component!(Trace02);
ndekoui_gpui::default_new!(Trace02);

#[allow(dead_code)]
impl Trace02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trace02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lit = use_signal(window, cx, || 4_usize);
        let only_tools = use_signal(window, cx, || false);
        div()
            .look(cn([card_look(), Look::new().max_w(rems(56.0))]))
            .role(Role::Region)
            .aria_label("Agent run")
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
                            .child("Agent run"),
                    )
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Success)
                            .child("Finished"),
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
                            .child("18.40 s, 9,640 tokens, illustrative"),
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
                            .child("Tools only")
                            .child(
                                Switch::new()
                                    .checked(*only_tools.read())
                                    .on_checked_change({
                                        let only_tools = only_tools.clone();
                                        move |next: bool| only_tools.set(next)
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().md(|look| {
                        look.min_h_96()
                            .grid_columns(&[Track::Fr(1.0), Track::Rem(18.0)])
                    }))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_px().p_2())
                            .role(Role::List)
                            .aria_label("Steps")
                            .children(visible_steps(*only_tools.read()).into_iter().map(|index| {
                                div().id(index).child(
                                    html::button()
                                        .look(row_look())
                                        .when_some(
                                            current_of(*lit.read() == index),
                                            |parent, text| parent.aria_current(text),
                                        )
                                        .on_click({
                                            let index = index.clone();
                                            let lit = lit.clone();
                                            move |_| lit.set(index)
                                        })
                                        .when(!*only_tools.read(), |parent| {
                                            parent.children(guides_of(index).map(|guide| {
                                                div()
                                                    .id(guide)
                                                    .look(
                                                        Look::new()
                                                            .border_color(theme().border)
                                                            .ml_3()
                                                            .h_9()
                                                            .w_1p5()
                                                            .flex_shrink_0()
                                                            .border_l_1(),
                                                    )
                                                    .data("aria-hidden", true)
                                            }))
                                        })
                                        .child(
                                            div()
                                                .look(cn([
                                                    icon_box_look(),
                                                    icon_look_of(&STEPS[index]),
                                                ]))
                                                .data("aria-hidden", true)
                                                .child(
                                                    (icon_of(STEPS[index].kind))
                                                        .draw()
                                                        .into_any_element(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1().truncate())
                                                .child(STEPS[index].name),
                                        )
                                        .when(STEPS[index].has_failed, |parent| {
                                            parent.child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Destructive)
                                                    .child("Failed"),
                                            )
                                        })
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex_shrink_0()
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(ms_text_of(STEPS[index].time)),
                                        ),
                                )
                            })),
                    )
                    .children([*lit.read()].into_iter().map(|index| {
                        div()
                            .id(index)
                            .look(
                                Look::new()
                                    .hairline_t()
                                    .border_color(theme().border)
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .transition(Moves::OPACITY, 150, Curve::Default)
                                    .md(|look| look.hairline_l().border_t_0())
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .role(Role::Complementary)
                            .aria_label("Step")
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(kind_name_of(STEPS[index].kind)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .balance(),
                                            )
                                            .child(STEPS[index].name),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().grid().grid_cols(2).gap_3())
                                    .child(
                                        div()
                                            .child(div().look(fact_name_look()).child("Time"))
                                            .child(
                                                div()
                                                    .look(fact_value_look())
                                                    .child(ms_text_of(STEPS[index].time)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .child(div().look(fact_name_look()).child("Tokens"))
                                            .child(
                                                div()
                                                    .look(fact_value_look())
                                                    .child(tokens_text_of(STEPS[index].tokens)),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .h_6()
                                                    .items_center()
                                                    .justify_between(),
                                            )
                                            .child(div().look(fact_name_look()).child("Received"))
                                            .child(
                                                CopyButton::new()
                                                    .text(STEPS[index].received)
                                                    .label("Copy what it received"),
                                            ),
                                    )
                                    .child(
                                        div().look(text_box_look()).child(STEPS[index].received),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1p5())
                                    .child(div().look(fact_name_look()).child("Returned"))
                                    .child(
                                        div()
                                            .look(cn([
                                                text_box_look(),
                                                result_look_of(STEPS[index].has_failed),
                                            ]))
                                            .child(STEPS[index].returned),
                                    ),
                            )
                    })),
            )
    }
}

fn result_look_of(has_failed: bool) -> Look {
    if has_failed {
        return Look::new()
            .bg(theme().destructive.opacity(0.1))
            .text_color(theme().destructive_ink);
    }
    Look::new()
}
