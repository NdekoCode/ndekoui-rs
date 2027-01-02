use gpui::{Empty, Role};
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{LayersIcon, SearchIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxInputGroup, ComboboxItem,
    ComboboxList, ItemLabel,
};
use crate::components::ui::kbd::Kbd;

use super::parts::copy_button::{CopyButton, CopyGlyph};
use super::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use super::parts::motion::row_variants_of;
use super::parts::people::{CURRENT_USER, PEOPLE, Person, person_by_id};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::role_select::{ACCESS_LEVELS, RoleSelect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ProjectMember {
    person_id: &'static str,
    access: &'static str,
}

const PROJECT_NAME: &str = "Atlas redesign";

const PROJECT_LINK: &str = "https://lattice.example/projects/atlas-redesign";

const INITIAL_MEMBERS: [ProjectMember; 3] = [
    ProjectMember {
        person_id: "lucas",
        access: "manage",
    },
    ProjectMember {
        person_id: "priya",
        access: "edit",
    },
    ProjectMember {
        person_id: "zola",
        access: "view",
    },
];

fn row_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(3.25))
        .items_center()
        .gap_3()
        .py_2()
        .pr_1p5()
        .pl_3()
}

fn owner_row_look() -> Look {
    Look::new()
        .flex()
        .min_h(rems(3.25))
        .items_center()
        .gap_3()
        .py_2()
        .pr_3()
        .pl_3()
}

fn members_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .py_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn candidate_of(person: &Person) -> ItemLabel {
    ItemLabel::new(person.id, person.name)
}

fn is_outsider(person: &Person, members: &[ProjectMember]) -> bool {
    let is_owner = person.id == CURRENT_USER.id;
    let mut member_ids = members.iter().map(|member| member.person_id);
    let is_member = member_ids.any(|person_id| person_id == person.id);
    !is_owner && !is_member
}

fn candidates_of(members: &[ProjectMember]) -> Vec<ItemLabel> {
    let outsiders = PEOPLE.iter().filter(|person| is_outsider(person, members));
    let candidates = outsiders.map(candidate_of);
    candidates.collect()
}

fn member_count_of(members: &[ProjectMember]) -> f64 {
    let count = members.len() + 1;
    count as f64
}

fn set_access(members: &mut [ProjectMember], person_id: &str, access: &'static str) {
    for member in members.iter_mut() {
        if member.person_id == person_id {
            member.access = access;
        }
    }
}

fn empty_text_of(query: &str) -> String {
    let trimmed_query = query.trim();
    format!("Nobody else in Lattice matches “{trimmed_query}”")
}

fn draw_candidate(candidate: ItemLabel) -> AnyElement {
    let Some(person) = person_by_id(&candidate.value) else {
        return Empty.into_any_element();
    };
    ComboboxItem::new()
        .key(candidate.value.clone())
        .look(Look::new().h_auto().py_1p5())
        .value(candidate.value.clone())
        .child(
            PersonAvatar::new(person)
                .size(AvatarSize::Sm)
                .presence(person.presence),
        )
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_col())
                .child(
                    div()
                        .look(Look::new().truncate().text_size(px(13.0)))
                        .child(person.name),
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
                        .child(person.email),
                ),
        )
        .into_any_element()
}

