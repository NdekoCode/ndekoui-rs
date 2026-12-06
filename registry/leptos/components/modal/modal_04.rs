use leptos::prelude::*;
use ndekoui_leptos::icons::{LayersIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

fn access_of(members: &[ProjectMember], person_id: &str) -> Option<&'static str> {
    let mut list = members.iter();
    let found = list.find(|member| member.person_id == person_id);
    found.map(|member| member.access)
}

fn draw_candidate(candidate: ItemLabel) -> AnyView {
    let Some(person) = person_by_id(&candidate.value) else {
        return ().into_any();
    };
    view! {
        <ComboboxItem value=candidate.value class="h-auto py-1.5">
            <PersonAvatar person=person size=AvatarSize::Sm presence=person.presence />
            <span class="flex min-w-0 flex-col">
                <span class="truncate text-[13px]">{person.name}</span>
                <span class="text-muted-foreground truncate text-xs">{person.email}</span>
            </span>
        </ComboboxItem>
    }
    .into_any()
}

#[component]
fn MemberRow(
    person_id: &'static str,
    #[prop(into)] access: Signal<&'static str>,
    #[prop(into)] on_access_change: Callback<(&'static str, &'static str)>,
    #[prop(into)] on_remove: Callback<&'static str>,
) -> impl IntoView {
    let Some(person) = person_by_id(person_id) else {
        return ().into_any();
    };
    let change_access = move |level: &'static str| on_access_change.run((person_id, level));
    let remove = move |_| on_remove.run(person_id);
    let access_label = format!("Access of {}", person.name);
    let remove_label = format!("Remove {} from the project", person.name);
    view! {
        <div class=ROW>
            <PersonAvatar person=person presence=person.presence />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="truncate text-[13px] leading-tight font-medium">{person.name}</p>
                <p class="text-muted-foreground truncate text-xs leading-tight">{person.email}</p>
            </div>
            <RoleSelect
                label=access_label
                value=access
                options=ACCESS_LEVELS
                on_value_change=change_access
            />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                on_click=remove
                class="text-muted-foreground"
            >
                <XIcon />
            </Button>
        </div>
    }
    .into_any()
}

/// A member's row, opening as it joins and collapsing as it leaves.
#[component]
fn MemberItem(
    member: ProjectMember,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    members: RwSignal<Vec<ProjectMember>>,
    on_access_change: Callback<(&'static str, &'static str)>,
    on_remove: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let person_id = member.person_id;
    let first_access = member.access;
    // A leaving row keeps the access it last had.
    let access = Memo::new(move |previous: Option<&&'static str>| {
        let current = members.with(|list| access_of(list, person_id));
        let kept = current.or(previous.copied());
        kept.unwrap_or(first_access)
    });
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <MemberRow
                person_id=person_id
                access=access
                on_access_change=on_access_change
                on_remove=on_remove
            />
        </li>
    }
}

#[component]
fn OwnerRow() -> impl IntoView {
    view! {
        <div class=OWNER_ROW>
            <PersonAvatar person=CURRENT_USER presence=CURRENT_USER.presence />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="flex items-center gap-1.5 text-[13px] leading-tight font-medium">
                    <span class="truncate">{CURRENT_USER.name}</span>
                    <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                        "You"
                    </Badge>
                </p>
                <p class="text-muted-foreground truncate text-xs leading-tight">
                    {CURRENT_USER.email}
                </p>
            </div>
            <span class="text-muted-foreground text-xs">"Owner"</span>
        </div>
    }
}

#[component]
fn InviteToProject() -> impl IntoView {
    let members = RwSignal::new(INITIAL_MEMBERS.to_vec());
    let query = RwSignal::new(String::new());
    let default_access = RwSignal::new("edit");
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let candidates = Signal::derive(move || members.with(|list| candidates_of(list)));
    let member_count = Signal::derive(move || members.with(|list| member_count_of(list)));
    let empty_text = move || query.with(|typed| empty_text_of(typed));
    let rows = use_presence_list(
        members,
        |member: &ProjectMember| member.person_id,
        PresenceMode::Sync,
    );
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
            access: default_access.get_untracked(),
        };
        members.update(|list| list.insert(0, added));
        query.set(String::new());
    };
    let change_access = Callback::new(move |(person_id, access): (&'static str, &'static str)| {
        members.update(|list| set_access(list, person_id, access));
    });
    let remove_member = Callback::new(move |person_id: &'static str| {
        members.update(|list| list.retain(|member| member.person_id != person_id));
    });
    let each = Callback::new(draw_candidate);
    let no_value = Vec::<String>::new();
    let title = format!("Invite to {PROJECT_NAME}");
    view! {
        <div class="flex items-start gap-3 pr-8">
            <span class="gem-plate flex size-9 shrink-0 items-center justify-center rounded-lg [--gem:var(--info)]">
                <LayersIcon class="size-4" stroke_width=2.25 />
            </span>
            <ModalHeader class="pr-0">
                <ModalTitle>{title}</ModalTitle>
                <ModalDescription>
                    "Teammates get the tasks, files and discussions of the project"
                </ModalDescription>
            </ModalHeader>
        </div>
        <Combobox
            items=candidates
            value=no_value
            on_value_change=add_candidate
            on_input_value_change=change_query
        >
            <ComboboxInputGroup class="min-h-9 flex-nowrap gap-1.5 py-1 pr-1 pl-2.5">
                <SearchIcon class="text-muted-foreground size-4 shrink-0" />
                <ComboboxInput
                    attr:aria-label="Add teammates by name or e-mail"
                    attr:placeholder="Add teammates by name or e-mail"
                    class="h-7"
                />
                <RoleSelect
                    label="Access of the people you add"
                    value=default_access
                    options=ACCESS_LEVELS
                    on_value_change=change_default_access
                />
            </ComboboxInputGroup>
            <ComboboxContent class="p-1">
                <ComboboxEmpty>{empty_text}</ComboboxEmpty>
                <ComboboxList class="max-h-64 overflow-y-auto empty:hidden" each=each />
            </ComboboxContent>
        </Combobox>
        <section aria-labelledby=labelled_by class="flex flex-col gap-2">
            <div class="flex items-center gap-2">
                <h3 id=heading_id class="text-muted-foreground text-xs font-medium">
                    "In this project"
                </h3>
                <Kbd>
                    <MotionNumber value=member_count />
                </Kbd>
            </div>
            <ul class=MEMBERS>
                <li>
                    <OwnerRow />
                </li>
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <MemberItem
                        member=row.item
                        presence=row.presence
                        motion=row_variants
                        members=members
                        on_access_change=change_access
                        on_remove=remove_member
                    />
                </For>
            </ul>
        </section>
        <ModalFooter class="sm:justify-between">
            <CopyButton
                text=PROJECT_LINK
                label="Copy project link"
                glyph=CopyGlyph::Link
                variant=ButtonVariant::Ghost
                announcement="Project link copied"
            />
            <ModalCloseButton>"Done"</ModalCloseButton>
        </ModalFooter>
    }
}

/// Inviting teammates to a project: a search that adds them with an access,
/// and the members, each with an access to change or a way out.
#[component]
pub fn Modal04() -> impl IntoView {
    view! {
        <ModalPreview trigger_label="Open the project invite dialog" size=ModalSize::Lg>
            <InviteToProject />
        </ModalPreview>
    }
}
