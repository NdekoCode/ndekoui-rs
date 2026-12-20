use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ClockIcon, Icon, IconProps};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chip::Chip;

use super::data::{ISSUE_TYPES, IssueType, LABELS, LabelId, PEOPLE, PRIORITIES, Person, Task};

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

/// `icon` drawn with `class` and `stroke_width`.
pub fn glyph_of(icon: Icon, class: &'static str, stroke_width: f64) -> AnyView {
    let props = IconProps::builder()
        .class(class)
        .stroke_width(stroke_width)
        .build();
    icon(props)
}

fn person_of(person_id: &str) -> Option<&'static Person> {
    PEOPLE.iter().find(|person| person.id == person_id)
}

fn progress_of(task: &Task) -> u32 {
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

/// The issue type as a small colored gem, its name for screen readers.
#[component]
fn IssueTypeGem(issue_type: IssueType) -> impl IntoView {
    let meta = &ISSUE_TYPES[issue_type as usize];
    let gem_style = format!("--gem:{}", meta.color);
    let glyph = glyph_of(meta.icon, "size-2.5", 2.75);
    view! {
        <span
            style=gem_style
            class="gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[4px]"
        >
            {glyph}
            <span class="sr-only">{meta.label}</span>
        </span>
    }
}

fn label_chip_of(label_id: &LabelId) -> impl IntoView + use<> {
    let label = &LABELS[*label_id as usize];
    view! { <Chip color=label.color>{label.label}</Chip> }
}

fn avatar_of(person: &&'static Person) -> impl IntoView + use<> {
    view! { <Avatar class="ring-card -ml-1 size-5 ring-2 first:ml-0" seed=person.name /> }
}

/// Up to three avatars of the people on a task, a count of the others, and
/// their names for screen readers.
#[component]
fn AssigneeStack(assignee_ids: Vec<&'static str>) -> impl IntoView {
    let found = assignee_ids.iter().filter_map(|id| person_of(id));
    let people: Vec<&'static Person> = found.collect();
    let shown_count = people.len().min(VISIBLE_ASSIGNEES);
    let hidden_count = people.len() - shown_count;
    let has_hidden = hidden_count > 0;
    let is_unassigned = people.is_empty();
    if is_unassigned {
        return view! { <span class="text-muted-foreground text-xs">"Unassigned"</span> }
            .into_any();
    }
    let names = people.iter().map(|person| person.name);
    let names: Vec<&str> = names.collect();
    let assigned_text = format!("Assigned to {}", names.join(", "));
    let shown = &people[..shown_count];
    let avatars = shown.iter().map(avatar_of);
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
pub fn TaskCardBody(task: Task) -> impl IntoView {
    let priority = &PRIORITIES[task.priority as usize];
    let shown_count = task.labels.len().min(VISIBLE_LABELS);
    let hidden_label_count = task.labels.len() - shown_count;
    let has_hidden_labels = hidden_label_count > 0;
    let has_estimate = task.estimate_minutes > 0;
    let progress = progress_of(&task);
    let progress_style = format!("width:{progress}%");
    let worked = format_duration(task.worked_minutes);
    let estimate = format_duration(task.estimate_minutes);
    let meter_label = format!("{worked} of {estimate} estimated");
    let worked_class = cn(&[WORKED, worked_tint_of(task.is_tracked)]);
    let is_tracked = task.is_tracked;
    let size_badge = task.size.map(|size| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                {format!("Size {}", size.label())}
            </Badge>
        }
    });
    let shown_label_ids = &task.labels[..shown_count];
    let label_chips = shown_label_ids.iter().map(label_chip_of);
    let label_chips = label_chips.collect_view();
    view! {
        <div class="flex flex-col gap-2.5 p-3">
            <div class="flex flex-wrap items-center gap-1">
                <Chip color=priority.color>{priority.label}</Chip>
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
                    <IssueTypeGem issue_type=task.issue_type />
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
