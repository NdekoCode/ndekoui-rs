use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ClockIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::board_model::BoardCard;
use super::data::{Label, Person, PriorityId};
use super::task_glyphs::IssueTypeGem;
use super::task_model::{labels_of, people_of, priority_of};

const VISIBLE_LABELS: usize = 2;

const VISIBLE_ASSIGNEES: usize = 3;

pub const CARD_SURFACE: &str =
    "bg-card hairline-ring ring-border rounded-lg shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const TRACKED_CARD: &str = "ring-primary/45";

const WORKED: &str =
    "text-muted-foreground flex items-center gap-1.5 text-xs font-medium tabular-nums";

pub fn format_duration(minutes: u32) -> String {
    let hours = minutes / 60;
    let rest = minutes % 60;
    format!("{hours}h {rest:02}m")
}

fn progress_of(task: &BoardCard) -> u32 {
    if task.estimate_minutes == 0 {
        return 0;
    }
    let ratio = f64::from(task.worked_minutes) / f64::from(task.estimate_minutes);
    let scaled = ratio * 100.0;
    let rounded = scaled.round();
    let progress = rounded.min(100.0);
    progress as u32
}

fn worked_tint_of(is_tracked: bool) -> &'static str {
    if is_tracked {
        return "text-primary-ink";
    }
    ""
}

fn label_chip_of(label: &Label) -> impl IntoView + use<> {
    let color = label.color;
    let name = label.name;
    view! { <Chip color=color>{name}</Chip> }
}

fn avatar_of(person: &Person) -> impl IntoView + use<> {
    view! { <Avatar class="ring-card -ml-1 size-5 ring-2 first:ml-0" seed=person.name /> }
}

/// Up to three avatars of the people on a task, a count of the others, and
/// their names for screen readers.
#[component]
fn AssigneeStack(assignee_ids: Vec<&'static str>) -> impl IntoView {
    let people = people_of(&assignee_ids);
    let shown_count = people.len().min(VISIBLE_ASSIGNEES);
    let hidden_count = people.len() - shown_count;
    let has_hidden = hidden_count > 0;
    let is_unassigned = people.is_empty();
    if is_unassigned {
        return view! { <span class="text-muted-foreground text-xs">"Unassigned"</span> }
            .into_any();
    }
    let names: Vec<&str> = people.iter().map(|person| person.name).collect();
    let assigned_text = format!("Assigned to {}", names.join(", "));
    let avatars = people[..shown_count].iter().map(avatar_of);
    let avatars = avatars.collect_view();
    view! {
        <span class="flex items-center">
            {avatars}
            {has_hidden
                .then(|| {
                    view! {
                        <span class="bg-muted text-muted-foreground ring-card -ml-1 inline-flex size-5 items-center justify-center rounded-full text-[9px] font-medium ring-2">
                            {format!("+{hidden_count}")}
                        </span>
                    }
                })}
            <span class="sr-only">{assigned_text}</span>
        </span>
    }
    .into_any()
}

/// The content of a card, shared by the card in its lane and the card under
/// the pointer.
#[component]
pub fn TaskCardBody(task: BoardCard) -> impl IntoView {
    let priority = priority_of(task.priority);
    let has_priority = task.priority != PriorityId::None;
    let labels = labels_of(&task.label_ids);
    let shown_count = labels.len().min(VISIBLE_LABELS);
    let hidden_label_count = labels.len() - shown_count;
    let has_hidden_labels = hidden_label_count > 0;
    let has_estimate = task.estimate_minutes > 0;
    let progress = progress_of(&task);
    let progress_style = format!("width:{progress}%");
    let worked = format_duration(task.worked_minutes);
    let estimate = format_duration(task.estimate_minutes);
    let meter_label = format!("{worked} of {estimate} estimated");
    let worked_class = cn(&[WORKED, worked_tint_of(task.is_tracked)]);
    let is_tracked = task.is_tracked;
    let priority_chip =
        has_priority.then(|| view! { <Chip color=priority.color>{priority.name}</Chip> });
    let size_badge = task.size.map(|size| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                {format!("Size {}", size.label())}
            </Badge>
        }
    });
    let label_chips = labels[..shown_count].iter().map(label_chip_of);
    let label_chips = label_chips.collect_view();
    view! {
        <div class="flex flex-col gap-2.5 p-3">
            <div class="flex flex-wrap items-center gap-1">
                {priority_chip}
                {size_badge}
                {label_chips}
                {has_hidden_labels
                    .then(|| {
                        view! {
                            <Badge
                                variant=BadgeVariant::Secondary
                                class="text-muted-foreground tabular-nums"
                            >
                                {format!("+{hidden_label_count}")}
                            </Badge>
                        }
                    })}
            </div>
            <div class="flex flex-col gap-1">
                <span class="text-muted-foreground flex items-center gap-1.5 text-xs tabular-nums">
                    <IssueTypeGem kind=task.kind />
                    {task.number}
                </span>
                <p class="line-clamp-2 text-[13px] leading-snug font-medium text-balance">
                    {task.title}
                </p>
            </div>
            {has_estimate
                .then(|| {
                    view! {
                        <div
                            role="meter"
                            aria-label=meter_label
                            aria-valuemin="0"
                            aria-valuemax="100"
                            aria-valuenow=progress
                            class="bg-foreground/[0.06] h-1 overflow-hidden rounded-full"
                        >
                            <span style=progress_style class="bg-primary block h-full rounded-full"></span>
                        </div>
                    }
                })}
            <div class="hairline-t border-border flex items-center justify-between gap-2 border-dashed pt-2.5">
                <AssigneeStack assignee_ids=task.assignee_ids />
                <span class=worked_class>
                    {is_tracked
                        .then(|| {
                            view! {
                                <span class="bg-primary size-1.5 rounded-full">
                                    <span class="sr-only">"Timer running,"</span>
                                </span>
                            }
                        })}
                    {(!is_tracked).then(|| view! { <ClockIcon class="size-3.5" /> })}
                    {worked}
                </span>
            </div>
        </div>
    }
}
