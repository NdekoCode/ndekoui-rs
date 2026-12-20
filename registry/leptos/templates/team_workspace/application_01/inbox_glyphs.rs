use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{AtSignIcon, CircleDashedIcon, MessageCircleIcon, UserIcon};

use crate::components::ui::avatar::Avatar;

use super::data::{NotificationKind, Person};

const BADGE_STROKE: f64 = 2.25;

const BADGE: &str = "inline-flex size-4 items-center justify-center rounded-full";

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
