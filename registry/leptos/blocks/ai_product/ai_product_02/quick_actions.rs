use leptos::prelude::*;
use ndekoui_leptos::icons::{BotIcon, PlugIcon, PlusIcon, UserRoundPlusIcon};

use super::data::{ACTIONS, ActionId, QuickAction};

fn glyph_of(id: ActionId) -> AnyView {
    match id {
        ActionId::Task => view! { <PlusIcon class="size-4" /> }.into_any(),
        ActionId::Agent => view! { <BotIcon class="size-4" /> }.into_any(),
        ActionId::App => view! { <PlugIcon class="size-4" /> }.into_any(),
        ActionId::Invite => view! { <UserRoundPlusIcon class="size-4" /> }.into_any(),
    }
}

/// One shortcut: its glyph on a key, its label over its hint.
fn action_tile(action: &QuickAction) -> impl IntoView {
    view! {
        <li>
            <a
                href="#"
                class="bg-foreground/[0.03] hover:bg-foreground/[0.05] focus-visible:ring-ring/25 flex items-center gap-3 rounded-xl p-3 transition-[background-color,scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-[3px] active:scale-[0.97]"
            >
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground inline-flex size-8 shrink-0 items-center justify-center rounded-lg"
                >
                    {glyph_of(action.id)}
                </span>
                <span class="flex min-w-0 flex-col">
                    <span class="truncate text-[13px] font-medium">{action.label}</span>
                    <span class="text-muted-foreground truncate text-xs">{action.hint}</span>
                </span>
            </a>
        </li>
    }
}

/// The shortcuts to start a task, create an agent, connect an app or invite
/// a teammate.
#[component]
pub fn QuickActions() -> impl IntoView {
    view! {
        <ul aria-label="Quick actions" class="grid gap-3 @lg:grid-cols-2 @4xl:grid-cols-4">
            {ACTIONS.iter().map(action_tile).collect_view()}
        </ul>
    }
}
