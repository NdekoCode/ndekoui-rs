use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{BookmarkIcon, CheckIcon, CircleAlertIcon, ListTreeIcon, ZapIcon};
use ndekoui_gpui::paint;
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::data::{IssueTypeId, Person, PriorityId, StatusId, SubTaskCount};
use super::task_model::{issue_type_of, labels_of, status_of};

const PIE_RADIUS: f64 = 2.0;

const PIE_CIRCUMFERENCE: f64 = 2.0 * std::f64::consts::PI * PIE_RADIUS;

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
    let color = status_of(status).color;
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

#[derive(Clone)]
struct PriorityBar {
    x: f64,
    height: f64,
}

const PRIORITY_BARS: [PriorityBar; 3] = [
    PriorityBar {
        x: 1.5,
        height: 4.0,
    },
    PriorityBar {
        x: 5.75,
        height: 7.0,
    },
    PriorityBar {
        x: 10.0,
        height: 10.0,
    },
];

fn filled_bar_count_of(priority: PriorityId) -> usize {
    match priority {
        PriorityId::Urgent => 3,
        PriorityId::High => 3,
        PriorityId::Medium => 2,
        PriorityId::Low => 1,
        PriorityId::None => 0,
    }
}

fn bar_opacity_of(index: usize, filled_count: usize) -> &'static str {
    if index < filled_count {
        return "0.75";
    }
    "0.2"
}

fn bar_top_of(bar: &PriorityBar) -> String {
    let top = 12.0 - bar.height;
    number_text(top)
}

fn priority_shape_of(priority: PriorityId) -> Shapes {
    if priority == PriorityId::Urgent {
        return Shapes::new()
            .shape(
                paint::rect(1.0, 1.0, 12.0, 12.0, 3.5)
                    .look(cn([
                        Look::new().using(|look, vars| look.fill(vars.current())),
                        Look::new().text_color(theme().destructive),
                    ]))
                    .attribute("fill-opacity", "0.16"),
            )
            .shape(paint::rect(6.25, 3.5, 1.5, 4.75, 0.75).look(cn([
                Look::new().using(|look, vars| look.fill(vars.current())),
                Look::new().text_color(theme().destructive),
            ])))
            .shape(paint::circle(7.0, 10.1, 0.95).look(cn([
                Look::new().using(|look, vars| look.fill(vars.current())),
                Look::new().text_color(theme().destructive),
            ])));
    }
    if priority == PriorityId::None {
        return Shapes::new().shapes(PRIORITY_BARS.iter().map(|bar| {
            paint::rect(paint::number(&number_text(bar.x)), 6.25, 2.5, 1.5, 0.75)
                .look(Look::new().using(|look, vars| look.fill(vars.current())))
                .attribute("fill-opacity", "0.45")
        }));
    }
    let filled_count = filled_bar_count_of(priority);
    Shapes::new().shapes(PRIORITY_BARS.iter().enumerate().map(|(index, bar)| {
        paint::rect(
            paint::number(&number_text(bar.x)),
            paint::number(&bar_top_of(bar)),
            2.5,
            paint::number(&number_text(bar.height)),
            0.75,
        )
        .look(Look::new().using(|look, vars| look.fill(vars.current())))
        .attribute("fill-opacity", bar_opacity_of(index, filled_count))
    }))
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

        let looks = cn([
            Look::new()
                .text_color(theme().foreground)
                .size_3p5()
                .flex_shrink_0(),
            look,
        ]);
        paint::vector(14.0, 14.0)
            .look(looks)
            .data("aria-hidden", true)
            .shapes(priority_shape_of(priority))
    }
}

fn type_glyph_of(kind: IssueTypeId) -> AnyElement {
    match kind {
        IssueTypeId::Task => CheckIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(2.5)
            .into_any_element(),
        IssueTypeId::Bug => CircleAlertIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(2.5)
            .into_any_element(),
        IssueTypeId::Story => BookmarkIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(2.5)
            .into_any_element(),
        IssueTypeId::Epic => ZapIcon::new()
            .look(Look::new().size_2p5())
            .stroke_width(2.5)
            .into_any_element(),
    }
}

pub struct IssueTypeGem {
    key: Key,
    kind: IssueTypeId,
}

component!(IssueTypeGem);

#[allow(dead_code)]
impl IssueTypeGem {
    #[track_caller]
    pub fn new(kind: IssueTypeId) -> Self {
        Self {
            key: Key::here(),
            kind,
        }
    }
}

