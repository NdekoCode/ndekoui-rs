use gpui::{Empty, Role};
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{
    ArrowRightIcon, ArrowUpRightIcon, CalendarIcon, ChevronDownIcon, CircleCheckIcon, ClockIcon,
    HashIcon, Icon, PencilIcon, UserIcon, UsersIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;

use super::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle};
use super::parts::motion::{SwapKind, row_variants_of};
use super::parts::people::{PEOPLE, Person};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;
use super::parts::task_meta::{MetaGlyph, STATUS_ORDER, StatusId, status_meta_of};

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProjectMember {
    person: Person,
    role: &'static str,
}

#[derive(Clone)]
struct Fact {
    label: &'static str,
    value: &'static str,
}

const SHOWN_MEMBERS: usize = 4;

static MEMBERS: [ProjectMember; 7] = [
    ProjectMember {
        person: PEOPLE[1],
        role: "Manager",
    },
    ProjectMember {
        person: PEOPLE[0],
        role: "Manager",
    },
    ProjectMember {
        person: PEOPLE[2],
        role: "Member",
    },
    ProjectMember {
        person: PEOPLE[3],
        role: "Member",
    },
    ProjectMember {
        person: PEOPLE[4],
        role: "Member",
    },
    ProjectMember {
        person: PEOPLE[5],
        role: "Member",
    },
    ProjectMember {
        person: PEOPLE[6],
        role: "Member",
    },
];

const FACTS: [Fact; 4] = [
    Fact {
        label: "Created",
        value: "Oct 2 by Lucas Moreau",
    },
    Fact {
        label: "Last change",
        value: "Today at 11:40",
    },
    Fact {
        label: "Visibility",
        value: "Members of the project",
    },
    Fact {
        label: "Time logged",
        value: "214 h of 320 h",
    },
];

fn fold_chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn status_chip_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .h_5()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .px_1p5()
        .font_weight(FontWeight::MEDIUM)
}

fn task_count_of(status: StatusId) -> usize {
    match status {
        StatusId::Backlog => 6,
        StatusId::Todo => 8,
        StatusId::InProgress => 5,
        StatusId::InReview => 2,
        StatusId::Done => 29,
    }
}

fn task_total() -> usize {
    let counts = STATUS_ORDER.iter().map(|status| task_count_of(*status));
    counts.sum()
}

fn display_order() -> Vec<StatusId> {
    let mut order = STATUS_ORDER.to_vec();
    order.reverse();
    order
}

fn fold_label_of(is_expanded: bool, hidden_count: usize) -> String {
    if is_expanded {
        return "Show less".to_string();
    }
    format!("Show {hidden_count} more")
}

fn fold_chevron_look_of(is_expanded: bool) -> Look {
    if is_expanded {
        return cn([fold_chevron_look(), Look::new().rotate(180.0)]);
    }
    fold_chevron_look()
}

fn other_members_of(is_expanded: bool) -> Vec<ProjectMember> {
    if !is_expanded {
        return Vec::new();
    }
    MEMBERS[SHOWN_MEMBERS..].to_vec()
}

fn row_icon_of(icon: Icon) -> AnyElement {
    icon.draw()
        .look(Look::new().size_3p5().flex_shrink_0())
        .into_any_element()
}

struct PropertyRow {
    key: Key,
    glyph: AnyElement,
    label: &'static str,
    children: Vec<AnyElement>,
}

component!(PropertyRow);

impl PropertyRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            glyph: Empty.into_any_element(),
            label: "",
            children: Vec::new(),
        }
    }

    pub fn glyph(mut self, glyph: impl IntoElement) -> Self {
        self.glyph = glyph.into_any_element();
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl ParentElement for PropertyRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PropertyRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            label,
            children,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .min_h_8()
                    .grid_columns(&[Track::Rem(6.0), Track::Fr(1.0)])
                    .items_center()
                    .gap_2()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_center()
                            .gap_2(),
                    )
                    .child(glyph)
                    .child(label),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_wrap()
                            .items_center()
                            .gap_1(),
                    )
                    .children(children),
            )
    }
}

