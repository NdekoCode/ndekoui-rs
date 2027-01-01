use ndekoui_gpui::css::css_color;
use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::ui::avatar::Avatar;

use super::people::Person;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusId {
    Backlog,
    Todo,
    InProgress,
    InReview,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityId {
    Urgent,
    High,
    Medium,
    Low,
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

fn status_color_of(status: StatusId) -> &'static str {
    match status {
        StatusId::Backlog => "var(--muted-foreground)",
        StatusId::Todo => "var(--muted-foreground)",
        StatusId::InProgress => "var(--warning)",
        StatusId::InReview => "var(--primary)",
        StatusId::Done => "var(--success)",
    }
}

pub fn priority_name_of(priority: PriorityId) -> &'static str {
    match priority {
        PriorityId::Urgent => "Urgent",
        PriorityId::High => "High",
        PriorityId::Medium => "Medium",
        PriorityId::Low => "Low",
    }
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
    let color = status_color_of(status);
    Look::new().text_color(css_color(color))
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

const BAR_HEIGHTS: [f64; 3] = [4.0, 7.0, 10.0];

fn priority_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .size_3p5()
        .flex_shrink_0()
}

fn filled_bars_of(priority: PriorityId) -> usize {
    match priority {
        PriorityId::Urgent => 3,
        PriorityId::High => 3,
        PriorityId::Medium => 2,
        PriorityId::Low => 1,
    }
}

fn bar_opacity_of(index: usize, filled_count: usize) -> &'static str {
    if index < filled_count {
        return "0.8";
    }
    "0.2"
}

fn bar_x_of(index: usize) -> String {
    let offset = index as f64 * 4.25;
    number_text(1.5 + offset)
}

fn bar_y_of(height: f64) -> String {
    number_text(12.0 - height)
}

fn priority_look_of(priority: PriorityId, look: Look) -> Look {
    let is_urgent = priority == PriorityId::Urgent;
    if is_urgent {
        return cn([
            priority_look(),
            Look::new().text_color(theme().destructive_ink),
            look,
        ]);
    }
    cn([priority_look(), look])
}

pub struct PriorityGlyph {
    key: Key,
    priority: PriorityId,
    look: Look,
}

component!(PriorityGlyph);

#[allow(dead_code)]
impl PriorityGlyph {
    #[track_caller]
    pub fn new(priority: PriorityId) -> Self {
        Self {
            key: Key::here(),
            priority,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PriorityGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { priority, look, .. } = self;

        let filled_count = filled_bars_of(priority);
        let heights = BAR_HEIGHTS.iter().enumerate();
        paint::vector(14.0, 14.0)
            .look(priority_look_of(priority, look))
            .data("aria-hidden", true)
            .shapes(heights.map(|(index, height)| {
                paint::rect(
                    paint::number(&bar_x_of(index)),
                    paint::number(&bar_y_of(*height)),
                    2.5,
                    paint::number(&number_text(*height)),
                    0.75,
                )
                .look(Look::new().using(|look, vars| look.fill(vars.current())))
                .attribute("fill-opacity", bar_opacity_of(index, filled_count))
            }))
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
