//! What the team did lately, the newest first, folded after a few rows.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Activity, ActivityKind, MEMBERS, Member};
use super::parts::{IssueTypeGem, MemberAvatar, row_collapse_of};

const COLLAPSED_LIMIT: usize = 4;

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

fn verb_of(kind: ActivityKind) -> &'static str {
    match kind {
        ActivityKind::Closed => "closed",
        ActivityKind::Commented => "commented on",
        ActivityKind::Moved => "moved",
        ActivityKind::Created => "created",
    }
}

fn member_of(member_id: &str) -> Member {
    let found = MEMBERS.iter().find(|member| member.id == member_id);
    let Some(found) = found else {
        return MEMBERS[0];
    };
    *found
}

fn more_label_of(hidden_count: usize, is_expanded: bool) -> String {
    if is_expanded {
        return "Show less".to_string();
    }
    if hidden_count == 1 {
        return "Show 1 more".to_string();
    }
    format!("Show {hidden_count} more")
}

fn visible_activity_of(activity: &[Activity], is_expanded: bool) -> Vec<Activity> {
    if is_expanded {
        return activity.to_vec();
    }
    let shown = activity.len().min(COLLAPSED_LIMIT);
    activity[..shown].to_vec()
}

/// The words of a comment, quoted under its line.
fn quote_of(activity: &Activity) -> Option<&'static str> {
    let is_comment = activity.kind == ActivityKind::Commented;
    if !is_comment {
        return None;
    }
    activity.detail
}

/// Where a move took the issue, after its title.
fn suffix_of(activity: &Activity) -> String {
    let is_move = activity.kind == ActivityKind::Moved;
    if !is_move {
        return String::new();
    }
    let Some(detail) = activity.detail else {
        return String::new();
    };
    format!(" {detail}")
}

fn chevron_class_of(is_expanded: bool) -> String {
    if is_expanded {
        return cn(&[CHEVRON, "rotate-180"]);
    }
    cn(&[CHEVRON])
}

/// One thing a member did, folding open as it joins the list.
#[component]
fn ActivityRow(
    activity: Activity,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let member = member_of(activity.member_id);
    let verb = verb_of(activity.kind);
    let verb_text = format!(" {verb} ");
    let title = activity.task.title;
    let suffix = suffix_of(&activity);
    let title_text = format!(" {title}{suffix}");
    let quote = quote_of(&activity);
    let quote_view = quote.map(|detail| {
        view! {
            <p class="bg-foreground/[0.025] hairline-ring ring-border rounded-lg px-3 py-2 text-[13px] leading-5">
                {detail}
            </p>
        }
    });
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex items-start gap-3 pb-4">
                <MemberAvatar member=member />
                <div class="flex min-w-0 flex-1 flex-col gap-1.5">
                    <p class="text-muted-foreground text-[13px] leading-5">
                        <span class="text-foreground font-medium">{member.name}</span>
                        {verb_text}
                        <span class="text-foreground inline-flex items-baseline gap-1">
                            <span class="self-center">
                                <IssueTypeGem issue_type=activity.task.issue_type />
                            </span>
                            <span class="tabular-nums">{activity.task.key}</span>
                        </span>
                        {title_text}
                    </p>
                    {quote_view}
                </div>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {activity.age}
                </span>
            </div>
        </li>
    }
}

/// The recent activity: four rows, and a button that unfolds the rest.
#[component]
pub fn ActivityFeed(#[prop(into)] activity: Signal<Vec<Activity>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_expanded = RwSignal::new(false);
    let visible = Signal::derive(move || {
        let expanded = is_expanded.get();
        activity.with(|list| visible_activity_of(list, expanded))
    });
    let has_more = move || {
        let total = activity.with(Vec::len);
        total > COLLAPSED_LIMIT
    };
    let more_label = move || {
        let total = activity.with(Vec::len);
        let shown = visible.with(Vec::len);
        let hidden_count = total - shown;
        more_label_of(hidden_count, is_expanded.get())
    };
    let expanded_text = move || is_expanded.get().to_string();
    let chevron_class = Signal::derive(move || chevron_class_of(is_expanded.get()));
    let toggle_expanded = move |_| is_expanded.update(|current| *current = !*current);
    let motion = Signal::derive(move || row_collapse_of(should_reduce_motion.get()));
    let rows = use_presence_list(visible, |item: &Activity| item.id, PresenceMode::Sync);
    view! {
        <div class="flex flex-col">
            <ul aria-label="Activity" class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <ActivityRow activity=row.item presence=row.presence motion=motion />
                </For>
            </ul>
            <Show when=has_more>
                <div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:aria-expanded=expanded_text
                        on_click=toggle_expanded
                        class="text-muted-foreground -ms-2"
                    >
                        <ChevronDownIcon class=chevron_class />
                        {more_label}
                    </Button>
                </div>
            </Show>
        </div>
    }
}
