use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    AtSignIcon, BookmarkIcon, CheckIcon, CircleAlertIcon, CircleDashedIcon, MessageCircleIcon,
    UserIcon,
};

use crate::components::ui::avatar::Avatar;

use super::data::{IssueTypeId, NotificationKind, Person};

const GEM_STROKE: f64 = 2.5;

const BADGE_STROKE: f64 = 2.25;

const BADGE: &str = "inline-flex size-4 items-center justify-center rounded-full";

/// How an issue type shows: its name, its colour and its glyph.
struct IssueTypeMeta {
    name: &'static str,
    color: &'static str,
    glyph: fn() -> AnyView,
}

fn task_glyph() -> AnyView {
    view! { <CheckIcon stroke_width=GEM_STROKE class="size-2.5" /> }.into_any()
}

fn bug_glyph() -> AnyView {
    view! { <CircleAlertIcon stroke_width=GEM_STROKE class="size-2.5" /> }.into_any()
}

fn story_glyph() -> AnyView {
    view! { <BookmarkIcon stroke_width=GEM_STROKE class="size-2.5" /> }.into_any()
}

fn issue_type_meta_of(issue_type: IssueTypeId) -> IssueTypeMeta {
    match issue_type {
        IssueTypeId::Task => IssueTypeMeta {
            name: "Task",
            color: "var(--info)",
            glyph: task_glyph,
        },
        IssueTypeId::Bug => IssueTypeMeta {
            name: "Bug",
            color: "var(--destructive)",
            glyph: bug_glyph,
        },
        IssueTypeId::Story => IssueTypeMeta {
            name: "Story",
            color: "var(--success)",
            glyph: story_glyph,
        },
    }
}

/// A small coloured plate that names an issue type with its glyph.
#[component]
pub fn IssueTypeGem(issue_type: IssueTypeId) -> impl IntoView {
    let meta = issue_type_meta_of(issue_type);
    let gem_style = format!("--gem:{}", meta.color);
    view! {
        <span
            role="img"
            aria-label=meta.name
            style=gem_style
            class="gem-plate inline-flex size-4 shrink-0 items-center justify-center rounded-[5px]"
        >
            {(meta.glyph)()}
        </span>
    }
}

fn kind_glyph_of(kind: NotificationKind) -> AnyView {
    match kind {
        NotificationKind::Mention => {
            view! { <AtSignIcon stroke_width=BADGE_STROKE class="size-2.5" /> }.into_any()
        }
        NotificationKind::Comment => {
            view! { <MessageCircleIcon stroke_width=BADGE_STROKE class="size-2.5" /> }.into_any()
        }
        NotificationKind::Assigned => {
            view! { <UserIcon stroke_width=BADGE_STROKE class="size-2.5" /> }.into_any()
        }
        NotificationKind::Status => {
            view! { <CircleDashedIcon stroke_width=BADGE_STROKE class="size-2.5" /> }.into_any()
        }
    }
}

fn badge_material_of(kind: NotificationKind) -> &'static str {
    if kind == NotificationKind::Mention {
        return "chip-3d [--chip:var(--primary)]";
    }
    "keycap-3d text-muted-foreground"
}

/// A sender's face with the kind of the notification on its lower corner.
#[component]
pub fn SenderAvatar(person: Person, kind: NotificationKind) -> impl IntoView {
    let badge_class = cn(&[BADGE, badge_material_of(kind)]);
    view! {
        <span class="relative inline-flex shrink-0">
            <Avatar class="size-7" seed=person.name />
            <span
                aria-hidden="true"
                class="bg-popover absolute -end-1.5 -bottom-1.5 inline-flex rounded-full p-0.5"
            >
                <span class=badge_class>{kind_glyph_of(kind)}</span>
            </span>
        </span>
    }
}
