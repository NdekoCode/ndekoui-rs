use std::f64::consts::PI;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, Icon, IconProps, MessageCircleIcon,
    PlusIcon, SendIcon, StarIcon, UsersIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use super::parts::aside_frame::{ASIDE_SURFACE, AsideCloseButton, AsidePreview, AsideTitle};
use super::parts::copy_icon_button::{CopyGlyph, CopyIconButton};
use super::parts::motion::{LAYOUT_SLIDE, chip_variants_of, row_variants_of, use_slid_list};
use super::parts::people::{PEOPLE, Person, first_name_of, people_by_ids, person_by_id};
use super::parts::person_avatar::{AvatarSize, PersonAvatar};
use super::parts::swap::Swap;
use super::parts::task_meta::{
    IssueType, IssueTypeGem, MetaGlyph, PriorityId, STATUS_ORDER, StatusId, icon_view,
    priority_meta_of, status_id_of, status_meta_of,
};
use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
};
use crate::components::ui::textarea::Textarea;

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

fn row_icon_of(icon: Icon) -> AnyView {
    let props = IconProps::builder().class("size-3.5 shrink-0").build();
    icon(props)
}

#[component]
fn PropertyRow(icon: Icon, label: &'static str, children: Children) -> impl IntoView {
    view! {
        <div class=PROPERTY_ROW>
            <span class=PROPERTY_LABEL>{row_icon_of(icon)} {label}</span>
            <div class=PROPERTY_VALUE>{children()}</div>
        </div>
    }
}

#[component]
fn StatusMenu(status: RwSignal<StatusId>) -> impl IntoView {
    let status_key = Signal::derive(move || status.get().value().to_string());
    let label = move || {
        let meta = status_meta_of(status.get());
        format!("Status: {}. Change status", meta.label)
    };
    let chip_style = move || {
        let meta = status_meta_of(status.get());
        format!("--chip:{}", meta.color)
    };
    let change_status = move |value: String| {
        let picked = status_id_of(&value);
        if let Some(picked) = picked {
            status.set(picked);
        }
    };
    let shown = move || {
        let meta = status_meta_of(status.get());
        view! {
            {icon_view(meta.icon, "size-3", 2.25)}
            {meta.label}
        }
    };
    let items = move || {
        let items = STATUS_ORDER.into_iter().map(|status_id| {
            let meta = status_meta_of(status_id);
            view! {
                <DropdownMenuRadioItem value=status_id.value() close_on_click=true>
                    <MetaGlyph meta=meta class="size-4" />
                    {meta.label}
                </DropdownMenuRadioItem>
            }
        });
        items.collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                class=STATUS_TRIGGER
                attr:aria-label=label
                attr:style=chip_style
            >
                <Swap swap_key=status_key class="gap-1">
                    {shown}
                </Swap>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuLabel>"Status"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=status_key on_value_change=change_status>
                    {items}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// An assignee's chip, scaling in and out as they join or leave.
#[component]
fn AssigneeChip(
    person: Person,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground h-6 gap-1.5 pr-2 pl-0.5">
                <PersonAvatar person=person size=AvatarSize::Xs />
                {first_name_of(&person)}
            </Badge>
        </span>
    }
}

/// The assignees' row: their chips slide as one joins or leaves, followed
/// by a menu to add or remove them.
#[component]
fn AssigneesRow(assignee_ids: RwSignal<Vec<&'static str>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || chip_variants_of(should_reduce_motion.get()));
    let assignees = Memo::new(move |_| assignee_ids.with(|ids| people_by_ids(ids)));
    let slide = use_layout_slide();
    let drawn = use_slid_list(assignees, slide, LAYOUT_SLIDE, should_reduce_motion);
    let chips = use_presence_list(drawn, |person: &Person| person.id, PresenceMode::PopLayout);
    let people_items = move || {
        let items = PEOPLE.into_iter().map(|person| {
            let is_assigned =
                Signal::derive(move || assignee_ids.with(|ids| ids.contains(&person.id)));
            let toggle = move |_: bool| {
                assignee_ids.update(|ids| *ids = with_toggled_assignee(ids, person.id));
            };
            view! {
                <DropdownMenuCheckboxItem checked=is_assigned on_checked_change=toggle>
                    <PersonAvatar person=person size=AvatarSize::Xs />
                    {person.name}
                </DropdownMenuCheckboxItem>
            }
        });
        items.collect_view()
    };
    view! {
        <div class=PROPERTY_ROW>
            <span class=PROPERTY_LABEL>{row_icon_of(UsersIcon)} "Assignees"</span>
            <div class=PROPERTY_VALUE node_ref=slide.node()>
                <For each=move || chips.rows() key=|row| row.key let:row>
                    <AssigneeChip person=row.item presence=row.presence motion=variants />
                </For>
                <span class="flex">
                    <DropdownMenu>
                        <DropdownMenuTrigger class=ADD_ASSIGNEE attr:aria-label="Add or remove assignees">
                            <PlusIcon class="size-3.5" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent class="w-52">
                            <DropdownMenuLabel>"Assignees"</DropdownMenuLabel>
                            {people_items}
                        </DropdownMenuContent>
                    </DropdownMenu>
                </span>
            </div>
        </div>
    }
    .into_any()
}

#[component]
fn ProgressRing(#[prop(into)] done: Signal<usize>, total: usize) -> impl IntoView {
    let remaining = move || remaining_of(done.get(), total);
    view! {
        <svg viewBox="0 0 16 16" aria-hidden="true" class="size-4 -rotate-90">
            <circle
                cx="8"
                cy="8"
                r=RING_RADIUS
                fill="none"
                stroke-width="2"
                class="stroke-foreground/10"
            ></circle>
            <circle
                cx="8"
                cy="8"
                r=RING_RADIUS
                fill="none"
                stroke-width="2"
                stroke-linecap="round"
                stroke-dasharray=RING_LENGTH
                stroke-dashoffset=remaining
                class="stroke-success transition-[stroke-dashoffset] duration-300 ease-(--ease-out-strong)"
            ></circle>
        </svg>
    }
}

#[component]
fn SubIssueRow(issue: SubIssue, sub_issues: RwSignal<Vec<SubIssue>>) -> impl IntoView {
    let checkbox_id = use_id();
    let is_done = Signal::derive(move || sub_issues.with(|all| is_done_of(all, issue.id)));
    let toggle = move |_: bool| sub_issues.update(|all| *all = with_toggled_issue(all, issue.id));
    let title_class = move || sub_issue_title_class_of(is_done.get());
    view! {
        <li class="flex min-h-8 items-center gap-2.5">
            <Checkbox id=checkbox_id.clone() checked=is_done on_checked_change=toggle />
            <label
                for=checkbox_id
                class="flex min-w-0 flex-1 cursor-pointer items-baseline gap-2 text-[13px]"
            >
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {issue.number}
                </span>
                <span class=title_class>{issue.title}</span>
            </label>
        </li>
    }
}

#[component]
fn CommentRow(comment: Comment) -> impl IntoView {
    let author = person_by_id(comment.author_id);
    author.map(|author| {
        let time = format!(" · {}", comment.time);
        view! {
            <div class="flex gap-2.5 pb-3">
                <PersonAvatar person=author size=AvatarSize::Sm />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <p class="text-xs">
                        <span class="font-medium">{author.name}</span>
                        <span class="text-muted-foreground">{time}</span>
                    </p>
                    <p class="text-[13px] leading-5">{comment.text}</p>
                </div>
            </div>
        }
    })
}

/// A comment's row, opening as it joins the list.
#[component]
fn CommentItem(
    comment: Comment,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <CommentRow comment=comment />
        </li>
    }
}

