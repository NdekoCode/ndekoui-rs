use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LayersIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::motion_number::MotionNumber;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxInputGroup, ComboboxItem,
    ComboboxList, ItemLabel,
};
use crate::components::kbd::Kbd;

use self::parts::copy_button::{CopyButton, CopyGlyph};
use self::parts::modal_frame::{
    ModalCloseButton, ModalDescription, ModalFooter, ModalHeader, ModalPreview, ModalSize,
    ModalTitle,
};
use self::parts::motion::row_variants_of;
use self::parts::people::{CURRENT_USER, PEOPLE, Person, person_by_id};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::role_select::{ACCESS_LEVELS, RoleSelect};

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

const ROW: &str = "flex min-h-13 items-center gap-3 py-2 pr-1.5 pl-3";

const OWNER_ROW: &str = "flex min-h-13 items-center gap-3 py-2 pr-3 pl-3";

const MEMBERS: &str = "bg-card hairline-ring ring-border flex flex-col overflow-hidden rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

/// The members and the owner.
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

fn draw_candidate(candidate: ItemLabel) -> Element {
    let Some(person) = person_by_id(&candidate.value) else {
        return rsx! {};
    };
    rsx! {
        ComboboxItem {
            key: "{candidate.value}",
            value: candidate.value,
            class: "h-auto py-1.5",
            PersonAvatar { person, size: AvatarSize::Sm, presence: person.presence }
            span { class: "flex min-w-0 flex-col",
                span { class: "truncate text-[13px]", "{person.name}" }
                span { class: "text-muted-foreground truncate text-xs", "{person.email}" }
            }
        }
    }
}

#[component]
fn MemberRow(
    member: ProjectMember,
    on_access_change: EventHandler<(&'static str, &'static str)>,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let person_id = member.person_id;
    let Some(person) = person_by_id(person_id) else {
        return rsx! {};
    };
    let change_access = move |level: &'static str| on_access_change.call((person_id, level));
    let remove = move |_| on_remove.call(person_id);
    let access_label = format!("Access of {}", person.name);
    let remove_label = format!("Remove {} from the project", person.name);
    rsx! {
        div { class: ROW,
            PersonAvatar { person, presence: person.presence }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "truncate text-[13px] leading-tight font-medium", "{person.name}" }
                p { class: "text-muted-foreground truncate text-xs leading-tight",
                    "{person.email}"
                }
            }
            RoleSelect {
                label: access_label,
                value: member.access,
                options: ACCESS_LEVELS,
                on_value_change: change_access,
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                onclick: remove,
                class: "text-muted-foreground",
                XIcon {}
            }
        }
    }
}

/// A member's row, opening as it joins and collapsing as it leaves.
#[component]
fn MemberItem(
    member: ProjectMember,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_access_change: EventHandler<(&'static str, &'static str)>,
    on_remove: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            MemberRow { member, on_access_change, on_remove }
        }
    }
}

#[component]
fn OwnerRow() -> Element {
    rsx! {
        div { class: OWNER_ROW,
            PersonAvatar { person: CURRENT_USER, presence: CURRENT_USER.presence }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "flex items-center gap-1.5 text-[13px] leading-tight font-medium",
                    span { class: "truncate", "{CURRENT_USER.name}" }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "You"
                    }
                }
                p { class: "text-muted-foreground truncate text-xs leading-tight",
                    "{CURRENT_USER.email}"
                }
            }
            span { class: "text-muted-foreground text-xs", "Owner" }
        }
    }
}

#[component]
fn InviteToProject() -> Element {
    let mut members = use_signal(|| INITIAL_MEMBERS.to_vec());
    let mut query = use_signal(String::new);
    let mut default_access = use_signal(|| "edit");
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let heading_id = use_id();
    let current_members = members();
    let candidates = candidates_of(&current_members);
    let member_count = member_count_of(&current_members);
    let empty_text = empty_text_of(&query.read());
    let list = use_presence_list(
        &current_members,
        |member: &ProjectMember| member.person_id,
        PresenceMode::Sync,
    );
    let member_rows = list.rows();
    let change_query = move |next_query: String| query.set(next_query);
    let change_default_access = move |access: &'static str| default_access.set(access);
    let add_candidate = move |values: Vec<String>| {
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
    };
    let change_access = move |(person_id, access): (&'static str, &'static str)| {
        let mut list = members.write();
        set_access(&mut list, person_id, access);
    };
    let remove_member = move |person_id: &'static str| {
        let mut list = members.write();
        list.retain(|member| member.person_id != person_id);
    };
    let title = format!("Invite to {PROJECT_NAME}");
    rsx! {
        div { class: "flex items-start gap-3 pr-8",
            span { class: "gem-plate flex size-9 shrink-0 items-center justify-center rounded-lg [--gem:var(--info)]",
                LayersIcon { class: "size-4", stroke_width: 2.25 }
            }
            ModalHeader { class: "pr-0",
                ModalTitle { "{title}" }
                ModalDescription { "Teammates get the tasks, files and discussions of the project" }
            }
        }
        Combobox {
            items: candidates,
            value: Vec::new(),
            on_value_change: add_candidate,
            on_input_value_change: change_query,
            ComboboxInputGroup { class: "min-h-9 flex-nowrap gap-1.5 py-1 pr-1 pl-2.5",
                SearchIcon { class: "text-muted-foreground size-4 shrink-0" }
                ComboboxInput {
                    aria_label: "Add teammates by name or e-mail",
                    "placeholder": "Add teammates by name or e-mail",
                    class: "h-7",
                }
                RoleSelect {
                    label: "Access of the people you add",
                    value: default_access(),
                    options: ACCESS_LEVELS,
                    on_value_change: change_default_access,
                }
            }
            ComboboxContent { class: "p-1",
                ComboboxEmpty { "{empty_text}" }
                ComboboxList {
                    class: "max-h-64 overflow-y-auto empty:hidden",
                    each: draw_candidate,
                }
            }
        }
        section { aria_labelledby: "{heading_id}", class: "flex flex-col gap-2",
            div { class: "flex items-center gap-2",
                h3 {
                    id: "{heading_id}",
                    class: "text-muted-foreground text-xs font-medium",
                    "In this project"
                }
                Kbd {
                    MotionNumber { value: member_count }
                }
            }
            ul { class: MEMBERS,
                li { OwnerRow {} }
                for row in member_rows {
                    MemberItem {
                        key: "{row.key}",
                        member: row.item,
                        presence: row.presence,
                        motion: row_variants,
                        on_access_change: change_access,
                        on_remove: remove_member,
                    }
                }
            }
        }
        ModalFooter { class: "sm:justify-between",
            CopyButton {
                text: PROJECT_LINK,
                label: "Copy project link",
                glyph: CopyGlyph::Link,
                variant: ButtonVariant::Ghost,
                announcement: "Project link copied",
            }
            ModalCloseButton { "Done" }
        }
    }
}

fn invite_to_project(_: ()) -> Element {
    rsx! {
        InviteToProject {}
    }
}

/// Inviting teammates to a project: a search that adds them with an access,
/// and the members, each with an access to change or a way out.
#[component]
pub fn Modal04() -> Element {
    rsx! {
        ModalPreview {
            trigger_label: "Open the project invite dialog",
            size: ModalSize::Lg,
            content: invite_to_project,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
