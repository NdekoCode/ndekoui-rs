use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::motion_parts::Swap;
use super::people::Person;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

impl StatusId {
    pub fn value(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Todo => "todo",
            Self::InProgress => "in_progress",
            Self::InReview => "in_review",
            Self::Done => "done",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Status {
    pub id: StatusId,
    pub name: &'static str,
    pub color: &'static str,
}

pub const STATUSES: [Status; 5] = [
    Status {
        id: StatusId::Backlog,
        name: "Backlog",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::Todo,
        name: "Todo",
        color: "var(--muted-foreground)",
    },
    Status {
        id: StatusId::InProgress,
        name: "In progress",
        color: "var(--warning)",
    },
    Status {
        id: StatusId::InReview,
        name: "In review",
        color: "var(--primary)",
    },
    Status {
        id: StatusId::Done,
        name: "Done",
        color: "var(--success)",
    },
];

pub fn status_of(id: StatusId) -> Status {
    let mut candidates = STATUSES.iter();
    let found = candidates.find(|status| status.id == id);
    found.copied().unwrap_or(STATUSES[0])
}

pub fn status_id_of(value: &str) -> Option<StatusId> {
    let mut candidates = STATUSES.iter();
    let found = candidates.find(|status| status.id.value() == value);
    found.map(|status| status.id)
}

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

fn pie_dasharray_of(share: f64) -> String {
    let filled = share * PIE_CIRCUMFERENCE;
    let filled_text = number_text(filled);
    let circumference_text = number_text(PIE_CIRCUMFERENCE);
    format!("{filled_text} {circumference_text}")
}

fn glyph_style_of(status: StatusId) -> Look {
    let color = status_of(status).color;
    Look::new().text_color(css_color(color))
}

const RING_RADIUS: f64 = 6.5;

const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

fn share_of(done: usize, total: usize) -> f64 {
    if total == 0 {
        return 0.0;
    }
    done as f64 / total as f64
}

fn is_complete_of(done: usize, total: usize) -> bool {
    let has_subtasks = total > 0;
    has_subtasks && done == total
}

fn ring_key_of(is_complete: bool) -> String {
    if is_complete {
        return "complete".to_string();
    }
    "ring".to_string()
}

fn dash_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let offset = RING_LENGTH * (1.0 - share);
    number_text(offset)
}

fn ring_arc_look() -> Look {
    Look::new()
        .stroke(theme().primary)
        .transition(Moves::SIZE, 300, Curve::OutStrong)
}

fn complete_mark_look() -> Look {
    Look::new()
        .bg(theme().success.opacity(0.15))
        .text_color(theme().success_foreground)
        .flex()
        .size_4()
        .items_center()
        .justify_center()
        .rounded_full()
}

fn strike_title_look() -> Look {
    Look::new()
        .relative()
        .min_w_0()
        .truncate()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn strike_line_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.35))
        .pointer_events_none()
        .absolute()
        .left_0()
        .right_0()
        .top_1_2()
        .h_px()
        .origin(0.0, 0.5)
        .scale_x(0.0)
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn segment_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .relative()
        .h_1p5()
        .min_w_1()
        .flex_1()
        .overflow_hidden()
        .rounded_full()
}

fn segment_fill_look() -> Look {
    Look::new()
        .bg(theme().success)
        .absolute()
        .inset_0()
        .origin(0.0, 0.5)
        .scale_x(0.0)
        .rounded_full()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn title_look_of(is_done: bool, look: Look) -> Look {
    if is_done {
        return cn([
            strike_title_look(),
            Look::new().text_color(theme().muted_foreground),
            look,
        ]);
    }
    cn([strike_title_look(), look])
}

fn line_look_of(is_done: bool) -> Look {
    if is_done {
        return cn([strike_line_look(), Look::new().scale_x(1.0)]);
    }
    strike_line_look()
}

fn fill_look_of(is_done: bool) -> Look {
    if is_done {
        return cn([segment_fill_look(), Look::new().scale_x(1.0)]);
    }
    segment_fill_look()
}

fn started_shape(share: f64) -> Shapes {
    Shapes::new()
        .shape(paint::circle(7.0, 7.0, 6.0).look(cn([
            Look::new().stroke_width(px(1.5)),
            Look::new().using(|look, vars| look.stroke(vars.current())),
        ])))
        .shape(
            paint::circle(7.0, 7.0, 2.0)
                .look(cn([
                    Look::new().stroke_width(px(4.0)),
                    Look::new().using(|look, vars| look.stroke(vars.current())),
                ]))
                .attribute("stroke-dasharray", pie_dasharray_of(share))
                .attribute("transform", "rotate(-90 7 7)"),
        )
}

fn status_shape_of(status: StatusId) -> Shapes {
    match status {
        StatusId::Backlog => Shapes::new().shape(paint::circle(7.0, 7.0, 6.0).look(cn([
            Look::new().stroke_dash(&[1.6, 1.9]),
            Look::new().stroke_width(px(1.5)),
            Look::new().using(|look, vars| look.stroke(vars.current())),
        ]))),
        StatusId::Todo => Shapes::new().shape(paint::circle(7.0, 7.0, 6.0).look(cn([
            Look::new().stroke_width(px(1.5)),
            Look::new().using(|look, vars| look.stroke(vars.current())),
        ]))),
        StatusId::InProgress => Shapes::new().shapes(started_shape(0.5)),
        StatusId::InReview => Shapes::new().shapes(started_shape(0.75)),
        StatusId::Done => Shapes::new()
            .shape(
                paint::circle(7.0, 7.0, 7.0)
                    .look(Look::new().using(|look, vars| look.fill(vars.current()))),
            )
            .shape(
                paint::path("M4.4 7.2 6.2 9l3.4-3.8")
                    .look(cn([
                        Look::new().stroke_width(px(1.6)),
                        Look::new().stroke(theme().card),
                    ]))
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-linejoin", "round"),
            ),
    }
}

pub struct StatusGlyph {
    key: Key,
    status: StatusId,
}

component!(StatusGlyph);

#[allow(dead_code)]
impl StatusGlyph {
    #[track_caller]
    pub fn new(status: StatusId) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        paint::vector(14.0, 14.0)
            .look(cn([
                glyph_style_of(status),
                Look::new().fill_none(),
                Look::new().size_3p5().flex_shrink_0(),
            ]))
            .data("aria-hidden", true)
            .shapes(status_shape_of(status))
    }
}

