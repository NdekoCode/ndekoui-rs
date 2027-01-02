use gpui::{ClickEvent, Role};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::timeline::{
    Timeline, TimelineContent, TimelineDate, TimelineHeader, TimelineIndicator, TimelineItem,
    TimelineSeparator, TimelineTitle,
};

use super::parts::dates::day_label_of;
use super::parts::markers::{marker_look, marker_rail_look, marker_row_look};
use super::parts::step_state::{StepStateNote, current_step_of, step_state_of};

#[derive(Clone)]
struct OnboardingStep {
    day: &'static str,
    title: &'static str,
    detail: &'static str,
}

const FIRST_WEEK: [OnboardingStep; 4] = [
    OnboardingStep {
        day: "2026-11-09",
        title: "Laptop and accounts",
        detail: "Collect your laptop and sign in to mail, chat and the tracker.",
    },
    OnboardingStep {
        day: "2026-11-10",
        title: "Ship a small fix",
        detail: "Pick a starter issue and take it through review with your buddy.",
    },
    OnboardingStep {
        day: "2026-11-12",
        title: "Sit in on a client call",
        detail: "Join the Oatfield weekly and write up the notes.",
    },
    OnboardingStep {
        day: "2026-11-13",
        title: "First week review",
        detail: "Thirty minutes with your lead on what worked and what was missing.",
    },
];

const STEP_COUNT: u32 = 4;

const DONE_AT_START: u32 = 2;

fn circle_look() -> Look {
    Look::new()
        .text_color(theme().primary_foreground)
        .scale(0.9)
        .group_data("timeline-item", "aria-current=step", |look| {
            look.border_color(theme().foreground.opacity(0.4))
        })
        .group_data("timeline-item", "completed", |look| {
            look.bg(theme().primary).scale(1.0)
        })
}

fn check_stroke_look() -> Look {
    Look::new()
        .opacity(0.0)
        .transition(Moves::SIZE | Moves::OPACITY, 150, Curve::OutStrong)
        .stroke_dash(&[1.0])
        .stroke_offset(1.0)
        .group_data("timeline-item", "completed", |look| {
            look.opacity(1.0)
                .transition_delay(100)
                .transition_duration(300)
                .stroke_offset(0.0)
        })
}

fn circle_looks() -> Look {
    cn([marker_look(), circle_look()])
}

struct DrawnCheck {
    key: Key,
}

component!(DrawnCheck);

impl DrawnCheck {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DrawnCheck {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        paint::vector(12.0, 12.0)
            .look(Look::new().size_3p5())
            .data("aria-hidden", true)
            .shape(
                paint::path("M2.75 6.25 5 8.5l4.25-4.75")
                    .look(cn([
                        Look::new().stroke_width(px(1.75)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                        check_stroke_look(),
                    ]))
                    .attribute("pathLength", "1")
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            )
    }
}

fn progress_label_of(done_count: u32) -> String {
    format!("{done_count} of {STEP_COUNT} steps done")
}

fn action_label_of(is_complete: bool) -> &'static str {
    if is_complete {
        return "Start over";
    }
    "Mark next step done"
}

fn onboarding_step_of(
    onboarding_step: &'static OnboardingStep,
    step: u32,
    done_count: u32,
) -> AnyElement {
    let state = step_state_of(step, done_count);
    let current = current_step_of(state);
    let day_label = day_label_of(onboarding_step.day);
    TimelineItem::new()
        .key(onboarding_step.title)
        .look(marker_row_look())
        .step(step)
        .role(Role::ListItem)
        .when_some(current, |parent, text| parent.aria_current(text))
        .child(
            TimelineHeader::new()
                .child(
                    TimelineIndicator::new()
                        .look(circle_looks())
                        .child(DrawnCheck::new()),
                )
                .child(TimelineSeparator::new().look(marker_rail_look()))
                .child(
                    TimelineDate::new()
                        .look(Look::new().mt_1())
                        .child(day_label),
                )
                .child(
                    TimelineTitle::new()
                        .child(onboarding_step.title)
                        .child(StepStateNote::new(state)),
                ),
        )
        .child(TimelineContent::new().child(onboarding_step.detail))
        .into_any_element()
}

pub struct Timeline05 {
    key: Key,
}

component!(Timeline05);
ndekoui_gpui::default_new!(Timeline05);

#[allow(dead_code)]
impl Timeline05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Timeline05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let done_count = use_signal(window, cx, || DONE_AT_START);
        let notice = use_signal(window, cx, String::new);
        let count = done_count();
        let is_complete = count == STEP_COUNT;
        let progress_label = progress_label_of(count);
        let action_label = action_label_of(is_complete);
        let done_value = f64::from(count);
        let advance = {
            let count = count.clone();
            let notice = notice.clone();
            move |_: ClickEvent| {
                if is_complete {
                    done_count.set(0);
                    notice.set("Checklist cleared".to_string());
                    return;
                }
                let index = count as usize;
                let finished = &FIRST_WEEK[index];
                let next_count = count + 1;
                let next_progress = progress_label_of(next_count);
                done_count.set(next_count);
                notice.set(format!("{} done. {next_progress}", finished.title));
            }
        };
        div()
            .look(
                Look::new()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_4(),
            )
            .child(
                Timeline::new()
                    .look(Look::new().var("marker", rems(1.5)))
                    .value(count)
                    .role(Role::List)
                    .aria_label("Your first week at Mossline")
                    .children(
                        FIRST_WEEK
                            .iter()
                            .zip(1u32..)
                            .map(|(onboarding_step, step)| {
                                onboarding_step_of(onboarding_step, step, count)
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_x_3()
                            .gap_y_2(),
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
                            .child(WordRoll::new().text(progress_label).value(done_value)),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(advance)
                            .child(WordRoll::new().text(action_label)),
                    ),
            )
            .child(LiveRegion::new().message(notice()))
    }
}
