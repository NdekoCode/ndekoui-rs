use std::f64::consts::PI;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, Icon, IconProps, MessageCircleIcon,
    PlusIcon, SendIcon, StarIcon, UsersIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use self::parts::aside_frame::{ASIDE_SURFACE, AsideCloseButton, AsidePreview, AsideTitle};
use self::parts::copy_icon_button::{CopyGlyph, CopyIconButton};
use self::parts::motion::{LAYOUT_SLIDE, chip_variants_of, row_variants_of};
use self::parts::people::{PEOPLE, Person, first_name_of, people_by_ids, person_by_id};
use self::parts::person_avatar::{AvatarSize, PersonAvatar};
use self::parts::swap::Swap;
use self::parts::task_meta::{
    IssueType, IssueTypeGem, MetaGlyph, PriorityId, STATUS_ORDER, StatusId, icon_view,
    priority_meta_of, status_id_of, status_meta_of,
};
use crate::components::motion_number::MotionNumber;
use crate::components::badge::{Badge, BadgeVariant};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::checkbox::Checkbox;
use crate::components::chip::Chip;
use crate::components::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::textarea::Textarea;

#[derive(Clone, Copy, PartialEq, Eq)]
struct SubIssue {
    id: &'static str,
    number: &'static str,
    title: &'static str,
    is_done: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct Comment {
    id: String,
    author_id: &'static str,
    text: String,
    time: &'static str,
}

const TASK_NUMBER: &str = "LAT-142";

const TASK_LINK: &str = "https://lattice.example/tasks/LAT-142";

const AUTHOR_ID: &str = "amara";

const SUB_ISSUES: [SubIssue; 4] = [
    SubIssue {
        id: "sub-1",
        number: "LAT-143",
        title: "List the steps people skip today",
        is_done: true,
    },
    SubIssue {
        id: "sub-2",
        number: "LAT-144",
        title: "Draw the checklist at 375 px",
        is_done: true,
    },
    SubIssue {
        id: "sub-3",
        number: "LAT-145",
        title: "Write the empty state of each step",
        is_done: false,
    },
    SubIssue {
        id: "sub-4",
        number: "LAT-146",
        title: "Review the flow with support",
        is_done: false,
    },
];

const RING_RADIUS: f64 = 6.0;

const RING_LENGTH: f64 = 2.0 * PI * RING_RADIUS;

const PROPERTY_ROW: &str = "grid min-h-8 grid-cols-[6.5rem_1fr] items-center gap-2";

const PROPERTY_LABEL: &str = "text-muted-foreground flex items-center gap-2 text-[13px]";

const PROPERTY_VALUE: &str = "flex min-w-0 flex-wrap items-center gap-1";

const STATUS_TRIGGER: &str = "chip-3d focus-visible:ring-ring/25 inline-flex h-6 cursor-pointer items-center overflow-hidden rounded-md px-1.5 text-xs font-medium outline-none focus-visible:ring-[3px]";

const ADD_ASSIGNEE: &str = "hairline-border border-foreground/25 text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex size-6 cursor-pointer items-center justify-center rounded-full border-dashed outline-none focus-visible:ring-[3px]";

const SUB_ISSUE_TITLE: &str =
    "truncate decoration-transparent transition-[color,text-decoration-color] duration-200";

const HEADER: &str = "sticky top-0 z-10 flex h-12 shrink-0 items-center gap-1 px-3";

const COMPOSER: &str = "sticky bottom-0 flex items-end gap-2 px-5 pt-2 pb-4";

fn first_comments() -> Vec<Comment> {
    vec![
        Comment {
            id: "comment-1".to_string(),
            author_id: "lucas",
            text: "The second step can merge with the first on small screens.".to_string(),
            time: "2 h ago",
        },
        Comment {
            id: "comment-2".to_string(),
            author_id: "priya",
            text: "I can take the empty states once the copy is in.".to_string(),
            time: "40 min ago",
        },
    ]
}

fn favourite_label_of(is_favourite: bool) -> &'static str {
    if is_favourite {
        return "Remove from favourites";
    }
    "Add to favourites"
}

