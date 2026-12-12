use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ArrowRightIcon, ArrowUpRightIcon, CalendarIcon, ChevronDownIcon, CircleCheckIcon, ClockIcon,
    HashIcon, Icon, IconProps, PencilIcon, UserIcon, UsersIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle};
use super::parts::motion::{SwapKind, row_variants_of};
use super::parts::people::{PEOPLE, Person};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;
use super::parts::task_meta::{MetaGlyph, STATUS_ORDER, StatusId, status_meta_of};
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProjectMember {
    person: Person,
    role: &'static str,
}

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

const FOLD_CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

const STATUS_CHIP: &str =
    "chip-3d inline-flex h-5 items-center gap-1 rounded-md px-1.5 font-medium";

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

/// The statuses from done back to backlog.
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

fn fold_chevron_class_of(is_expanded: bool) -> String {
    if is_expanded {
        return cn(&[FOLD_CHEVRON, "rotate-180"]);
    }
    cn(&[FOLD_CHEVRON])
}

/// The members drawn below the first ones: all of them while the list is
/// expanded, none otherwise.
fn other_members_of(is_expanded: bool) -> Vec<ProjectMember> {
    if !is_expanded {
        return Vec::new();
    }
    MEMBERS[SHOWN_MEMBERS..].to_vec()
}

fn row_icon_of(icon: Icon) -> AnyView {
    let props = IconProps::builder().class("size-3.5 shrink-0").build();
    icon(props)
}

#[component]
fn PropertyRow(icon: Icon, label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class="grid min-h-8 grid-cols-[6rem_1fr] items-center gap-2 text-[13px]">
            <span class="text-muted-foreground flex items-center gap-2">
                {row_icon_of(icon)} {label}
            </span>
            <div class="flex min-w-0 flex-wrap items-center gap-1">{children()}</div>
        </div>
    }
}

#[component]
fn StatusBreakdown() -> impl IntoView {
    let total = task_total();
    let done = task_count_of(StatusId::Done);
    let done_hundreds = done * 100;
    let exact_share = done_hundreds as f64 / total as f64;
    let done_share = exact_share.round();
    let segments = display_order()
        .into_iter()
        .map(|status| {
            let color = status_meta_of(status).color;
            let count = task_count_of(status);
            let segment_style = format!("flex-grow:{count};background-color:{color}");
            view! { <span style=segment_style class="block h-full basis-0 rounded-[3px]"></span> }
        })
        .collect_view();
    let legend = display_order()
        .into_iter()
        .map(|status| {
            let meta = status_meta_of(status);
            view! {
                <li class="flex items-center gap-2 text-xs">
                    <MetaGlyph meta=meta />
                    <span class="min-w-0 flex-1 truncate">{meta.label}</span>
                    <span class="text-muted-foreground tabular-nums">{task_count_of(status)}</span>
                </li>
            }
        })
        .collect_view();
    view! {
        <section aria-label="Progress" class="flex flex-col gap-3">
            <div class="flex items-baseline gap-2">
                <h3 class="text-sm font-medium">"Progress"</h3>
                <span class="ml-auto text-sm font-medium tabular-nums">
                    {format!("{done_share}% done")}
                </span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {format!("{done} of {total} tasks")}
                </span>
            </div>
            <div aria-hidden="true" class="flex h-2.5 w-full gap-0.5">
                {segments}
            </div>
            <ul class="grid grid-cols-2 gap-x-4 gap-y-1.5">{legend}</ul>
        </section>
    }
    .into_any()
}

#[component]
fn MemberRow(member: ProjectMember) -> impl IntoView {
    view! {
        <div class="flex h-10 items-center gap-2.5">
            <PersonAvatar person=member.person size=AvatarSize::Sm presence=member.person.presence />
            <span class="min-w-0 flex-1 truncate text-[13px]">{member.person.name}</span>
            <span class="text-muted-foreground text-xs">{member.role}</span>
        </div>
    }
}

/// A member row that opens or collapses as the list folds.
#[component]
fn FoldedMemberRow(
    member: ProjectMember,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <MemberRow member=member />
        </li>
    }
}

