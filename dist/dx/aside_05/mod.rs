use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowRightIcon, ArrowUpRightIcon, CalendarIcon, ChevronDownIcon, CircleCheckIcon, ClockIcon,
    HashIcon, Icon, IconProps, PencilIcon, UserIcon, UsersIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use self::parts::aside_frame::{AsideCloseButton, AsidePreview, AsideTitle};
use self::parts::motion::{SwapKind, row_variants_of};
use self::parts::people::{PEOPLE, Person};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::swap::Swap;
use self::parts::task_meta::{MetaGlyph, STATUS_ORDER, StatusId, status_meta_of};
use crate::components::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::mesh_tile::MeshTile;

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

fn row_icon_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some("size-3.5 shrink-0".to_string()),
        ..Default::default()
    };
    icon(props)
}

#[component]
fn PropertyRow(glyph: Element, label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "grid min-h-8 grid-cols-[6rem_1fr] items-center gap-2 text-[13px]",
            span { class: "text-muted-foreground flex items-center gap-2",
                {glyph}
                "{label}"
            }
            div { class: "flex min-w-0 flex-wrap items-center gap-1", {children} }
        }
    }
}

fn segment_style_of(status: StatusId) -> String {
    let color = status_meta_of(status).color;
    let count = task_count_of(status);
    format!("flex-grow:{count};background-color:{color}")
}

#[component]
fn StatusBreakdown() -> Element {
    let total = task_total();
    let done = task_count_of(StatusId::Done);
    let done_hundreds = done * 100;
    let exact_share = done_hundreds as f64 / total as f64;
    let done_share = exact_share.round();
    rsx! {
        section { "aria-label": "Progress", class: "flex flex-col gap-3",
            div { class: "flex items-baseline gap-2",
                h3 { class: "text-sm font-medium", "Progress" }
                span { class: "ml-auto text-sm font-medium tabular-nums", "{done_share}% done" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{done} of {total} tasks" }
            }
            div { "aria-hidden": "true", class: "flex h-2.5 w-full gap-0.5",
                for status in display_order() {
                    span {
                        key: "{status.value()}",
                        style: segment_style_of(status),
                        class: "block h-full basis-0 rounded-[3px]",
                    }
                }
            }
            ul { class: "grid grid-cols-2 gap-x-4 gap-y-1.5",
                for status in display_order() {
                    li {
                        key: "{status.value()}",
                        class: "flex items-center gap-2 text-xs",
                        MetaGlyph { meta: status_meta_of(status) }
                        span { class: "min-w-0 flex-1 truncate", "{status_meta_of(status).label}" }
                        span { class: "text-muted-foreground tabular-nums", "{task_count_of(status)}" }
                    }
                }
            }
        }
    }
}

#[component]
fn MemberRow(member: ProjectMember) -> Element {
    rsx! {
        div { class: "flex h-10 items-center gap-2.5",
            PersonAvatar {
                person: member.person,
                size: AvatarSize::Sm,
                presence: member.person.presence,
            }
            span { class: "min-w-0 flex-1 truncate text-[13px]", "{member.person.name}" }
            span { class: "text-muted-foreground text-xs", "{member.role}" }
        }
    }
}

/// A member row that opens or collapses as the list folds.
#[component]
fn FoldedMemberRow(
    member: ProjectMember,
    presence: PresenceRow,
    motion: PresenceMotion,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            MemberRow { member }
        }
    }
}

