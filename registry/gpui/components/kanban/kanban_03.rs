use gpui::Role;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{MinusIcon, PlusIcon};
use ndekoui_gpui::prelude::*;

use crate::components::kanban::parts::board::{
    KanbanBoard, KanbanZone, Landing, lane_look, lanes_look,
};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(64.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

const HIGHEST_LIMIT: usize = 6;

const CALM_LINE: &str = "A machine only takes as many jobs as its limit.";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Job {
    id: &'static str,
    name: &'static str,
    sheets: &'static str,
    paper: &'static str,
}

const JOBS: [Job; 8] = [
    Job {
        id: "print-1",
        name: "Museum floor plan",
        sheets: "2,000 sheets",
        paper: "Matt, 135 g",
    },
    Job {
        id: "print-2",
        name: "Seed catalogue",
        sheets: "850 sheets",
        paper: "Uncoated, 90 g",
    },
    Job {
        id: "print-3",
        name: "Theatre poster",
        sheets: "300 sheets",
        paper: "Gloss, 170 g",
    },
    Job {
        id: "print-4",
        name: "Ferry timetable",
        sheets: "4,200 sheets",
        paper: "Recycled, 80 g",
    },
    Job {
        id: "print-5",
        name: "Wine labels",
        sheets: "1,100 sheets",
        paper: "Adhesive, laid",
    },
    Job {
        id: "print-6",
        name: "Postcards, set of six",
        sheets: "600 sheets",
        paper: "Board, 300 g",
    },
    Job {
        id: "print-7",
        name: "School yearbook",
        sheets: "1,400 sheets",
        paper: "Silk, 115 g",
    },
    Job {
        id: "print-8",
        name: "Menu cards",
        sheets: "120 sheets",
        paper: "Cotton, 250 g",
    },
];

const STAGES: [(&str, &str, &str); 4] = [
    ("queue", "Queue", "var(--series-3)"),
    ("press", "Press", "var(--series-1)"),
    ("cutting", "Cutting", "var(--series-4)"),
    ("packed", "Packed", "var(--series-2)"),
];

type Limits = [Option<usize>; 4];

const FIRST_LIMITS: Limits = [None, Some(2), Some(2), None];

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("queue", &["print-3", "print-4", "print-8"]),
        Zone::new("press", &["print-1", "print-7"]),
        Zone::new("cutting", &["print-5"]),
        Zone::new("packed", &["print-2", "print-6"]),
    ]
}

fn job_of(id: &str) -> Job {
    let found = JOBS.into_iter().find(|job| job.id == id);
    found.unwrap_or(JOBS[0])
}

fn stage_index_of(id: &str) -> usize {
    let index = STAGES.iter().position(|stage| stage.0 == id);
    index.unwrap_or_default()
}

fn has_room(zones: &[Zone], limits: Limits, id: &str) -> bool {
    let Some(limit) = limits[stage_index_of(id)] else {
        return true;
    };
    cards_in(zones, id).len() < limit
}

fn refusal_of(limits: Limits, card: &str, id: &str) -> String {
    let index = stage_index_of(id);
    let title = STAGES[index].1;
    let limit = limits[index].unwrap_or_default();
    let name = job_of(card).name;
    format!(
        "{name} stays where it was. {title} is full at {limit}: finish a job there or raise its limit."
    )
}

fn changed_limits(limits: Limits, index: usize, is_raised: bool) -> Limits {
    let mut next = limits;
    let Some(limit) = limits[index] else {
        return next;
    };
    let mut wanted = limit.saturating_sub(1);
    if is_raised {
        wanted = limit + 1;
    }
    next[index] = Some(wanted.clamp(1, HIGHEST_LIMIT));
    next
}

fn news_tone_of(is_refusal: bool) -> Look {
    if is_refusal {
        return Look::new()
            .text_color(theme().destructive_ink)
            .min_h_8()
            .px_1()
            .text_xs()
            .line_height(rems(1.0));
    }
    Look::new()
        .text_color(theme().muted_foreground)
        .min_h_8()
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
}