impl RenderOnce for IssueTypeGem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, .. } = self;

        let meta = issue_type_of(kind);
        let gem_style = Look::new().var("gem", css_color(meta.color));
        div()
            .look(cn([
                gem_style,
                Look::new()
                    .using(|look, vars| look.gem_plate(vars.color_or("gem", vars.current())))
                    .flex()
                    .size_4()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(5.0)),
            ]))
            .role(Role::Image)
            .aria_label(meta.name)
            .child(type_glyph_of(kind))
    }
}

pub struct LivePill {
    key: Key,
    person_name: &'static str,
}

component!(LivePill);
ndekoui_gpui::default_new!(LivePill);

#[allow(dead_code)]
impl LivePill {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            person_name: "",
        }
    }

    pub fn person_name(mut self, person_name: &'static str) -> Self {
        self.person_name = person_name;
        self
    }
}

impl RenderOnce for LivePill {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person_name, .. } = self;

        let spoken = format!(", {person_name} is tracking time on it");
        div()
            .look(
                Look::new()
                    .bg(theme().success.opacity(0.1))
                    .text_color(theme().success_foreground)
                    .flex()
                    .h_5()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .rounded_full()
                    .px_1p5()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(
                div()
                    .look(Look::new().bg(theme().success).size_1p5().rounded_full())
                    .data("aria-hidden", true),
            )
            .child("Live")
            .child(div().look(Look::new().sr_only()).child(spoken))
    }
}

pub struct SubTaskCountTag {
    key: Key,
    count: SubTaskCount,
}

component!(SubTaskCountTag);

#[allow(dead_code)]
impl SubTaskCountTag {
    #[track_caller]
    pub fn new(count: SubTaskCount) -> Self {
        Self {
            key: Key::here(),
            count,
        }
    }
}

impl RenderOnce for SubTaskCountTag {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { count, .. } = self;

        let fraction = format!("{}/{}", count.done, count.total);
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .text_xs()
                    .line_height(rems(1.0))
                    .tabular(),
            )
            .child(ListTreeIcon::new().look(Look::new().size_3()))
            .child(fraction)
            .child(div().look(Look::new().sr_only()).child("sub-tasks done"))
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

const MAX_STACKED_PEOPLE: usize = 3;

fn hidden_people_look() -> Look {
    Look::new()
        .bg(theme().muted)
        .text_color(theme().muted_foreground)
        .ring(px(2.0), theme().background)
        .relative()
        .flex()
        .size_5()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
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

        let shown_count = people.len().min(MAX_STACKED_PEOPLE);
        let hidden_count = people.len() - shown_count;
        let has_hidden = hidden_count > 0;
        let shown = people.into_iter().take(MAX_STACKED_PEOPLE);
        div()
            .look(
                Look::new()
                    .flex()
                    .items_center()
                    .children_look(|look| look.not_first(|look| look.ml_neg_1p5())),
            )
            .children(shown.map(|person| {
                PersonAvatar::new(person)
                    .key(person.id)
                    .look(Look::new().ring(px(2.0), theme().background))
            }))
            .when(has_hidden, |parent| {
                parent.child(
                    div()
                        .look(hidden_people_look())
                        .child(format!("+{hidden_count}")),
                )
            })
    }
}

const MAX_SHOWN_LABELS: usize = 2;

pub struct LabelChips {
    key: Key,
    label_ids: Vec<&'static str>,
}

component!(LabelChips);

#[allow(dead_code)]
impl LabelChips {
    #[track_caller]
    pub fn new(label_ids: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            label_ids,
        }
    }
}

impl RenderOnce for LabelChips {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label_ids, .. } = self;

        let labels = labels_of(&label_ids);
        let shown_count = labels.len().min(MAX_SHOWN_LABELS);
        let hidden_count = labels.len() - shown_count;
        let has_hidden = hidden_count > 0;
        let shown = labels.into_iter().take(MAX_SHOWN_LABELS);
        div()
            .look(Look::new().flex().min_w_0().items_center().gap_1())
            .children(shown.map(|label| {
                Chip::new()
                    .key(label.id)
                    .look(Look::new().min_w_0().flex_shrink_1())
                    .color(css_color(label.color))
                    .child(div().look(Look::new().truncate()).child(label.name))
            }))
            .when(has_hidden, |parent| {
                parent.child(
                    Badge::new()
                        .look(Look::new().text_color(theme().muted_foreground).tabular())
                        .variant(BadgeVariant::Secondary)
                        .child(format!("+{hidden_count}")),
                )
            })
    }
}
