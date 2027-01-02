use gpui::{ClickEvent, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{CheckIcon, TriangleAlertIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{Plan, Zoom, plan_named, replaced, span_text};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

const FIRST_DAY: i64 = 21067;

const DAYS: i64 = 28;

const TEAM: [(&str, &str); 3] = [
    ("Nils Weber", "var(--series-1)"),
    ("Pia Lund", "var(--series-2)"),
    ("Jules Okafor", "var(--series-4)"),
];

const PLANS: [Plan; 6] = [
    Plan::new("ground", "Level the ground", 0, 4)
        .by("Nils Weber")
        .color("var(--series-1)"),
    Plan::new("frame", "Raise the frame", 3, 6)
        .by("Nils Weber")
        .color("var(--series-1)"),
    Plan::new("glass", "Fit the glass", 9, 5)
        .by("Pia Lund")
        .color("var(--series-2)"),
    Plan::new("water", "Lay the water pipe", 7, 4)
        .by("Jules Okafor")
        .color("var(--series-4)"),
    Plan::new("beds", "Build six beds", 14, 6)
        .by("Pia Lund")
        .color("var(--series-2)"),
    Plan::new("soil", "Bring in the soil", 20, 4)
        .by("Jules Okafor")
        .color("var(--series-4)"),
];

fn shared_days_of(plans: &[Plan], who: &str) -> usize {
    let own: Vec<&Plan> = plans.iter().filter(|plan| plan.who == who).collect();
    let is_shared = |day: &i64| {
        let busy = own
            .iter()
            .filter(|plan| (plan.start..plan.end()).contains(day));
        busy.count() > 1
    };
    (0..DAYS).filter(is_shared).count()
}

fn load_text_of(shared: usize) -> String {
    match shared {
        0 => "No clash".to_string(),
        _ => format!("Booked twice on {}", count_of(shared, "day", None)),
    }
}

fn load_tone_of(shared: usize) -> Look {
    if shared > 0 {
        return Look::new()
            .text_color(theme().warning_foreground)
            .flex()
            .items_center()
            .gap_1()
            .text_xs()
            .line_height(rems(1.0))
            .tabular();
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_center()
        .gap_1()
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
}

fn news_of(plans: &[Plan], id: Option<&str>) -> String {
    let plan = id.and_then(|id| plan_named(plans, id));
    let Some(plan) = plan else {
        return "Drag a bar to move it, or its right edge to change its length.".to_string();
    };
    let span = span_text(FIRST_DAY, plan);
    let length = count_of(plan.length as usize, "day", None);
    format!("{}: {span}, {length}", plan.name)
}

struct Mate {
    key: Key,
    who: &'static str,
    color: &'static str,
    shared: usize,
}

component!(Mate);

impl Mate {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            who: "",
            color: "",
            shared: 0,
        }
    }

    pub fn who(mut self, who: &'static str) -> Self {
        self.who = who;
        self
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }

    pub fn shared(mut self, shared: usize) -> Self {
        self.shared = shared;
        self
    }
}

impl RenderOnce for Mate {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            who, color, shared, ..
        } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap_2p5()
                    .rounded(theme().radius_xl)
                    .p_2p5(),
            )
            .child(
                Avatar::new()
                    .look(Look::new().size_7().flex_shrink_0())
                    .seed(who),
            )
            .child(
                div()
                    .look(Look::new().min_w_0())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().truncate()).child(who))
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().bg(css_color(color)),
                                        Look::new().size_2().flex_shrink_0().rounded_full(),
                                    ]))
                                    .data("aria-hidden", true),
                            ),
                    )
                    .child(
                        div()
                            .look(load_tone_of(shared))
                            .map(|parent| {
                                if shared > 0 {
                                    return parent.child(
                                        TriangleAlertIcon::new()
                                            .look(Look::new().size_3().flex_shrink_0()),
                                    );
                                }
                                parent.child(
                                    CheckIcon::new().look(Look::new().size_3().flex_shrink_0()),
                                )
                            })
                            .child(load_text_of(shared)),
                    ),
            )
    }
}

pub struct Gantt03 {
    key: Key,
}

component!(Gantt03);
ndekoui_gpui::default_new!(Gantt03);

#[allow(dead_code)]
impl Gantt03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Gantt03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plans = use_signal(window, cx, || PLANS.to_vec());
        let past = use_signal(window, cx, Vec::<Vec<Plan>>::new);
        let touched = use_signal(window, cx, || None::<&'static str>);
        let on_grab = use_callback(window, cx, {
            let past = past.clone();
            let plans = plans.clone();
            move |_: ()| {
                let current = plans.peek().clone();
                let is_new = past.peek().last() != Some(&current);
                if is_new {
                    past.write().push(current);
                }
            }
        });
        let on_change = use_callback(window, cx, {
            let plans = plans.clone();
            let touched = touched.clone();
            move |changed: Plan| {
                let next = replaced(&plans.peek(), changed);
                plans.set(next);
                touched.set(Some(changed.id));
            }
        });
        let on_select = use_callback(window, cx, {
            let touched = touched.clone();
            move |id: &'static str| touched.set(Some(id))
        });
        let undo = {
            let past = past.clone();
            let plans = plans.clone();
            move |_: ClickEvent| {
                let current = plans.peek().clone();
                let mut before = past.write().pop();
                if before.as_ref() == Some(&current) {
                    before = past.write().pop();
                }
                if let Some(before) = before {
                    plans.set(before);
                }
            }
        };
        let can_undo = past.read().iter().any(|saved| *saved != *plans.read());
        let news = news_of(&plans.read(), touched());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Greenhouse plan")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Greenhouse, four weeks"),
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
                                    .child(news),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(!can_undo)
                            .focusable_when_disabled(true)
                            .on_click(undo)
                            .child(UndoIcon::new())
                            .child("Undo"),
                    ),
            )
            .child(
                GanttChart::new(plans())
                    .label("Greenhouse jobs")
                    .first(FIRST_DAY)
                    .days(DAYS)
                    .zoom(Zoom::Day)
                    .when_some(touched(), |parent, selected| parent.selected(selected))
                    .on_select(move |event| on_select.call(event))
                    .on_grab(move |event| on_grab.call(event))
                    .on_change(move |event| on_change.call(event)),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_2().sm(|look| look.grid_cols(3)))
                    .role(Role::List)
                    .aria_label("Team")
                    .children(TEAM.into_iter().map(|(who, color)| {
                        Mate::new()
                            .key(who)
                            .who(who)
                            .color(color)
                            .shared(shared_days_of(&plans.read(), who))
                    })),
            )
    }
}
