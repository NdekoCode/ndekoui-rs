use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ArrowUpRightIcon, FileSpreadsheetIcon, FileTextIcon, Icon};
use ndekoui_gpui::motion::use_layout_slide;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use super::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use super::parts::copy_icon_button::CopyIconButton;
use super::parts::motion::travel_of;
use super::parts::people::{PEOPLE, Person, person_by_id};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::task_meta::{IssueType, IssueTypeGem, StatusId, icon_view, status_meta_of};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Day {
    Today,
    Yesterday,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProjectTime {
    id: &'static str,
    name: &'static str,
    color: &'static str,
    minutes: u32,
}

#[derive(Clone)]
struct Note {
    author_id: &'static str,
    is_private: bool,
    date: &'static str,
    text: &'static str,
}

struct MemberFile {
    name: &'static str,
    size: &'static str,
    icon: Icon,
}

const MEMBER: Person = PEOPLE[2];

const ATLAS: &str = "var(--primary)";

const BILLING: &str = "var(--info)";

const SUPPORT: &str = "var(--warning)";

const REVIEWS: &str = "var(--success)";

const TODAY: [ProjectTime; 4] = [
    ProjectTime {
        id: "atlas",
        name: "Atlas redesign",
        color: ATLAS,
        minutes: 150,
    },
    ProjectTime {
        id: "billing",
        name: "Billing API",
        color: BILLING,
        minutes: 95,
    },
    ProjectTime {
        id: "support",
        name: "Support",
        color: SUPPORT,
        minutes: 40,
    },
    ProjectTime {
        id: "reviews",
        name: "Code reviews",
        color: REVIEWS,
        minutes: 25,
    },
];

const YESTERDAY: [ProjectTime; 4] = [
    ProjectTime {
        id: "atlas",
        name: "Atlas redesign",
        color: ATLAS,
        minutes: 75,
    },
    ProjectTime {
        id: "billing",
        name: "Billing API",
        color: BILLING,
        minutes: 230,
    },
    ProjectTime {
        id: "support",
        name: "Support",
        color: SUPPORT,
        minutes: 60,
    },
    ProjectTime {
        id: "reviews",
        name: "Code reviews",
        color: REVIEWS,
        minutes: 45,
    },
];

const NOTES: [Note; 2] = [
    Note {
        author_id: "lucas",
        is_private: true,
        date: "Oct 28",
        text: "Wants to lead the accessibility review next quarter.",
    },
    Note {
        author_id: "hana",
        is_private: false,
        date: "Oct 14",
        text: "Owns the date picker and the chart components.",
    },
];

const FILES: [MemberFile; 2] = [
    MemberFile {
        name: "Onboarding plan.pdf",
        size: "1.4 MB",
        icon: FileTextIcon,
    },
    MemberFile {
        name: "Time off 2026.csv",
        size: "12 KB",
        icon: FileSpreadsheetIcon,
    },
];

fn day_indicator_look() -> Look {
    Look::new()
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| look.bg(theme().foreground.opacity(0.09)))
}

fn status_chip_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .ml_auto()
        .flex()
        .h_5()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .font_weight(FontWeight::MEDIUM)
}

fn projects_of(day: Day) -> Vec<ProjectTime> {
    if day == Day::Yesterday {
        return YESTERDAY.to_vec();
    }
    TODAY.to_vec()
}

fn day_of(value: &str) -> Option<Day> {
    match value {
        "today" => Some(Day::Today),
        "yesterday" => Some(Day::Yesterday),
        _ => None,
    }
}

fn day_value_of(day: Day) -> &'static str {
    match day {
        Day::Today => "today",
        Day::Yesterday => "yesterday",
    }
}