#[component]
fn ProjectMembers() -> impl IntoView {
    let is_expanded = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let hidden_count = MEMBERS.len() - SHOWN_MEMBERS;
    let other_members = Signal::derive(move || other_members_of(is_expanded.get()));
    let other_rows = use_presence_list(
        other_members,
        |member: &ProjectMember| member.person.id,
        PresenceMode::Sync,
    );
    let fold_label = Signal::derive(move || fold_label_of(is_expanded.get(), hidden_count));
    let chevron_class = Signal::derive(move || fold_chevron_class_of(is_expanded.get()));
    let toggle = move |_| is_expanded.update(|expanded| *expanded = !*expanded);
    let first_rows = MEMBERS[..SHOWN_MEMBERS]
        .iter()
        .map(|member| {
            view! {
                <li>
                    <MemberRow member=*member />
                </li>
            }
        })
        .collect_view();
    view! {
        <section aria-label="Members" class="flex flex-col gap-1">
            <h3 class="flex items-baseline gap-2 text-sm font-medium">
                "Members"
                <span class="text-muted-foreground text-xs font-normal tabular-nums">
                    {MEMBERS.len()}
                </span>
            </h3>
            <ul class="flex flex-col">
                {first_rows}
                <For each=move || other_rows.rows() key=|row| row.key let:row>
                    <FoldedMemberRow member=row.item presence=row.presence motion=row_variants />
                </For>
            </ul>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=toggle
                class="text-muted-foreground -ml-2.5 self-start"
                attr:aria-expanded=move || is_expanded.get().to_string()
            >
                <ChevronDownIcon class=chevron_class />
                <AnimatedSize axis=SizeAxis::Width r#as=AnimatedSizeAs::Span>
                    <Swap swap_key=fold_label kind=SwapKind::Label>
                        {move || fold_label.get()}
                    </Swap>
                </AnimatedSize>
            </Button>
        </section>
    }
    .into_any()
}

#[component]
fn ProjectDetails() -> impl IntoView {
    let lead = PEOPLE[1];
    let facts = FACTS
        .iter()
        .map(|fact| {
            view! {
                <div class="flex items-baseline gap-3 text-xs">
                    <dt class="text-muted-foreground w-24 shrink-0">{fact.label}</dt>
                    <dd class="tabular-nums">{fact.value}</dd>
                </div>
            }
        })
        .collect_view();
    let header = view! {
        <div class="flex flex-col gap-4">
            <div class="flex items-start gap-3">
                <MeshTile seed="Atlas redesign" color="var(--primary)" class="size-10 rounded-lg" />
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <AsideTitle>"Atlas redesign"</AsideTitle>
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <span class="tabular-nums">"ATL"</span>
                        <span aria-hidden="true">"·"</span>
                        <span style="--chip:var(--success)" class=STATUS_CHIP>
                            <CircleCheckIcon class="size-3" stroke_width=2.25 />
                            "On track"
                        </span>
                    </p>
                </div>
                <AsideCloseButton label="Close project details" class="-mt-1 -mr-2" />
            </div>
            <div class="flex gap-2">
                <Button href="#" size=ButtonSize::Sm>
                    "Open project"
                    <ArrowUpRightIcon />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm href="#">
                    <PencilIcon />
                    "Edit"
                </Button>
            </div>
        </div>
    }
    .into_any();
    let properties = view! {
        <div class="flex flex-col gap-0.5">
            <PropertyRow icon=UserIcon label="Lead">
                <PersonAvatar person=lead size=AvatarSize::Xs />
                {lead.name}
            </PropertyRow>
            <PropertyRow icon=CalendarIcon label="Dates">
                <span class="tabular-nums">"Oct 6"</span>
                <ArrowRightIcon class="text-muted-foreground size-3" />
                <span class="tabular-nums">"Dec 12"</span>
                <span class="text-muted-foreground ml-1 text-xs">"67 days"</span>
            </PropertyRow>
            <PropertyRow icon=UsersIcon label="Teams">
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                    "Product"
                </Badge>
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                    "Platform"
                </Badge>
            </PropertyRow>
            <PropertyRow icon=ClockIcon label="Budget">
                <span class="tabular-nums">"320 h"</span>
                <span class="text-muted-foreground text-xs tabular-nums">"106 h left"</span>
            </PropertyRow>
            <PropertyRow icon=HashIcon label="Labels">
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                    "Design system"
                </Badge>
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                    "Q4"
                </Badge>
            </PropertyRow>
        </div>
    }
    .into_any();
    view! {
        <div class="flex flex-col gap-6 p-5">
            {header}
            {properties}
            <p class="bg-foreground/[0.03] rounded-xl px-3.5 py-3 text-[13px] leading-5">
                "Move every screen of the web app to the new components, starting with the timesheet and the task board."
            </p>
            <StatusBreakdown />
            <ProjectMembers />
            <dl class="flex flex-col gap-2.5">{facts}</dl>
        </div>
    }
}

/// A project's details: its properties, progress by status and members.
#[component]
pub fn Aside05() -> impl IntoView {
    view! {
        <AsidePreview trigger_label="Open project details">
            <ProjectDetails />
        </AsidePreview>
    }
}
