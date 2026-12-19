use dioxus::prelude::*;
use ndekoui_dioxus::icons::{BotIcon, PlugIcon, PlusIcon, UserRoundPlusIcon};

use super::data::{ACTIONS, ActionId, QuickAction};

fn glyph_of(id: ActionId) -> Element {
    match id {
        ActionId::Task => rsx! {
            PlusIcon { class: "size-4" }
        },
        ActionId::Agent => rsx! {
            BotIcon { class: "size-4" }
        },
        ActionId::App => rsx! {
            PlugIcon { class: "size-4" }
        },
        ActionId::Invite => rsx! {
            UserRoundPlusIcon { class: "size-4" }
        },
    }
}

/// One shortcut: its glyph on a key, its label over its hint.
fn action_tile(action: &QuickAction) -> Element {
    rsx! {
        a {
            href: "#",
            class: "bg-foreground/[0.03] hover:bg-foreground/[0.05] focus-visible:ring-ring/25 flex items-center gap-3 rounded-xl p-3 transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]",
            span {
                aria_hidden: "true",
                class: "keycap-3d text-muted-foreground inline-flex size-8 shrink-0 items-center justify-center rounded-lg",
                {glyph_of(action.id)}
            }
            span { class: "flex min-w-0 flex-col",
                span { class: "truncate text-[13px] font-medium", "{action.label}" }
                span { class: "text-muted-foreground truncate text-xs", "{action.hint}" }
            }
        }
    }
}

/// The shortcuts to start a task, create an agent, connect an app or invite
/// a teammate.
#[component]
pub fn QuickActions() -> Element {
    rsx! {
        ul {
            aria_label: "Quick actions",
            class: "grid gap-3 @lg:grid-cols-2 @4xl:grid-cols-4",
            for action in ACTIONS.iter() {
                li { key: "{action.label}", {action_tile(action)} }
            }
        }
    }
}