#[component]
fn TaskDetails() -> impl IntoView {
    let status = RwSignal::new(StatusId::InProgress);
    let is_favourite = RwSignal::new(false);
    let assignee_ids = RwSignal::new(vec!["amara", "priya"]);
    let sub_issues = RwSignal::new(SUB_ISSUES.to_vec());
    let comments = RwSignal::new(first_comments());
    let draft = RwSignal::new(String::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let comment_field_id = use_id();
    let done_count = Signal::derive(move || sub_issues.with(|all| done_count_of(all)));
    let done_value = Signal::derive(move || count_value_of(done_count.get()));
    let total = SUB_ISSUES.len();
    let can_post = Signal::derive(move || draft.with(|text| !text.trim().is_empty()));
    let star_key = Signal::derive(move || is_favourite.get().to_string());
    let star_class = Signal::derive(move || star_class_of(is_favourite.get()).to_string());
    let priority = priority_meta_of(PriorityId::High);
    let comment_rows = use_presence_list(
        comments,
        |comment: &Comment| comment.id.clone(),
        PresenceMode::Sync,
    );
    let toggle_favourite =
        move |_: ev::MouseEvent| is_favourite.update(|favourite| *favourite = !*favourite);
    let post = move || {
        let text = draft.with_untracked(|text| text.trim().to_string());
        if text.is_empty() {
            return;
        }
        comments.update(|all| {
            let id = format!("comment-{}", all.len() + 1);
            all.push(Comment {
                id,
                author_id: AUTHOR_ID,
                text,
                time: "just now",
            });
        });
        draft.set(String::new());
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        post();
    };
    let post_on_shortcut = move |event: ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let has_modifier = event.meta_key() || event.ctrl_key();
        let is_shortcut = is_enter && has_modifier;
        if is_shortcut {
            event.prevent_default();
            post();
        }
    };
    let change_draft = Callback::new(move |next: String| draft.set(next));
    let draft_value = Signal::derive(move || draft.get());
    let header = view! {
        <div class=cn(&[HEADER, ASIDE_SURFACE])>
            <span class="text-muted-foreground flex min-w-0 flex-1 items-center gap-1.5 px-2 text-xs">
                <span class="truncate">"Product"</span>
                <span aria-hidden="true">"/"</span>
                <span class="text-foreground tabular-nums">{TASK_NUMBER}</span>
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                on_click=toggle_favourite
                attr:aria-label=move || favourite_label_of(is_favourite.get())
                attr:aria-pressed=move || is_favourite.get().to_string()
            >
                <Swap swap_key=star_key>
                    <StarIcon class=star_class />
                </Swap>
            </Button>
            <CopyIconButton
                text=TASK_LINK
                glyph=CopyGlyph::Link
                label=format!("Copy the link to {TASK_NUMBER}")
                announcement="Link copied"
            />
            <AsideCloseButton label="Close task" />
        </div>
    }
    .into_any();
    let properties = view! {
        <div class="flex flex-col gap-0.5">
            <PropertyRow icon=CircleDashedIcon label="Status">
                <StatusMenu status=status />
            </PropertyRow>
            <PropertyRow icon=priority.icon label="Priority">
                <Chip color=priority.color class="h-6 px-1.5">
                    {icon_view(priority.icon, "size-3", 2.25)}
                    {priority.label}
                </Chip>
            </PropertyRow>
            <AssigneesRow assignee_ids=assignee_ids />
            <PropertyRow icon=HashIcon label="Labels">
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground h-6">
                    "Design"
                </Badge>
                <Badge variant=BadgeVariant::Secondary class="text-muted-foreground h-6">
                    "Onboarding"
                </Badge>
            </PropertyRow>
            <PropertyRow icon=CalendarIcon label="Due date">
                <span class="text-[13px]">"Nov 8"</span>
                <span class="text-muted-foreground text-xs">"in 3 days"</span>
            </PropertyRow>
            <PropertyRow icon=ClockIcon label="Estimate">
                <span class="text-[13px] tabular-nums">"4h"</span>
                <span class="text-muted-foreground text-xs tabular-nums">"2h 15m logged"</span>
            </PropertyRow>
        </div>
    }
    .into_any();
    let sub_issue_rows = SUB_ISSUES
        .into_iter()
        .map(|issue| view! { <SubIssueRow issue=issue sub_issues=sub_issues /> })
        .collect_view();
    let sub_issue_section = view! {
        <section aria-label="Sub-issues" class="flex flex-col gap-2">
            <div class="flex items-center gap-2">
                <h3 class="text-sm font-medium">"Sub-issues"</h3>
                <span class="text-muted-foreground ml-auto flex items-center gap-1.5 text-xs">
                    <ProgressRing done=done_count total=total />
                    <span class="flex tabular-nums">
                        <MotionNumber value=done_value />
                        {format!("/{total} done")}
                    </span>
                </span>
            </div>
            <ul class="flex flex-col">{sub_issue_rows}</ul>
        </section>
    }
    .into_any();
    let comment_section = view! {
        <section aria-label="Comments" class="flex flex-col gap-3">
            <h3 class="flex items-center gap-2 text-sm font-medium">
                <MessageCircleIcon class="text-muted-foreground size-4" />
                "Comments"
            </h3>
            <ul class="flex flex-col">
                <For each=move || comment_rows.rows() key=|row| row.key.clone() let:row>
                    <CommentItem comment=row.item presence=row.presence motion=row_variants />
                </For>
            </ul>
        </section>
    }
    .into_any();
    let composer = view! {
        <form on:submit=submit class=cn(&[COMPOSER, ASIDE_SURFACE])>
            <label for=comment_field_id.clone() class="sr-only">
                "Comment"
            </label>
            <Textarea
                attr:id=comment_field_id
                attr:rows=1
                attr:placeholder="Leave a comment"
                value=draft_value
                on_value_change=change_draft
                on:keydown=post_on_shortcut
                class="min-h-9 py-1.5"
            />
            <Button
                r#type="submit"
                size=ButtonSize::Icon
                disabled=Signal::derive(move || !can_post.get())
                class="shrink-0"
                attr:aria-label="Post comment"
            >
                <SendIcon />
            </Button>
        </form>
    }
    .into_any();
    view! {
        <div class="flex min-h-full flex-col">
            {header}
            <div class="flex flex-1 flex-col gap-6 px-5 pt-1 pb-5">
                <div class="flex flex-col gap-2">
                    <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                        <IssueTypeGem issue_type=IssueType::Story />
                        <span class="tabular-nums">{TASK_NUMBER}</span>
                        <span aria-hidden="true">"·"</span>
                        <span>"Created Nov 3"</span>
                    </p>
                    <AsideTitle class="text-balance">
                        "Redraw the onboarding checklist for small screens"
                    </AsideTitle>
                </div>
                {properties}
                <p class="bg-foreground/[0.03] rounded-xl px-3.5 py-3 text-[13px] leading-5">
                    "New people skip two of the five steps on a phone. Redraw the list so every step fits one screen and says what is left."
                </p>
                {sub_issue_section}
                {comment_section}
            </div>
            {composer}
        </div>
    }
}

/// A task's details: properties, sub-issues and comments, with a comment
/// field held at the bottom.
#[component]
pub fn Aside01() -> impl IntoView {
    view! {
        <AsidePreview trigger_label="Open task details">
            <TaskDetails />
        </AsidePreview>
    }
}