fn job_face(id: String) -> AnyElement {
    let job = job_of(&id);
    div()
        .child(
            div()
                .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                .child(job.name),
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
                .child(job.sheets),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .truncate()
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child(job.paper),
        )
        .into_any_element()
}

struct LimitButtons {
    key: Key,
    title: &'static str,
    limit: usize,
    on_change: EventHandler<bool>,
}

roots!(LimitButtons);

impl LimitButtons {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            limit: 0,
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(bool) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderRoots for LimitButtons {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self {
            title,
            limit,
            on_change,
            ..
        } = self;

        Roots::new()
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Lower the limit of {title}"))
                    .disabled(limit == 1)
                    .focusable_when_disabled(true)
                    .on_click({
                        let on_change = on_change.clone();
                        move |_| on_change.call(false)
                    })
                    .child(MinusIcon::new()),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(format!("Raise the limit of {title}"))
                    .disabled(limit == HIGHEST_LIMIT)
                    .focusable_when_disabled(true)
                    .on_click(move |_| on_change.call(true))
                    .child(PlusIcon::new()),
            )
    }
}

pub struct Kanban03 {
    key: Key,
}

component!(Kanban03);
ndekoui_gpui::default_new!(Kanban03);

#[allow(dead_code)]
impl Kanban03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let limits = use_signal(window, cx, || FIRST_LIMITS);
        let refusal = use_signal(window, cx, || None::<String>);
        let label_of = use_callback(window, cx, |id: String| job_of(&id).name.to_string());
        let zone_label_of = use_callback(window, cx, |id: String| {
            STAGES[stage_index_of(&id)].1.to_string()
        });
        let face = use_callback(window, cx, job_face);
        let accepts = use_callback(window, cx, {
            let limits = limits.clone();
            let zones = zones.clone();
            move |(_, id): (String, String)| has_room(&zones.peek(), *limits.peek(), &id)
        });
        let on_refuse = use_callback(window, cx, {
            let limits = limits.clone();
            let refusal = refusal.clone();
            move |(card, id): (String, String)| {
                let text = refusal_of(*limits.peek(), &card, &id);
                refusal.set(Some(text));
            }
        });
        let on_drop = use_callback(window, cx, {
            let refusal = refusal.clone();
            move |_: Landing| refusal.set(None)
        });
        let news = refusal().unwrap_or_else(|| CALM_LINE.to_string());
        let is_refusal = refusal.read().is_some();
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Print shop board")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_1()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Print room, week 19"),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .accepts(move |event| accepts.call(event))
                .on_refuse(move |event| on_refuse.call(event))
                .on_drop(move |event| on_drop.call(event))
                .child(
                    div()
                        .look(lanes_look())
                        .children(STAGES.into_iter().enumerate().map(
                            |(index, (id, title, color))| {
                                KanbanZone::new()
                                    .key(id)
                                    .look(lane_look())
                                    .id(id)
                                    .empty("No job here")
                                    .header(
                                        LaneHead::new()
                                            .title(title)
                                            .color(color)
                                            .count(cards_in(&zones.read(), id).len())
                                            .when_some(limits()[index], |parent, limit| {
                                                parent.limit(limit)
                                            })
                                            .when_some(limits()[index], |parent, limit| {
                                                parent.children(
                                                    LimitButtons::new()
                                                        .title(title)
                                                        .limit(limit)
                                                        .on_change({
                                                            let limits = limits.clone();
                                                            let refusal = refusal.clone();
                                                            move |is_raised: bool| {
                                                                let next = changed_limits(
                                                                    limits(),
                                                                    index,
                                                                    is_raised,
                                                                );
                                                                limits.set(next);
                                                                refusal.set(None);
                                                            }
                                                        })
                                                        .roots(window, cx),
                                                )
                                            })
                                            .into_any_element(),
                                    )
                            },
                        )),
                ),
            )
            .child(div().look(news_tone_of(is_refusal)).child(news))
    }
}