fn duration_of(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

fn total_of(projects: &[ProjectTime]) -> u32 {
    let minutes = projects.iter().map(|project| project.minutes);
    minutes.sum()
}

fn share_of(minutes: u32, total: u32) -> f64 {
    let hundreds = f64::from(minutes * 100);
    let share = hundreds / f64::from(total);
    share.round()
}

fn segment_style_at(projects: &[ProjectTime], index: usize) -> Look {
    let Some(project) = projects.get(index) else {
        return Look::new();
    };
    Look::new()
        .flex_grow(project.minutes as f32)
        .bg(css_color(project.color))
        .rounded(px(3.0))
}

#[derive(Clone, Copy)]
struct NoteBadge {
    label: &'static str,
    variant: BadgeVariant,
    look: fn() -> Look,
}

fn note_badge_of(is_private: bool) -> NoteBadge {
    if is_private {
        return NoteBadge {
            label: "Private",
            variant: BadgeVariant::Secondary,
            look: || Look::new().text_color(theme().muted_foreground),
        };
    }
    NoteBadge {
        label: "Team",
        variant: BadgeVariant::Info,
        look: || Look::new(),
    }
}

fn author_name_of(author_id: &str) -> &'static str {
    let author = person_by_id(author_id);
    author.map(|person| person.name).unwrap_or_default()
}

fn file_glyph_of(icon: Icon) -> AnyElement {
    icon.draw().look(Look::new().size_4()).into_any_element()
}

struct DetailRow {
    key: Key,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(DetailRow);

impl DetailRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for DetailRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for DetailRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .min_h_8()
                    .grid_columns(&[Track::Rem(5.5), Track::Fr(1.0)])
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .child(label),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_1())
                    .children(children),
            )
    }
}

struct DayTime {
    key: Key,
}

component!(DayTime);