struct MemberRow {
    key: Key,
    member: ProjectMember,
    on_access_change: EventHandler<(&'static str, &'static str)>,
    on_remove: EventHandler<&'static str>,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(member: ProjectMember) -> Self {
        Self {
            key: Key::here(),
            member,
            on_access_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_access_change(
        mut self,
        on_access_change: impl Fn((&'static str, &'static str)) + 'static,
    ) -> Self {
        self.on_access_change = Callback::new(on_access_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            member,
            on_access_change,
            on_remove,
            ..
        } = self;

        let person_id = member.person_id;
        let Some(person) = person_by_id(person_id) else {
            return Empty.into_any_element();
        };
        let change_access = {
            let person_id = person_id;
            move |level: &'static str| on_access_change.call((person_id, level))
        };
        let remove = move |_| on_remove.call(person_id);
        let access_label = format!("Access of {}", person.name);
        let remove_label = format!("Remove {} from the project", person.name);
        div()
            .look(row_look())
            .child(PersonAvatar::new(person).presence(person.presence))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .line_height(relative(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(person.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(relative(1.25)),
                            )
                            .child(person.email),
                    ),
            )
            .child(
                RoleSelect::new(ACCESS_LEVELS)
                    .label(access_label)
                    .value(member.access)
                    .on_value_change(change_access),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .on_click(remove)
                    .child(XIcon::new()),
            )
            .into_any_element()
    }
}

struct MemberItem {
    key: Key,
    member: ProjectMember,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_access_change: EventHandler<(&'static str, &'static str)>,
    on_remove: EventHandler<&'static str>,
}

component!(MemberItem);

impl MemberItem {
    #[track_caller]
    pub fn new(member: ProjectMember, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            member,
            presence,
            motion,
            on_access_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn on_access_change(
        mut self,
        on_access_change: impl Fn((&'static str, &'static str)) + 'static,
    ) -> Self {
        self.on_access_change = Callback::new(on_access_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(&'static str) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for MemberItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            presence,
            motion,
            on_access_change,
            on_remove,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(
                MemberRow::new(member)
                    .on_access_change(move |event| on_access_change.call(event))
                    .on_remove(move |event| on_remove.call(event)),
            )
            .carried(presence)
    }
}

struct OwnerRow {
    key: Key,
}

component!(OwnerRow);

impl OwnerRow {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for OwnerRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(owner_row_look())
            .child(PersonAvatar::new(CURRENT_USER).presence(CURRENT_USER.presence))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_size(px(13.0))
                                    .line_height(relative(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().truncate()).child(CURRENT_USER.name))
                            .child(
                                Badge::new()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .variant(BadgeVariant::Secondary)
                                    .child("You"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(relative(1.25)),
                            )
                            .child(CURRENT_USER.email),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Owner"),
            )
    }
}

struct InviteToProject {
    key: Key,
}

roots!(InviteToProject);

impl InviteToProject {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderRoots for InviteToProject {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let members = use_signal(window, cx, || INITIAL_MEMBERS.to_vec());
        let query = use_signal(window, cx, String::new);
        let default_access = use_signal(window, cx, || "edit");
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_variants = row_variants_of(should_reduce_motion());
        let current_members = members();
        let candidates = candidates_of(&current_members);
        let member_count = member_count_of(&current_members);
        let empty_text = empty_text_of(&query.read());
        let list = use_presence_list(
            window,
            cx,
            &current_members,
            |member: &ProjectMember| member.person_id,
            PresenceMode::Sync,
        );
        let member_rows = list.rows();
        let change_query = {
            let query = query.clone();
            move |next_query: String| query.set(next_query)
        };
        let change_default_access = {
            let default_access = default_access.clone();
            move |access: &'static str| default_access.set(access)
        };
        let add_candidate = {
            let default_access = default_access.clone();
            let members = members.clone();
            move |values: Vec<String>| {
                let Some(value) = values.first() else {
                    return;
                };
                let Some(person) = person_by_id(value) else {
                    return;
                };
                let added = ProjectMember {
                    person_id: person.id,
                    access: *default_access.peek(),
                };
                members.write().insert(0, added);
                query.set(String::new());
            }
        };
        let change_access = {
            let members = members.clone();
            move |(person_id, access): (&'static str, &'static str)| {
                let mut list = members.write();
                set_access(&mut list, person_id, access);
            }
        };
        let remove_member = move |person_id: &'static str| {
            let mut list = members.write();
            list.retain(|member| member.person_id != person_id);
        };
        let title = format!("Invite to {PROJECT_NAME}");
        Roots::new()
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3().pr_8())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .gem_plate(theme().info)
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(
                                LayersIcon::new()
                                    .look(Look::new().size_4())
                                    .stroke_width(2.25),
                            ),
                    )
                    .child(
                        ModalHeader::new()
                            .look(Look::new().pr_0())
                            .child(ModalTitle::new().child(title))
                            .child(ModalDescription::new().child(
                                "Teammates get the tasks, files and discussions of the project",
                            )),
                    ),
            )
            .child(
                Combobox::new()
                    .items(candidates)
                    .value(Vec::new())
                    .on_value_change(add_candidate)
                    .on_input_value_change(change_query)
                    .child(
                        ComboboxInputGroup::new()
                            .look(
                                Look::new()
                                    .min_h_9()
                                    .flex_nowrap()
                                    .gap_1p5()
                                    .py_1()
                                    .pr_1()
                                    .pl_2p5(),
                            )
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_4()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                ComboboxInput::new()
                                    .look(Look::new().h_7())
                                    .aria_label("Add teammates by name or e-mail")
                                    .placeholder("Add teammates by name or e-mail"),
                            )
                            .child(
                                RoleSelect::new(ACCESS_LEVELS)
                                    .label("Access of the people you add")
                                    .value(default_access())
                                    .on_value_change(change_default_access),
                            ),
                    )
                    .child(
                        ComboboxContent::new()
                            .look(Look::new().p_1())
                            .child(ComboboxEmpty::new().child(empty_text))
                            .child(
                                ComboboxList::new()
                                    .look(
                                        Look::new()
                                            .max_h_64()
                                            .overflow_y_scroll()
                                            .empty(|look| look.hidden()),
                                    )
                                    .each(Callback::new(draw_candidate)),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("In this project"),
                            )
                            .child(Kbd::new().child(MotionNumber::new().value(member_count))),
                    )
                    .child(
                        div()
                            .look(members_look())
                            .role(Role::List)
                            .child(div().child(OwnerRow::new()))
                            .children(member_rows.into_iter().map(|row| {
                                MemberItem::new(row.item, row.presence, row_variants)
                                    .key(row.key)
                                    .on_access_change(change_access)
                                    .on_remove(remove_member)
                            })),
                    ),
            )
            .child(
                ModalFooter::new()
                    .look(Look::new().sm(|look| look.justify_between()))
                    .child(
                        CopyButton::new()
                            .text(PROJECT_LINK)
                            .label("Copy project link")
                            .glyph(CopyGlyph::Link)
                            .variant(ButtonVariant::Ghost)
                            .announcement("Project link copied"),
                    )
                    .child(ModalCloseButton::new().child("Done")),
            )
    }
}

fn invite_to_project(_: ()) -> AnyElement {
    InviteToProject::new().into_any_element()
}

pub struct Modal04 {
    key: Key,
}

component!(Modal04);
ndekoui_gpui::default_new!(Modal04);

#[allow(dead_code)]
impl Modal04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Modal04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModalPreview::new(invite_to_project)
            .trigger_label("Open the project invite dialog")
            .size(ModalSize::Lg)
    }
}
