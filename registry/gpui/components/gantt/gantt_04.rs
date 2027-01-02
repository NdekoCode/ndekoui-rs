use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::gantt::parts::chart::GanttChart;
use crate::components::gantt::parts::plan::{
    Plan, Zoom, day_text, earliest_start, plan_named, replaced,
};
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::slider::Slider;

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

fn stone_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_xl)
        .p_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
}

fn gem_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .size_3()
        .flex_shrink_0()
        .rotate(45.0)
        .rounded(px(2.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

const FIRST_DAY: i64 = 20878;

const DAYS: i64 = 84;

const TODAY: i64 = 36;

const WHOLE: u32 = 100;

const PLANS: [Plan; 8] = [
    Plan::new("rules", "Write the rules", 0, 18)
        .color("var(--series-1)")
        .progress(100),
    Plan::new("tests", "Test with six groups", 14, 20)
        .color("var(--series-1)")
        .progress(80),
    Plan::milestone("frozen", "Rules are final", 34)
        .color("var(--series-1)")
        .after(&["rules", "tests"]),
    Plan::new("cards", "Draw 54 cards", 20, 26)
        .color("var(--series-5)")
        .progress(45),
    Plan::new("box", "Box and booklet", 34, 14)
        .color("var(--series-5)")
        .progress(5),
    Plan::milestone("files", "Files to the printer", 50)
        .color("var(--series-5)")
        .after(&["cards", "box"]),
    Plan::new("print", "Print 500 copies", 51, 24)
        .color("var(--series-2)")
        .after(&["files"]),
    Plan::milestone("launch", "Evening at the shop", 78)
        .color("var(--series-2)")
        .after(&["print"]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pace {
    Waiting,
    Behind,
    OnTrack,
    Finished,
}

impl Pace {
    fn label(self) -> &'static str {
        match self {
            Self::Waiting => "Not started",
            Self::Behind => "Behind",
            Self::OnTrack => "On track",
            Self::Finished => "Finished",
        }
    }

    fn tone(self) -> BadgeVariant {
        match self {
            Self::Waiting => BadgeVariant::Secondary,
            Self::Behind => BadgeVariant::Warning,
            Self::OnTrack => BadgeVariant::Info,
            Self::Finished => BadgeVariant::Success,
        }
    }
}

fn expected_of(plan: Plan) -> u32 {
    let passed = (TODAY - plan.start).clamp(0, plan.length);
    let share = passed as f64 / plan.length as f64;
    (share * f64::from(WHOLE)).round() as u32
}

fn pace_of(plan: Plan) -> Pace {
    if plan.progress >= WHOLE {
        return Pace::Finished;
    }
    let expected = expected_of(plan);
    if plan.progress < expected {
        return Pace::Behind;
    }
    if plan.progress == 0 {
        return Pace::Waiting;
    }
    Pace::OnTrack
}

fn stones_of(plans: &[Plan]) -> Vec<Plan> {
    let stones = plans.iter().filter(|plan| plan.is_milestone);
    stones.copied().collect()
}

fn needed_progress_of(plans: &[Plan], stone: Plan) -> u32 {
    let needed = stone.after.iter().filter_map(|id| plan_named(plans, id));
    let progress = needed.map(|plan| plan.progress);
    progress.min().unwrap_or(WHOLE)
}

fn is_reached(plans: &[Plan], stone: Plan) -> bool {
    needed_progress_of(plans, stone) >= WHOLE
}

fn stone_text_of(plans: &[Plan], stone: Plan) -> String {
    let date = day_text(FIRST_DAY, stone.start);
    if is_reached(plans, stone) {
        return format!("Reached, planned for {date}");
    }
    let late = TODAY - stone.start;
    if late > 0 {
        return format!("Was due on {date}");
    }
    let spare = stone.start - earliest_start(plans, stone);
    let margin = count_of(spare as usize, "day", None);
    format!("{date}, {margin} of margin")
}

fn gem_style_of(plans: &[Plan], stone: Plan) -> Option<Look> {
    let is_filled = is_reached(plans, stone);
    is_filled.then(|| Look::new().bg(css_color(stone.color)))
}

fn stone_ring_of(is_selected: bool) -> Look {
    if is_selected {
        return Look::new().ring_color(theme().primary.opacity(0.5));
    }
    Look::new()
}

fn with_progress(plans: &[Plan], id: &str, progress: f64) -> Vec<Plan> {
    let Some(plan) = plan_named(plans, id) else {
        return plans.to_vec();
    };
    let progress = progress.round() as u32;
    replaced(plans, plan.progress(progress))
}

struct ProgressPanel {
    key: Key,
    plan: Plan,
    on_progress: EventHandler<f64>,
}

component!(ProgressPanel);

impl ProgressPanel {
    #[track_caller]
    pub fn new(plan: Plan) -> Self {
        Self {
            key: Key::here(),
            plan,
            on_progress: Callback::new(|_| {}),
        }
    }

    pub fn on_progress(mut self, on_progress: impl Fn(f64) + 'static) -> Self {
        self.on_progress = Callback::new(on_progress);
        self
    }
}

impl RenderOnce for ProgressPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            plan, on_progress, ..
        } = self;

        let pace = pace_of(plan);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3(),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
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
                    .child(Badge::new().variant(pace.tone()).child(pace.label())),
            )
            .child(
                Slider::new()
                    .value(vec![f64::from(plan.progress)])
                    .step(5.0)
                    .thumb_labels(vec!["Progress of the selected work".to_string()])
                    .on_value_change(move |next: Vec<f64>| {
                        let progress = next.first().copied().unwrap_or_default();
                        on_progress.call(progress);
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
                    .child(format!(
                        "{}% done, {}% planned by today",
                        plan.progress,
                        expected_of(plan)
                    )),
            )
    }
}

pub struct Gantt04 {
    key: Key,
}

component!(Gantt04);
ndekoui_gpui::default_new!(Gantt04);

#[allow(dead_code)]
impl Gantt04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Gantt04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plans = use_signal(window, cx, || PLANS.to_vec());
        let selected = use_signal(window, cx, || "tests");
        let on_select = use_callback(window, cx, {
            let selected = selected.clone();
            move |id: &'static str| selected.set(id)
        });
        let shown = plan_named(&plans.read(), selected());
        let shown = shown.filter(|plan| !plan.is_milestone);
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Board game plan")
            .child(
                div()
                    .look(Look::new().px_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Lanterns, a board game"),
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
                GanttChart::new(plans())
                    .label("Work and milestones")
                    .first(FIRST_DAY)
                    .days(DAYS)
                    .zoom(Zoom::Week)
                    .today(TODAY)
                    .selected(selected())
                    .on_select(move |event| on_select.call(event)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .items_start()
                            .gap_3()
                            .md(|look| look.grid_cols(2)),
                    )
                    .map(|parent| {
                        if let Some(plan) = shown {
                            return parent
                                .child(
                                    ProgressPanel::new(plan)
                                        .on_progress(move |progress: f64| {
                                            let next = with_progress(&plans.peek(), plan.id, progress);
                                            plans.set(next);
                                        }),
                                );
                        }
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .p_3()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        "A milestone is reached when the work before it is finished. Select a bar to update its progress.",
                                    ),
                            )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .aria_label("Milestones")
                            .children(
                                stones_of(&plans.read())
                                    .into_iter()
                                    .map(|stone| {
                                        div()
                                            .id(stone.id)
                                            .child(
                                                html::button()
                                                    .look(
                                                        cn([stone_look(), stone_ring_of(selected() == stone.id)]),
                                                    )
                                                    .aria_pressed(selected() == stone.id)
                                                    .on_click({
                                                        let selected = selected.clone();
                                                        let stone = stone.clone();
                                                        move |_| selected.set(stone.id)
                                                    })
                                                    .child(
                                                        div()
                                                            .look(
                                                                cn([
                                                                    gem_style_of(&plans.read(), stone).unwrap_or_default(),
                                                                    gem_look(),
                                                                ]),
                                                            )
                                                            .data("aria-hidden", true),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(Look::new().min_w_0().flex_1())
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .block()
                                                                            .truncate()
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::MEDIUM),
                                                                    )
                                                                    .child(stone.name),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .block()
                                                                            .truncate()
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(stone_text_of(&plans.read(), stone)),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new().text_xs().line_height(rems(1.0)).tabular(),
                                                            )
                                                            .child(
                                                                format!("{}%", needed_progress_of(& plans.read(), stone)),
                                                            ),
                                                    ),
                                            )
                                    }),
                            ),
                    ),
            )
    }
}
