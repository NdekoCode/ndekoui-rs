use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{Plan, Zoom, day_text, plan_named, span_text};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::segments::{Segment, Segments};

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

const FIRST_DAY: i64 = 20878;

const DAYS: i64 = 98;

const TODAY: i64 = 24;

const PLANS: [Plan; 7] = [
    Plan::new("strip", "Strip the old room", 0, 8)
        .by("Tomas Reyes")
        .color("var(--series-4)")
        .progress(100),
    Plan::new("wiring", "Wiring and pipes", 7, 14)
        .by("Hana Suzuki")
        .color("var(--series-1)")
        .progress(100),
    Plan::new("floor", "Oak floor", 21, 10)
        .by("Tomas Reyes")
        .color("var(--series-4)")
        .progress(40),
    Plan::new("counter", "Build the counter", 28, 18)
        .by("Ravi Menon")
        .color("var(--series-2)")
        .progress(15),
    Plan::new("permit", "Kitchen inspection", 45, 3)
        .by("Clara Voss")
        .color("var(--series-3)"),
    Plan::new("paint", "Paint and lights", 49, 13)
        .by("Hana Suzuki")
        .color("var(--series-1)"),
    Plan::new("trial", "Trial evenings", 70, 15)
        .by("Clara Voss")
        .color("var(--series-5)"),
];

fn zooms() -> Vec<Segment> {
    let zooms = Zoom::ALL.map(|zoom| Segment::new(zoom.label(), zoom.label()));
    zooms.to_vec()
}

fn when_text_of(plan: Plan) -> String {
    let until = plan.start - TODAY;
    let left = plan.end() - TODAY;
    if left <= 0 {
        return "Finished".to_string();
    }
    if until > 0 {
        return format!("Starts in {}", count_of(until as usize, "day", None));
    }
    format!("{} left", count_of(left as usize, "day", None))
}

struct PlanLine {
    key: Key,
    plan: Plan,
}

component!(PlanLine);

impl PlanLine {
    #[track_caller]
    pub fn new(plan: Plan) -> Self {
        Self {
            key: Key::here(),
            plan,
        }
    }
}

impl RenderOnce for PlanLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { plan, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_10()
                    .items_center()
                    .gap_2p5()
                    .px_1(),
            )
            .child(
                Avatar::new()
                    .look(Look::new().size_8().flex_shrink_0())
                    .seed(plan.who),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(plan.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{}, {}", plan.who, span_text(FIRST_DAY, plan))),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().child(format!("{}% done", plan.progress)))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(when_text_of(plan)),
                    ),
            )
    }
}

pub struct Gantt01 {
    key: Key,
}

component!(Gantt01);
ndekoui_gpui::default_new!(Gantt01);

#[allow(dead_code)]
impl Gantt01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Gantt01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zoom = use_signal(window, cx, Zoom::default);
        let selected = use_signal(window, cx, || "floor");
        let on_select = use_callback(window, cx, {
            let selected = selected.clone();
            move |id: &'static str| selected.set(id)
        });
        let shown = plan_named(&PLANS, selected());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Works calendar")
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
                                    .child("Corner café, the works"),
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
                                    .child(format!("Today is {}", day_text(FIRST_DAY, TODAY))),
                            ),
                    )
                    .child(
                        Segments::new()
                            .label("Scale of the calendar")
                            .value(zoom().label())
                            .segments(zooms())
                            .on_value_change({
                                let zoom = zoom.clone();
                                move |next: String| zoom.set(Zoom::from_label(&next))
                            }),
                    ),
            )
            .child(
                GanttChart::new(PLANS.to_vec())
                    .label("Works from March to June")
                    .first(FIRST_DAY)
                    .days(DAYS)
                    .zoom(zoom())
                    .today(TODAY)
                    .selected(selected())
                    .on_select(move |event| on_select.call(event)),
            )
            .when_some(shown, |parent, plan| parent.child(PlanLine::new(plan)))
    }
}