impl DayTime {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DayTime {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let day = use_signal(window, cx, || Day::Today);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let shown_day = day();
        let projects = projects_of(shown_day);
        let total = total_of(&projects);
        let slide = use_layout_slide(window, cx);
        let layout = day_value_of(shown_day);
        slide.follow(layout, &travel_of(false), should_reduce_motion());
        let value = vec![layout.to_string()];
        let change_day = move |values: Vec<String>| {
            let first = values.first();
            let next_day = first.and_then(|value| day_of(value));
            if let Some(next_day) = next_day {
                day.set(next_day);
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Time by project")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Time"),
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
                            .child(duration_of(total)),
                    )
                    .child(
                        ToggleGroup::new()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.05))
                                    .ml_auto()
                                    .rounded(theme().radius_lg)
                                    .p_0p5(),
                            )
                            .value(value)
                            .on_value_change(change_day)
                            .travel(true)
                            .size(ToggleSize::Sm)
                            .aria_label("Day")
                            .indicator_look(day_indicator_look())
                            .child(
                                ToggleGroupItem::new()
                                    .look(Look::new().h_6().px_2().text_xs().line_height(rems(1.0)))
                                    .value("today")
                                    .child("Today"),
                            )
                            .child(
                                ToggleGroupItem::new()
                                    .look(Look::new().h_6().px_2().text_xs().line_height(rems(1.0)))
                                    .value("yesterday")
                                    .child("Yesterday"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_2p5().w_full().gap_0p5())
                    .data("aria-hidden", true)
                    .children(projects.iter().enumerate().map(|(index, project)| {
                        div().id(project.id).look(cn([
                            segment_style_at(&projects, index),
                            Look::new().block().h_full().flex_basis(px(0.0)),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .role(Role::List)
                    .children(projects.iter().map(|project| {
                        div()
                            .id(project.id)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new().bg(css_color(project.color)),
                                        Look::new().size_2().flex_shrink_0().rounded(px(3.0)),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(project.name),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(duration_of(project.minutes)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .w_9()
                                            .text_right()
                                            .font_weight(FontWeight::MEDIUM)
                                            .tabular(),
                                    )
                                    .child(format!("{}%", share_of(project.minutes, total))),
                            )
                    })),
            )
    }
}

struct MemberProfile {
    key: Key,
}

component!(MemberProfile);

impl MemberProfile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MemberProfile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let status = status_meta_of(StatusId::InReview);
        let status_style = Look::new().var("chip", css_color(status.color));
        let copy_label = format!("Copy {}", MEMBER.email);
        div()
            .look(Look::new().flex().flex_col().gap_6().p_5())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        PersonAvatar::new(MEMBER)
                            .size(AvatarSize::Lg)
                            .presence(MEMBER.presence),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(AsideTitle::new().child(MEMBER.name))
                            .child(
                                AsideDescription::new()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .child(MEMBER.title)
                                    .child(Chip::new().color(theme().success).child("Manager")),
                            ),
                    )
                    .child(
                        AsideCloseButton::new()
                            .look(Look::new().mt_neg_1().mr_neg_2())
                            .label("Close profile"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        DetailRow::new()
                            .label("E-mail")
                            .child(div().look(Look::new().truncate()).child(MEMBER.email))
                            .child(
                                CopyIconButton::new()
                                    .text(MEMBER.email)
                                    .label(copy_label)
                                    .announcement("E-mail address copied"),
                            ),
                    )
                    .child(
                        DetailRow::new()
                            .label("Local time")
                            .child(div().look(Look::new().tabular()).child("16:20"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("UTC+1, 1 h ahead of you"),
                            ),
                    )
                    .child(
                        DetailRow::new()
                            .label("Teams")
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child("Product"),
                            )
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child("Platform"),
                            ),
                    ),
            )
            .child(DayTime::new())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::Region)
                    .aria_label("Current task")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Working on"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .flex_col()
                                    .gap_1p5()
                                    .rounded(theme().radius_xl)
                                    .px_3p5()
                                    .py_3(),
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
                                    .child(IssueTypeGem::new(IssueType::Story))
                                    .child(div().look(Look::new().tabular()).child("LAT-136"))
                                    .child(
                                        div()
                                            .look(cn([status_style, status_chip_look()]))
                                            .child(icon_view(
                                                status.icon,
                                                Look::new().size_3(),
                                                2.25,
                                            ))
                                            .child(status.label),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Chart the hours of the week as day bars"),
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
                                    .child("1h 20m today, 3h 30m in total"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::Region)
                    .aria_label("Notes")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Notes"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::List)
                            .children(NOTES.iter().map(|note| {
                                div()
                                    .id(note.date)
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(author_name_of(note.author_id)),
                                            )
                                            .child(
                                                Badge::new()
                                                    .look((note_badge_of(note.is_private).look)())
                                                    .variant(note_badge_of(note.is_private).variant)
                                                    .child(note_badge_of(note.is_private).label),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .ml_auto(),
                                                    )
                                                    .child(note.date),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.25)),
                                            )
                                            .child(note.text),
                                    )
                            })),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .role(Role::Region)
                    .aria_label("Files")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Files"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .children(FILES.iter().map(|file| {
                                div()
                                    .id(file.name)
                                    .look(Look::new().flex().items_center().gap_2p5())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .keycap_3d()
                                                    .text_color(theme().muted_foreground)
                                                    .flex()
                                                    .size_8()
                                                    .flex_shrink_0()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(theme().radius_lg),
                                            )
                                            .child(file_glyph_of(file.icon)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(file.name),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(file.size),
                                            ),
                                    )
                            })),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().self_start())
                    .variant(ButtonVariant::Outline)
                    .href("#")
                    .child("Open full profile")
                    .child(ArrowUpRightIcon::new()),
            )
    }
}

fn member_profile(_: ()) -> AnyElement {
    MemberProfile::new().into_any_element()
}

pub struct Aside02 {
    key: Key,
}

component!(Aside02);
ndekoui_gpui::default_new!(Aside02);

#[allow(dead_code)]
impl Aside02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(member_profile).trigger_label("Open member profile")
    }
}