fn star_class_of(is_favourite: bool) -> &'static str {
    if is_favourite {
        return "text-warning-foreground";
    }
    "text-muted-foreground"
}

fn sub_issue_title_class_of(is_done: bool) -> String {
    if is_done {
        return cn(&[
            SUB_ISSUE_TITLE,
            "text-muted-foreground decoration-muted-foreground/60 line-through",
        ]);
    }
    cn(&[SUB_ISSUE_TITLE])
}

fn is_done_of(sub_issues: &[SubIssue], issue_id: &str) -> bool {
    sub_issues
        .iter()
        .any(|issue| issue.id == issue_id && issue.is_done)
}

fn done_count_of(sub_issues: &[SubIssue]) -> usize {
    sub_issues.iter().filter(|issue| issue.is_done).count()
}

fn with_toggled_issue(sub_issues: &[SubIssue], issue_id: &str) -> Vec<SubIssue> {
    let mut next = sub_issues.to_vec();
    let found = next.iter_mut().find(|issue| issue.id == issue_id);
    if let Some(issue) = found {
        issue.is_done = !issue.is_done;
    }
    next
}

fn with_toggled_assignee(
    assignee_ids: &[&'static str],
    person_id: &'static str,
) -> Vec<&'static str> {
    let is_assigned = assignee_ids.contains(&person_id);
    if is_assigned {
        let kept = assignee_ids.iter().filter(|id| **id != person_id);
        return kept.copied().collect();
    }
    let mut next = assignee_ids.to_vec();
    next.push(person_id);
    next
}

fn remaining_of(done: usize, total: usize) -> f64 {
    let share = done as f64 / total as f64;
    RING_LENGTH * (1.0 - share)
}

fn count_value_of(count: usize) -> f64 {
    count as f64
}

fn row_icon_of(icon: Icon) -> Element {
    let props = IconProps {
        class: Some("size-3.5 shrink-0".to_string()),
        ..Default::default()
    };
    icon(props)
}

/// The assignees as one text, so a change of them slides the chips.
fn layout_of(assignees: &[Person]) -> String {
    let ids: Vec<&str> = assignees.iter().map(|person| person.id).collect();
    ids.join(" ")
}

#[component]
fn PropertyRow(glyph: Element, label: &'static str, children: Element) -> Element {
    rsx! {
        div { class: PROPERTY_ROW,
            span { class: PROPERTY_LABEL,
                {glyph}
                "{label}"
            }
            div { class: PROPERTY_VALUE, {children} }
        }
    }
}

#[component]
fn StatusMenu(status: Signal<StatusId>) -> Element {
    let mut status = status;
    let current = status();
    let meta = status_meta_of(current);
    let label = format!("Status: {}. Change status", meta.label);
    let chip_style = format!("--chip:{}", meta.color);
    let change_status = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            status.set(picked);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: STATUS_TRIGGER, aria_label: label, style: chip_style,
                Swap { swap_key: current.value(), class: "gap-1",
                    {icon_view(meta.icon, "size-3", 2.25)}
                    "{meta.label}"
                }
            }
            DropdownMenuContent { class: "w-44",
                DropdownMenuLabel { "Status" }
                DropdownMenuRadioGroup { value: current.value(), on_value_change: change_status,
                    for status_id in STATUS_ORDER {
                        DropdownMenuRadioItem {
                            key: "{status_id.value()}",
                            value: status_id.value(),
                            close_on_click: true,
                            MetaGlyph {
                                meta: status_meta_of(status_id),
                                class: "size-4",
                            }
                            "{status_meta_of(status_id).label}"
                        }
                    }
                }
            }
        }
    }
}

