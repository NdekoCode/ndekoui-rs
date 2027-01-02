use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::ClockIcon;
use ndekoui_gpui::prelude::*;

use crate::components::kanban::parts::board::{
    KanbanBoard, KanbanZone, Landing, lane_look, lanes_look,
};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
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

#[derive(Clone, Copy, Debug, PartialEq)]
struct Job {
    id: &'static str,
    bike: &'static str,
    work: &'static str,
    owner: &'static str,
    promised: &'static str,
}

const JOBS: [Job; 7] = [
    Job {
        id: "job-1",
        bike: "Green city bike",
        work: "Brake pads and a new cable",
        owner: "Tove Lind",
        promised: "Today, 17:00",
    },
    Job {
        id: "job-2",
        bike: "Folding bike",
        work: "Hinge is loose",
        owner: "Omar Sall",
        promised: "Tomorrow",
    },
    Job {
        id: "job-3",
        bike: "Cargo bike with box",
        work: "Puncture, back wheel",
        owner: "Ines Rocha",
        promised: "Today, 15:30",
    },
    Job {
        id: "job-4",
        bike: "Road bike, 56 cm",
        work: "Gears jump under load",
        owner: "Kai Brandt",
        promised: "Thursday",
    },
    Job {
        id: "job-5",
        bike: "Child's bike, red",
        work: "Raise the saddle, check chain",
        owner: "Lena Moss",
        promised: "Friday",
    },
    Job {
        id: "job-6",
        bike: "Touring bike",
        work: "Full service",
        owner: "Per Holm",
        promised: "Ready since Monday",
    },
    Job {
        id: "job-7",
        bike: "Old tandem",
        work: "New tyres, both wheels",
        owner: "Ana Vidal",
        promised: "Friday",
    },
];

const STAGES: [(&str, &str, &str, &str); 3] = [
    ("waiting", "Waiting", "var(--series-3)", "Nobody is waiting"),
    (
        "stand",
        "On the stand",
        "var(--series-1)",
        "The stand is free",
    ),
    ("ready", "Ready", "var(--series-2)", "Nothing to pick up"),
];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("waiting", &["job-2", "job-4", "job-5", "job-7"]),
        Zone::new("stand", &["job-1", "job-3"]),
        Zone::new("ready", &["job-6"]),
    ]
}

fn job_of(id: &str) -> Job {
    let found = JOBS.into_iter().find(|job| job.id == id);
    found.unwrap_or(JOBS[0])
}

fn stage_label_of(id: &str) -> &'static str {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1).unwrap_or_default()
}

fn ready_text_of(zones: &[Zone]) -> String {
    let count = cards_in(zones, "ready").len();
    match count {
        0 => "No bike to pick up".to_string(),
        _ => format!("{} to pick up", count_of(count, "bike", None)),
    }
}

fn moved_text_of(landing: Option<&Landing>) -> String {
    let Some(landing) = landing else {
        return "Drag a card, or focus it and press Space.".to_string();
    };
    let bike = job_of(&landing.card).bike;
    let stage = stage_label_of(&landing.to);
    format!("{bike}: {stage}")
}

fn job_face(id: String) -> AnyElement {
    let job = job_of(&id);
    div()
        .look(Look::new().flex().flex_col().gap_2())
        .child(
            div()
                .look(Look::new().min_w_0())
                .child(
                    div()
                        .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                        .child(job.bike),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(job.work),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(Avatar::new().look(Look::new().size_5()).seed(job.owner))
                .child(
                    div()
                        .look(Look::new().min_w_0().truncate())
                        .child(job.owner),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .ml_auto()
                                .flex()
                                .flex_shrink_0()
                                .items_center()
                                .gap_1()
                                .tabular(),
                        )
                        .child(ClockIcon::new().look(Look::new().size_3()))
                        .child(job.promised),
                ),
        )
        .into_any_element()
}

pub struct Kanban01 {
    key: Key,
}

component!(Kanban01);
ndekoui_gpui::default_new!(Kanban01);

#[allow(dead_code)]
impl Kanban01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let last = use_signal(window, cx, || None::<Landing>);
        let label_of = use_callback(window, cx, |id: String| job_of(&id).bike.to_string());
        let zone_label_of = use_callback(window, cx, |id: String| stage_label_of(&id).to_string());
        let face = use_callback(window, cx, job_face);
        let on_drop = use_callback(window, cx, {
            let last = last.clone();
            move |landing: Landing| last.set(Some(landing))
        });
        let undo = {
            let last = last.clone();
            let zones = zones.clone();
            move |_: ClickEvent| {
                if let Some(landing) = std::mem::take(&mut *last.write()) {
                    zones.set(landing.before);
                }
            }
        };
        let ready_text = ready_text_of(&zones.read());
        let moved_text = moved_text_of(last.read().as_ref());
        let has_last = last.read().is_some();
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Repair board")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Harbour Cycles, repairs"),
                    )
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
                            .child(ready_text),
                    ),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .on_drop(move |event| on_drop.call(event))
                .child(div().look(lanes_look()).children(STAGES.into_iter().map(
                    |(id, title, color, empty)| {
                        KanbanZone::new()
                            .key(id)
                            .look(lane_look())
                            .id(id)
                            .empty(empty)
                            .header(
                                LaneHead::new()
                                    .title(title)
                                    .color(color)
                                    .count(cards_in(&zones.read(), id).len())
                                    .into_any_element(),
                            )
                    },
                ))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(moved_text),
                    )
                    .when(has_last, |parent| {
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(undo)
                                .child("Undo the move"),
                        )
                    }),
            )
    }
}