fn segment_style_of(status: StatusId) -> Look {
    let color = status_meta_of(status).color;
    let count = task_count_of(status);
    Look::new().flex_grow(count as f32).bg(css_color(color))
}

struct StatusBreakdown {
    key: Key,
}

component!(StatusBreakdown);

impl StatusBreakdown {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for StatusBreakdown {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let total = task_total();
        let done = task_count_of(StatusId::Done);
        let done_hundreds = done * 100;
        let exact_share = done_hundreds as f64 / total as f64;
        let done_share = exact_share.round();
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .role(Role::Region)
            .aria_label("Progress")
            .child(
                div()
                    .look(Look::new().flex().items_baseline().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Progress"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .tabular(),
                            )
                            .child(format!("{done_share}% done")),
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
                            .child(format!("{done} of {total} tasks")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().h_2p5().w_full().gap_0p5())
                    .data("aria-hidden", true)
                    .children(display_order().into_iter().map(|status| {
                        div().id(status.value()).look(cn([
                            segment_style_of(status),
                            Look::new()
                                .block()
                                .h_full()
                                .flex_basis(px(0.0))
                                .rounded(px(3.0)),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_x_4().gap_y_1p5())
                    .role(Role::List)
                    .children(display_order().into_iter().map(|status| {
                        div()
                            .id(status.value())
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(MetaGlyph::new(status_meta_of(status)))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(status_meta_of(status).label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(task_count_of(status).to_string()),
                            )
                    })),
            )
    }
}

struct MemberRow {
    key: Key,
    member: ProjectMember,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(member: ProjectMember) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        div()
            .look(Look::new().flex().h_10().items_center().gap_2p5())
            .child(
                PersonAvatar::new(member.person)
                    .size(AvatarSize::Sm)
                    .presence(member.person.presence),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_size(px(13.0)),
                    )
                    .child(member.person.name),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(member.role),
            )
    }
}

struct FoldedMemberRow {
    key: Key,
    member: ProjectMember,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FoldedMemberRow);

impl FoldedMemberRow {
    #[track_caller]
    pub fn new(member: ProjectMember, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            member,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FoldedMemberRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(MemberRow::new(member))
            .carried(presence)
    }
}

struct ProjectMembers {
    key: Key,
}

component!(ProjectMembers);

impl ProjectMembers {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProjectMembers {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_expanded = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let hidden_count = MEMBERS.len() - SHOWN_MEMBERS;
        let expanded = is_expanded();
        let other_members = other_members_of(expanded);
        let other_rows = use_presence_list(
            window,
            cx,
            &other_members,
            |member: &ProjectMember| member.person.id,
            PresenceMode::Sync,
        );
        let fold_label = fold_label_of(expanded, hidden_count);
        let chevron_look = fold_chevron_look_of(expanded);
        let toggle = move |_| {
            let next = !is_expanded();
            is_expanded.set(next);
        };
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .role(Role::Region)
            .aria_label("Members")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Members")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::NORMAL)
                                    .tabular(),
                            )
                            .child(MEMBERS.len().to_string()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(
                        MEMBERS[..SHOWN_MEMBERS].iter().map(|member| {
                            div().id(member.person.id).child(MemberRow::new(*member))
                        }),
                    )
                    .children(other_rows.rows().into_iter().map(|row| {
                        FoldedMemberRow::new(row.item, row.presence, row_variants).key(row.key)
                    })),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .ml_neg_2p5()
                            .self_start(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click(toggle)
                    .aria_expanded(expanded)
                    .child(ChevronDownIcon::new().look(chevron_look))
                    .child(
                        AnimatedSize::new()
                            .axis(SizeAxis::Width)
                            .r#as(AnimatedSizeAs::Span)
                            .child(
                                Swap::new()
                                    .swap_key(fold_label.clone())
                                    .kind(SwapKind::Label)
                                    .content(move || fold_label.clone()),
                            ),
                    ),
            )
    }
}

struct ProjectDetails {
    key: Key,
}

component!(ProjectDetails);

impl ProjectDetails {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ProjectDetails {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let lead = PEOPLE[1];
        div()
            .look(Look::new().flex().flex_col().gap_6().p_5())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_3())
                            .child(
                                MeshTile::new()
                                    .look(Look::new().size_10().rounded(theme().radius_lg))
                                    .seed("Atlas redesign")
                                    .color(theme().primary),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_1(),
                                    )
                                    .child(AsideTitle::new().child("Atlas redesign"))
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
                                            .child(div().look(Look::new().tabular()).child("ATL"))
                                            .child(
                                                div()
                                                    .look(Look::new())
                                                    .data("aria-hidden", true)
                                                    .child("·"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        cn([
                                                            Look::new().var("chip", theme().success),
                                                            status_chip_look(),
                                                        ]),
                                                    )
                                                    .child(
                                                        CircleCheckIcon::new()
                                                            .look(Look::new().size_3())
                                                            .stroke_width(2.25),
                                                    )
                                                    .child("On track"),
                                            ),
                                    ),
                            )
                            .child(
                                AsideCloseButton::new()
                                    .look(Look::new().mt_neg_1().mr_neg_2())
                                    .label("Close project details"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                Button::new()
                                    .href("#")
                                    .size(ButtonSize::Sm)
                                    .child("Open project")
                                    .child(ArrowUpRightIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .href("#")
                                    .child(PencilIcon::new())
                                    .child("Edit"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_0p5())
                    .child(
                        PropertyRow::new()
                            .glyph(row_icon_of(UserIcon))
                            .label("Lead")
                            .child(PersonAvatar::new(lead).size(AvatarSize::Xs))
                            .child(lead.name),
                    )
                    .child(
                        PropertyRow::new()
                            .glyph(row_icon_of(CalendarIcon))
                            .label("Dates")
                            .child(div().look(Look::new().tabular()).child("Oct 6"))
                            .child(
                                ArrowRightIcon::new()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).size_3(),
                                    ),
                            )
                            .child(div().look(Look::new().tabular()).child("Dec 12"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .ml_1()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("67 days"),
                            ),
                    )
                    .child(
                        PropertyRow::new()
                            .glyph(row_icon_of(UsersIcon))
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
                    )
                    .child(
                        PropertyRow::new()
                            .glyph(row_icon_of(ClockIcon))
                            .label("Budget")
                            .child(div().look(Look::new().tabular()).child("320 h"))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child("106 h left"),
                            ),
                    )
                    .child(
                        PropertyRow::new()
                            .glyph(row_icon_of(HashIcon))
                            .label("Labels")
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child("Design system"),
                            )
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child("Q4"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .rounded(theme().radius_xl)
                            .px_3p5()
                            .py_3()
                            .text_size(px(13.0))
                            .line_height(rems(1.25)),
                    )
                    .child(
                        "Move every screen of the web app to the new components, starting with the timesheet and the task board.",
                    ),
            )
            .child(StatusBreakdown::new())
            .child(ProjectMembers::new())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2p5())
                    .children(
                        FACTS
                            .iter()
                            .map(|fact| {
                                div()
                                    .id(fact.label)
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .gap_3()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .w_24()
                                                    .flex_shrink_0(),
                                            )
                                            .child(fact.label),
                                    )
                                    .child(div().look(Look::new().tabular()).child(fact.value))
                            }),
                    ),
            )
    }
}

fn project_details(_: ()) -> AnyElement {
    ProjectDetails::new().into_any_element()
}

pub struct Aside05 {
    key: Key,
}

component!(Aside05);
ndekoui_gpui::default_new!(Aside05);

#[allow(dead_code)]
impl Aside05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(project_details).trigger_label("Open project details")
    }
}