pub struct PersonAvatar {
    key: Key,
    person: Person,
    look: Look,
}

component!(PersonAvatar);

#[allow(dead_code)]
impl PersonAvatar {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, look, .. } = self;

        let looks = cn([Look::new().size_5().text_size(px(9.0)), look]);
        Avatar::new().look(looks).seed(person.name)
    }
}

struct RingArc {
    key: Key,
    done: usize,
    total: usize,
}

component!(RingArc);

impl RingArc {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            done: 0,
            total: 0,
        }
    }

    pub fn done(mut self, done: usize) -> Self {
        self.done = done;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for RingArc {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { done, total, .. } = self;

        paint::vector(16.0, 16.0)
            .look(Look::new().size_4().rotate(-90.0))
            .data("aria-hidden", true)
            .shape(
                paint::circle(8.0, 8.0, paint::number(&number_text(RING_RADIUS)))
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new().stroke(theme().foreground.opacity(0.1)),
                    ]))
                    .attribute("fill", "none"),
            )
            .shape(
                paint::circle(8.0, 8.0, paint::number(&number_text(RING_RADIUS)))
                    .look(cn([Look::new().stroke_width(px(2.0)), ring_arc_look()]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-dasharray", number_text(RING_LENGTH))
                    .attribute("stroke-dashoffset", dash_offset_of(done, total)),
            )
    }
}

pub struct ProgressRing {
    key: Key,
    done: usize,
    total: usize,
}

component!(ProgressRing);
ndekoui_gpui::default_new!(ProgressRing);

#[allow(dead_code)]
impl ProgressRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            done: 0,
            total: 0,
        }
    }

    pub fn done(mut self, done: usize) -> Self {
        self.done = done;
        self
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total;
        self
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { done, total, .. } = self;

        let is_complete = is_complete_of(done, total);
        Swap::new()
            .swap_key(ring_key_of(is_complete))
            .content(move || {
                if is_complete {
                    div()
                        .look(complete_mark_look())
                        .child(
                            CheckIcon::new()
                                .look(Look::new().size_2p5())
                                .stroke_width(3.0),
                        )
                        .into_any_element()
                } else {
                    RingArc::new().done(done).total(total).into_any_element()
                }
            })
    }
}

pub struct StrikeTitle {
    key: Key,
    title: String,
    is_done: bool,
    look: Look,
}

component!(StrikeTitle);
ndekoui_gpui::default_new!(StrikeTitle);

#[allow(dead_code)]
impl StrikeTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            is_done: false,
            look: Look::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for StrikeTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            is_done,
            look,
            ..
        } = self;

        div()
            .look(title_look_of(is_done, look))
            .child(title)
            .child(div().look(line_look_of(is_done)).data("aria-hidden", true))
    }
}

pub struct SegmentMeter {
    key: Key,
    states: Vec<bool>,
    look: Look,
}

component!(SegmentMeter);

#[allow(dead_code)]
impl SegmentMeter {
    #[track_caller]
    pub fn new(states: Vec<bool>) -> Self {
        Self {
            key: Key::here(),
            states,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for SegmentMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { states, look, .. } = self;

        let looks = cn([Look::new().flex().gap_0p5(), look]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .children(states.into_iter().enumerate().map(|(index, is_done)| {
                div()
                    .id(index)
                    .look(segment_look())
                    .child(div().look(fill_look_of(is_done)))
            }))
    }
}
