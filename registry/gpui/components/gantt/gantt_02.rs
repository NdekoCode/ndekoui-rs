use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{
    Plan, Zoom, day_text, is_too_early, plan_named, pushed, replaced,
};
use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::switch::Switch;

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

const FIRST_DAY: i64 = 20913;

const DAYS: i64 = 42;

const PLANS: [Plan; 7] = [
    Plan::new("script", "Finish the script", 0, 6).color("var(--series-3)"),
    Plan::new("places", "Find the places", 6, 5)
        .color("var(--series-3)")
        .after(&["script"]),
    Plan::new("cast", "Choose the cast", 6, 8)
        .color("var(--series-3)")
        .after(&["script"]),
    Plan::new("shoot", "Shoot, five days", 14, 5)
        .color("var(--series-1)")
        .after(&["places", "cast"]),
    Plan::new("cut", "First cut", 20, 8)
        .color("var(--series-2)")
        .after(&["shoot"]),
    Plan::new("music", "Record the music", 21, 5)
        .color("var(--series-5)")
        .after(&["shoot"]),
    Plan::new("mix", "Mix and colours", 28, 6)
        .color("var(--series-2)")
        .after(&["cut", "music"]),
];

fn early_count_of(plans: &[Plan]) -> usize {
    let early = plans.iter().filter(|plan| is_too_early(plans, **plan));
    early.count()
}

fn last_day_of(plans: &[Plan]) -> i64 {
    let ends = plans.iter().map(|plan| plan.end());
    let end = ends.max().unwrap_or(1);
    end - 1
}

fn applied(plans: &[Plan], changed: Plan, pushes: bool) -> Vec<Plan> {
    let next = replaced(plans, changed);
    if pushes {
        return pushed(&next);
    }
    next
}

fn shifted(plans: &[Plan], id: &str, by: i64, pushes: bool) -> Vec<Plan> {
    let Some(plan) = plan_named(plans, id) else {
        return plans.to_vec();
    };
    applied(plans, plan.moved(by, DAYS), pushes)
}

fn order_text_of(early: usize) -> String {
    match early {
        0 => "Every step waits for the ones before it.".to_string(),
        1 => "1 step starts before the one it needs is finished.".to_string(),
        _ => format!("{early} steps start before the ones they need are finished."),
    }
}

fn order_tone_of(early: usize) -> Look {
    if early > 0 {
        return Look::new()
            .text_color(theme().destructive_ink)
            .text_xs()
            .line_height(rems(1.0));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .text_xs()
        .line_height(rems(1.0))
}

fn selected_text_of(plans: &[Plan], id: &str) -> String {
    let Some(plan) = plan_named(plans, id) else {
        return String::new();
    };
    let length = count_of(plan.length as usize, "day", None);
    let start = day_text(FIRST_DAY, plan.start);
    format!("{}: {length} from {start}", plan.name)
}

pub struct Gantt02 {
    key: Key,
}

component!(Gantt02);
ndekoui_gpui::default_new!(Gantt02);

#[allow(dead_code)]
impl Gantt02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Gantt02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plans = use_signal(window, cx, || PLANS.to_vec());
        let pushes = use_signal(window, cx, || true);
        let selected = use_signal(window, cx, || "cast");
        let on_select = use_callback(window, cx, {
            let selected = selected.clone();
            move |id: &'static str| selected.set(id)
        });
        let on_change = use_callback(window, cx, {
            let plans = plans.clone();
            let pushes = pushes.clone();
            move |changed: Plan| {
                let next = applied(&plans.peek(), changed, *pushes.peek());
                plans.set(next);
            }
        });
        let shift = {
            let plans = plans.clone();
            let pushes = pushes.clone();
            let selected = selected.clone();
            move |by: i64| {
                let next = shifted(&plans.peek(), *selected.peek(), by, *pushes.peek());
                plans.set(next);
            }
        };
        let early = early_count_of(&plans.read());
        let last_day = day_text(FIRST_DAY, last_day_of(&plans.read()));
        let selected_text = selected_text_of(&plans.read(), selected());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Film schedule")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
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
                                    .child("Short film, The Salt Road"),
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
                                    .child(format!("Ready on {last_day}")),
                            ),
                    )
                    .child(
                        html::label()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                Switch::new()
                                    .checked(pushes())
                                    .on_checked_change(move |next: bool| pushes.set(next)),
                            )
                            .child("Push the steps that follow"),
                    ),
            )
            .child(
                GanttChart::new(plans())
                    .label("Steps of the film")
                    .first(FIRST_DAY)
                    .days(DAYS)
                    .zoom(Zoom::Week)
                    .selected(selected())
                    .on_select(move |event| on_select.call(event))
                    .on_change(move |event| on_change.call(event)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2().px_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(12.0))
                                    .truncate()
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(selected_text),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click({
                                let shift = shift.clone();
                                move |_| shift(-1)
                            })
                            .child("One day earlier"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| shift(1))
                            .child("One day later"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_8()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(div().look(order_tone_of(early)).child(order_text_of(early)))
                    .when(early > 0, |parent| {
                        parent.child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .on_click(move |_| {
                                    let next = pushed(&plans.peek());
                                    plans.set(next);
                                })
                                .child("Put in order"),
                        )
                    }),
            )
    }
}