#[component]
fn ProjectMembers() -> Element {
    let mut is_expanded = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let hidden_count = MEMBERS.len() - SHOWN_MEMBERS;
    let expanded = is_expanded();
    let other_members = other_members_of(expanded);
    let other_rows = use_presence_list(
        &other_members,
        |member: &ProjectMember| member.person.id,
        PresenceMode::Sync,
    );
    let fold_label = fold_label_of(expanded, hidden_count);
    let chevron_class = fold_chevron_class_of(expanded);
    let toggle = move |_| {
        let next = !is_expanded();
        is_expanded.set(next);
    };
    rsx! {
        section { "aria-label": "Members", class: "flex flex-col gap-1",
            h3 { class: "flex items-baseline gap-2 text-sm font-medium",
                "Members"
                span { class: "text-muted-foreground text-xs font-normal tabular-nums",
                    "{MEMBERS.len()}"
                }
            }
            ul { class: "flex flex-col",
                for member in MEMBERS[..SHOWN_MEMBERS].iter() {
                    li { key: "{member.person.id}",
                        MemberRow { member: *member }
                    }
                }
                for row in other_rows.rows() {
                    FoldedMemberRow {
                        key: "{row.key}",
                        member: row.item,
                        presence: row.presence,
                        motion: row_variants,
                    }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: toggle,
                class: "text-muted-foreground -ml-2.5 self-start",
                aria_expanded: "{expanded}",
                ChevronDownIcon { class: chevron_class }
                AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                    Swap { swap_key: fold_label.clone(), kind: SwapKind::Label, "{fold_label}" }
                }
            }
        }
    }
}

#[component]
fn ProjectDetails() -> Element {
    let lead = PEOPLE[1];
    rsx! {
        div { class: "flex flex-col gap-6 p-5",
            div { class: "flex flex-col gap-4",
                div { class: "flex items-start gap-3",
                    MeshTile {
                        seed: "Atlas redesign",
                        color: "var(--primary)",
                        class: "size-10 rounded-lg",
                    }
                    div { class: "flex min-w-0 flex-1 flex-col gap-1",
                        AsideTitle { "Atlas redesign" }
                        p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                            span { class: "tabular-nums", "ATL" }
                            span { "aria-hidden": "true", "·" }
                            span {
                                style: "--chip:var(--success)",
                                class: STATUS_CHIP,
                                CircleCheckIcon { class: "size-3", stroke_width: 2.25 }
                                "On track"
                            }
                        }
                    }
                    AsideCloseButton { label: "Close project details", class: "-mt-1 -mr-2" }
                }
                div { class: "flex gap-2",
                    Button { href: "#", size: ButtonSize::Sm,
                        "Open project"
                        ArrowUpRightIcon {}
                    }
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        href: "#",
                        PencilIcon {}
                        "Edit"
                    }
                }
            }
            div { class: "flex flex-col gap-0.5",
                PropertyRow { glyph: row_icon_of(UserIcon), label: "Lead",
                    PersonAvatar { person: lead, size: AvatarSize::Xs }
                    "{lead.name}"
                }
                PropertyRow { glyph: row_icon_of(CalendarIcon), label: "Dates",
                    span { class: "tabular-nums", "Oct 6" }
                    ArrowRightIcon { class: "text-muted-foreground size-3" }
                    span { class: "tabular-nums", "Dec 12" }
                    span { class: "text-muted-foreground ml-1 text-xs", "67 days" }
                }
                PropertyRow { glyph: row_icon_of(UsersIcon), label: "Teams",
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "Product"
                    }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "Platform"
                    }
                }
                PropertyRow { glyph: row_icon_of(ClockIcon), label: "Budget",
                    span { class: "tabular-nums", "320 h" }
                    span { class: "text-muted-foreground text-xs tabular-nums", "106 h left" }
                }
                PropertyRow { glyph: row_icon_of(HashIcon), label: "Labels",
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "Design system"
                    }
                    Badge {
                        variant: BadgeVariant::Secondary,
                        class: "text-muted-foreground",
                        "Q4"
                    }
                }
            }
            p { class: "bg-foreground/[0.03] rounded-xl px-3.5 py-3 text-[13px] leading-5",
                "Move every screen of the web app to the new components, starting with the timesheet and the task board."
            }
            StatusBreakdown {}
            ProjectMembers {}
            dl { class: "flex flex-col gap-2.5",
                for fact in FACTS.iter() {
                    div {
                        key: "{fact.label}",
                        class: "flex items-baseline gap-3 text-xs",
                        dt { class: "text-muted-foreground w-24 shrink-0", "{fact.label}" }
                        dd { class: "tabular-nums", "{fact.value}" }
                    }
                }
            }
        }
    }
}

fn project_details(_: ()) -> Element {
    rsx! {
        ProjectDetails {}
    }
}

/// A project's details: its properties, progress by status and members.
#[component]
pub fn Aside05() -> Element {
    rsx! {
        AsidePreview { trigger_label: "Open project details", content: project_details }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