/// An assignee's chip, scaling in and out as they join or leave.
#[component]
fn AssigneeChip(person: Person, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Badge {
                variant: BadgeVariant::Secondary,
                class: "text-muted-foreground h-6 gap-1.5 pr-2 pl-0.5",
                PersonAvatar { person, size: AvatarSize::Xs }
                "{first_name_of(&person)}"
            }
        }
    }
}

/// The assignees' row: their chips slide as one joins or leaves, followed
/// by a menu to add or remove them.
#[component]
fn AssigneesRow(assignee_ids: Signal<Vec<&'static str>>) -> Element {
    let mut assignee_ids = assignee_ids;
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces_motion = should_reduce_motion();
    let variants = chip_variants_of(reduces_motion);
    let assignees = people_by_ids(&assignee_ids.read());
    let slide = use_layout_slide();
    let layout = layout_of(&assignees);
    // Before the list pops its leaving chips, so the slide reads where the
    // others stood.
    slide.follow(&layout, &LAYOUT_SLIDE, reduces_motion);
    let chips = use_presence_list(
        &assignees,
        |person: &Person| person.id,
        PresenceMode::PopLayout,
    );
    let current_ids = assignee_ids.read().clone();
    rsx! {
        div { class: PROPERTY_ROW,
            span { class: PROPERTY_LABEL,
                {row_icon_of(UsersIcon)}
                "Assignees"
            }
            div {
                class: PROPERTY_VALUE,
                "data-ndekoui-slide": slide.mark(),
                onmounted: move |event| slide.on_mounted(event),
                for row in chips.rows() {
                    AssigneeChip {
                        key: "{row.key}",
                        person: row.item,
                        presence: row.presence,
                        motion: variants,
                    }
                }
                span { class: "flex",
                    DropdownMenu {
                        DropdownMenuTrigger {
                            class: ADD_ASSIGNEE,
                            aria_label: "Add or remove assignees",
                            PlusIcon { class: "size-3.5" }
                        }
                        DropdownMenuContent { class: "w-52",
                            DropdownMenuLabel { "Assignees" }
                            for person in PEOPLE {
                                DropdownMenuCheckboxItem {
                                    key: "{person.id}",
                                    checked: current_ids.contains(&person.id),
                                    on_checked_change: move |_: bool| {
                                        let next = with_toggled_assignee(&assignee_ids.read(), person.id);
                                        assignee_ids.set(next);
                                    },
                                    PersonAvatar { person, size: AvatarSize::Xs }
                                    "{person.name}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ProgressRing(done: usize, total: usize) -> Element {
    let remaining = remaining_of(done, total);
    rsx! {
        svg {
            "viewBox": "0 0 16 16",
            "aria-hidden": "true",
            class: "size-4 -rotate-90",
            circle {
                "cx": "8",
                "cy": "8",
                "r": "{RING_RADIUS}",
                "fill": "none",
                "stroke-width": "2",
                class: "stroke-foreground/10",
            }
            circle {
                "cx": "8",
                "cy": "8",
                "r": "{RING_RADIUS}",
                "fill": "none",
                "stroke-width": "2",
                "stroke-linecap": "round",
                "stroke-dasharray": "{RING_LENGTH}",
                "stroke-dashoffset": "{remaining}",
                class: "stroke-success transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong)",
            }
        }
    }
}

#[component]
fn SubIssueRow(issue: SubIssue, sub_issues: Signal<Vec<SubIssue>>) -> Element {
    let mut sub_issues = sub_issues;
    let checkbox_id = use_id();
    let is_done = is_done_of(&sub_issues.read(), issue.id);
    let toggle = move |_: bool| {
        let next = with_toggled_issue(&sub_issues.read(), issue.id);
        sub_issues.set(next);
    };
    rsx! {
        li { class: "flex min-h-8 items-center gap-2.5",
            Checkbox {
                id: "{checkbox_id}",
                checked: is_done,
                on_checked_change: toggle,
            }
            label {
                r#for: "{checkbox_id}",
                class: "flex min-w-0 flex-1 cursor-pointer items-baseline gap-2 text-[13px]",
                span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                    "{issue.number}"
                }
                span { class: sub_issue_title_class_of(is_done), "{issue.title}" }
            }
        }
    }
}

#[component]
fn CommentRow(comment: Comment) -> Element {
    let author = person_by_id(comment.author_id);
    let Some(author) = author else {
        return rsx! {};
    };
    rsx! {
        div { class: "flex gap-2.5 pb-3",
            PersonAvatar { person: author, size: AvatarSize::Sm }
            div { class: "flex min-w-0 flex-col gap-0.5",
                p { class: "text-xs",
                    span { class: "font-medium", "{author.name}" }
                    span { class: "text-muted-foreground", " · {comment.time}" }
                }
                p { class: "text-[13px] leading-5", "{comment.text}" }
            }
        }
    }
}

/// A comment's row, opening as it joins the list.
#[component]
fn CommentItem(comment: Comment, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            CommentRow { comment }
        }
    }
}

/// Adds the draft as a comment, then empties it.
fn post(mut comments: Signal<Vec<Comment>>, mut draft: Signal<String>) {
    let text = draft.read().trim().to_string();
    if text.is_empty() {
        return;
    }
    let id = format!("comment-{}", comments.read().len() + 1);
    comments.write().push(Comment {
        id,
        author_id: AUTHOR_ID,
        text,
        time: "just now",
    });
    draft.set(String::new());
}

#[component]
fn TaskDetails() -> Element {
    let status = use_signal(|| StatusId::InProgress);
    let mut is_favourite = use_signal(|| false);
    let assignee_ids = use_signal(|| vec!["amara", "priya"]);
    let sub_issues = use_signal(|| SUB_ISSUES.to_vec());
    let comments = use_signal(first_comments);
    let mut draft = use_signal(String::new);
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = row_variants_of(should_reduce_motion());
    let comment_field_id = use_id();
    let done_count = done_count_of(&sub_issues.read());
    let total = SUB_ISSUES.len();
    let can_post = !draft.read().trim().is_empty();
    let favourite = is_favourite();
    let priority = priority_meta_of(PriorityId::High);
    let shown_comments = comments.read().clone();
    let comment_rows = use_presence_list(
        &shown_comments,
        |comment: &Comment| comment.id.clone(),
        PresenceMode::Sync,
    );
    let header_class = cn(&[HEADER, ASIDE_SURFACE]);
    let composer_class = cn(&[COMPOSER, ASIDE_SURFACE]);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        post(comments, draft);
    };
    let post_on_shortcut = move |event: KeyboardEvent| {
        let is_enter = event.key() == Key::Enter;
        let modifiers = event.modifiers();
        let has_modifier = modifiers.meta() || modifiers.ctrl();
        let is_shortcut = is_enter && has_modifier;
        if is_shortcut {
            event.prevent_default();
            post(comments, draft);
        }
    };
    rsx! {
        div { class: "flex min-h-full flex-col",
            div { class: header_class,
                span { class: "text-muted-foreground flex min-w-0 flex-1 items-center gap-1.5 px-2 text-xs",
                    span { class: "truncate", "Product" }
                    span { "aria-hidden": "true", "/" }
                    span { class: "text-foreground tabular-nums", "{TASK_NUMBER}" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    onclick: move |_| is_favourite.set(!favourite),
                    aria_label: favourite_label_of(favourite),
                    aria_pressed: "{favourite}",
                    Swap { swap_key: favourite.to_string(),
                        StarIcon { class: star_class_of(favourite) }
                    }
                }
                CopyIconButton {
                    text: TASK_LINK,
                    glyph: CopyGlyph::Link,
                    label: format!("Copy the link to {TASK_NUMBER}"),
                    announcement: "Link copied",
                }
                AsideCloseButton { label: "Close task" }
            }
            div { class: "flex flex-1 flex-col gap-6 px-5 pt-1 pb-5",
                div { class: "flex flex-col gap-2",
                    p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                        IssueTypeGem { issue_type: IssueType::Story }
                        span { class: "tabular-nums", "{TASK_NUMBER}" }
                        span { "aria-hidden": "true", "·" }
                        span { "Created Nov 3" }
                    }
                    AsideTitle { class: "text-balance", "Redraw the onboarding checklist for small screens" }
                }
                div { class: "flex flex-col gap-0.5",
                    PropertyRow { glyph: row_icon_of(CircleDashedIcon), label: "Status",
                        StatusMenu { status }
                    }
                    PropertyRow { glyph: row_icon_of(priority.icon), label: "Priority",
                        Chip { color: priority.color, class: "h-6 px-1.5",
                            {icon_view(priority.icon, "size-3", 2.25)}
                            "{priority.label}"
                        }
                    }
                    AssigneesRow { assignee_ids }
                    PropertyRow { glyph: row_icon_of(HashIcon), label: "Labels",
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground h-6",
                            "Design"
                        }
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground h-6",
                            "Onboarding"
                        }
                    }
                    PropertyRow { glyph: row_icon_of(CalendarIcon), label: "Due date",
                        span { class: "text-[13px]", "Nov 8" }
                        span { class: "text-muted-foreground text-xs", "in 3 days" }
                    }
                    PropertyRow { glyph: row_icon_of(ClockIcon), label: "Estimate",
                        span { class: "text-[13px] tabular-nums", "4h" }
                        span { class: "text-muted-foreground text-xs tabular-nums", "2h 15m logged" }
                    }
                }
                p { class: "bg-foreground/[0.03] rounded-xl px-3.5 py-3 text-[13px] leading-5",
                    "New people skip two of the five steps on a phone. Redraw the list so every step fits one screen and says what is left."
                }
                section { "aria-label": "Sub-issues", class: "flex flex-col gap-2",
                    div { class: "flex items-center gap-2",
                        h3 { class: "text-sm font-medium", "Sub-issues" }
                        span { class: "text-muted-foreground ml-auto flex items-center gap-1.5 text-xs",
                            ProgressRing { done: done_count, total }
                            span { class: "flex tabular-nums",
                                MotionNumber { value: count_value_of(done_count) }
                                "/{total} done"
                            }
                        }
                    }
                    ul { class: "flex flex-col",
                        for issue in SUB_ISSUES {
                            SubIssueRow {
                                key: "{issue.id}",
                                issue,
                                sub_issues,
                            }
                        }
                    }
                }
                section { "aria-label": "Comments", class: "flex flex-col gap-3",
                    h3 { class: "flex items-center gap-2 text-sm font-medium",
                        MessageCircleIcon { class: "text-muted-foreground size-4" }
                        "Comments"
                    }
                    ul { class: "flex flex-col",
                        for row in comment_rows.rows() {
                            CommentItem {
                                key: "{row.key}",
                                comment: row.item,
                                presence: row.presence,
                                motion: row_variants,
                            }
                        }
                    }
                }
            }
            form { onsubmit: submit, class: composer_class,
                label { r#for: "{comment_field_id}", class: "sr-only", "Comment" }
                Textarea {
                    id: "{comment_field_id}",
                    rows: "1",
                    placeholder: "Leave a comment",
                    value: draft(),
                    on_value_change: move |next: String| draft.set(next),
                    onkeydown: post_on_shortcut,
                    class: "min-h-9 py-1.5",
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Icon,
                    disabled: !can_post,
                    class: "shrink-0",
                    aria_label: "Post comment",
                    SendIcon {}
                }
            }
        }
    }
}

fn task_details(_: ()) -> Element {
    rsx! {
        TaskDetails {}
    }
}

/// A task's details: properties, sub-issues and comments, with a comment
/// field held at the bottom.
#[component]
pub fn Aside01() -> Element {
    rsx! {
        AsidePreview { trigger_label: "Open task details", content: task_details }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
