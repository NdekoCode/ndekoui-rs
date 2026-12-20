use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FeatherIcon, MessageCircleIcon, PlusIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, TravelGroup, use_presence_list, use_row_presence,
    use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};

use super::account_menu::AccountMenu;
use super::data::{Conversation, PRODUCT_NAME, Person};
use super::presence::reveal_variants_of;
use super::sidebar_parts::{ActiveRowIndicator, NAV_ROW, aria_current_of};

/// The product's mark: a feather on a gem plate.
#[component]
fn QuillstoneMark() -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            class="gem-plate inline-flex size-6 shrink-0 items-center justify-center rounded-md [--gem:var(--primary)] [&_svg]:size-3.5"
        >
            <FeatherIcon />
        </span>
    }
}

/// One conversation of the list, opening its height as it comes. The
/// active one draws the highlight.
#[component]
fn ConversationRow(
    conversation: Conversation,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    active_id: Signal<String>,
    indicator: TravelGroup,
    on_select: Callback<String>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let Conversation { id, title, .. } = conversation;
    let row_id = id.clone();
    let is_active = Signal::derive(move || active_id.with(|active| *active == row_id));
    let highlight = move || {
        let is_shown = is_active.get();
        is_shown.then(|| view! { <ActiveRowIndicator group=indicator /> })
    };
    let select = move |_| on_select.run(id.clone());
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <button
                type="button"
                aria-current=move || aria_current_of(is_active.get())
                on:click=select
                class=NAV_ROW
            >
                {highlight}
                <MessageCircleIcon />
                <span class="relative min-w-0 flex-1 truncate">{title}</span>
            </button>
        </li>
    }
}

/// The sidebar of the chat: the product, a button that starts a new chat,
/// the recent conversations and the account menu.
#[component]
pub fn ConversationSidebar(
    #[prop(into)] conversations: Signal<Vec<Conversation>>,
    #[prop(into)] active_id: Signal<String>,
    person: &'static Person,
    on_select: Callback<String>,
    on_new_chat: Callback<()>,
) -> impl IntoView {
    let indicator = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || reveal_variants_of(should_reduce_motion.get()));
    let rows = use_presence_list(
        conversations,
        |conversation: &Conversation| conversation.id.clone(),
        PresenceMode::Sync,
    );
    let start_new_chat = move |_: ev::MouseEvent| on_new_chat.run(());
    view! {
        <div class="flex h-full min-h-0 flex-col gap-3">
            <div class="flex flex-col gap-2">
                <div class="flex h-9 items-center gap-2 px-1.5">
                    <QuillstoneMark />
                    <span class="text-[13px] font-semibold">{PRODUCT_NAME}</span>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    on_click=start_new_chat
                    class="w-full justify-start"
                >
                    <PlusIcon />
                    "New chat"
                </Button>
            </div>
            <nav
                aria-label="Conversations"
                class="-mx-2 flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto px-2"
            >
                <p class="text-muted-foreground flex h-6 items-center px-2 text-xs font-medium">
                    "Recent"
                </p>
                <ul class="flex flex-col">
                    <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                        <ConversationRow
                            conversation=row.item
                            presence=row.presence
                            motion=motion
                            active_id=active_id
                            indicator=indicator
                            on_select=on_select
                        />
                    </For>
                </ul>
            </nav>
            <AccountMenu person=person />
        </div>
    }
}
