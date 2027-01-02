use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    CircleDashedIcon, ClockIcon, ListTreeIcon, MessageCircleIcon, PlusIcon, UserIcon,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::data::{Person, StatusId, WorkEventKind};
use super::work_model::segments_of;

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

const RING_RADIUS: f64 = 6.5;

const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * RING_RADIUS;

fn ring_arc_look() -> Look {
    Look::new().stroke(theme().primary).transition(
        Moves::SIZE | Moves::COLORS,
        300,
        Curve::OutStrong,
    )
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

fn glyph_frame_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_3())
}

fn mention_chip_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .text_color(theme().primary_ink)
        .rounded(px(4.0))
        .px_0p5()
        .font_weight(FontWeight::MEDIUM)
        .dark(|look| look.bg(theme().primary.opacity(0.2)))
}

fn comment_text_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .whitespace_normal()
}

fn status_color_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "var(--muted-foreground)",
        StatusId::Todo => "var(--muted-foreground)",
        StatusId::InProgress => "var(--warning)",
        StatusId::InReview => "var(--primary)",
        StatusId::Done => "var(--success)",
    }
}

pub fn status_name_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "Backlog",
        StatusId::Todo => "Todo",
        StatusId::InProgress => "In progress",
        StatusId::InReview => "In review",
        StatusId::Done => "Done",
    }
}

fn pie_dash_of(share: f64) -> String {
    let filled = share * PIE_CIRCUMFERENCE;
    let filled_text = number_text(filled);
    let circumference_text = number_text(PIE_CIRCUMFERENCE);
    format!("{filled_text} {circumference_text}")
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
                .attribute("stroke-dasharray", pie_dash_of(share))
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

fn glyph_style_of(status: StatusId) -> Look {
    let color = status_color_of(status);
    Look::new().text_color(css_color(color))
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

        let looks = cn([Look::new().size_6().text_size(px(10.0)), look]);
        Avatar::new().look(looks).seed(person.name)
    }
}

pub struct PeopleStack {
    key: Key,
    people: Vec<Person>,
}

component!(PeopleStack);

#[allow(dead_code)]
impl PeopleStack {
    #[track_caller]
    pub fn new(people: Vec<Person>) -> Self {
        Self {
            key: Key::here(),
            people,
        }
    }
}

impl RenderOnce for PeopleStack {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { people, .. } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .children_look(|look| look.not_first(|look| look.ml_neg_1p5())),
            )
            .children(people.into_iter().map(|person| {
                PersonAvatar::new(person).key(person.id).look(
                    Look::new()
                        .size_5()
                        .text_size(px(9.0))
                        .ring(px(2.0), theme().background),
                )
            }))
    }
}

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

fn dash_offset_of(done: usize, total: usize) -> String {
    let share = share_of(done, total);
    let offset = RING_LENGTH * (1.0 - share);
    number_text(offset)
}

fn ring_look_of(done: usize, total: usize) -> Look {
    let is_complete = is_complete_of(done, total);
    if is_complete {
        return cn([ring_arc_look(), Look::new().stroke(theme().success)]);
    }
    ring_arc_look()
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
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        ring_look_of(done, total),
                    ]))
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("stroke-dasharray", number_text(RING_LENGTH))
                    .attribute("stroke-dashoffset", dash_offset_of(done, total)),
            )
    }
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

fn event_icon_of(kind: WorkEventKind) -> AnyElement {
    match kind {
        WorkEventKind::Created => PlusIcon::new().into_any_element(),
        WorkEventKind::Status => CircleDashedIcon::new().into_any_element(),
        WorkEventKind::Assignee => UserIcon::new().into_any_element(),
        WorkEventKind::Estimate => ClockIcon::new().into_any_element(),
        WorkEventKind::Subtask => ListTreeIcon::new().into_any_element(),
        WorkEventKind::Comment => MessageCircleIcon::new().into_any_element(),
    }
}

pub struct EventGlyph {
    key: Key,
    kind: WorkEventKind,
    look: Look,
}

component!(EventGlyph);

#[allow(dead_code)]
impl EventGlyph {
    #[track_caller]
    pub fn new(kind: WorkEventKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for EventGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, look, .. } = self;

        let looks = cn([glyph_frame_look(), look]);
        div().look(looks).child(event_icon_of(kind))
    }
}

pub struct CommentText {
    key: Key,
    body: String,
}

component!(CommentText);
ndekoui_gpui::default_new!(CommentText);

#[allow(dead_code)]
impl CommentText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            body: String::new(),
        }
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }
}

impl RenderOnce for CommentText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { body, .. } = self;

        let segments = segments_of(&body);
        html::sentence()
            .look(comment_text_look())
            .children(segments.into_iter().enumerate().map(|(index, segment)| {
                if segment.is_mention {
                    return div()
                        .id(format!("{index}-{}", segment.text))
                        .look(mention_chip_look())
                        .child(segment.text.clone())
                        .into_any_element();
                }
                segment.text.clone().into_any_element()
            }))
    }
}
