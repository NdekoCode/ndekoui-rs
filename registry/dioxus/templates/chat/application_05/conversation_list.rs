use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FeatherIcon, MessageCircleIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, TravelGroup, use_presence_list, use_row_presence,
    use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};

use super::account_menu::AccountMenu;
use super::data::{Conversation, PRODUCT_NAME, Person};
use super::presence::reveal_variants_of;
use super::sidebar_parts::{ActiveRowIndicator, NAV_ROW, aria_current_of};

/// The product's mark: a feather on a gem plate.
#[component]
fn QuillstoneMark() -> Element {
    rsx! {
        span {
            aria_hidden: "true",
            class: "gem-plate inline-flex size-6 shrink-0 items-center justify-center rounded-md [--gem:var(--primary)] [&_svg]:size-3.5",
            FeatherIcon {}
        }
    }
}

/// One conversation of the list, opening its height as it comes. The
/// active one draws the highlight.
#[component]
fn ConversationRow(
    conversation: Conversation,
    presence: PresenceRow,
    motion: PresenceMotion,
    active_id: String,
    indicator: TravelGroup,
    on_select: EventHandler<String>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_active = conversation.id == active_id;
    let selected_id = conversation.id.clone();
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                aria_current: aria_current_of(is_active),
                onclick: move |_| on_select.call(selected_id.clone()),
                class: NAV_ROW,
                if is_active {
                    ActiveRowIndicator { group: indicator }
                }
                MessageCircleIcon {}
                span { class: "relative min-w-0 flex-1 truncate", "{conversation.title}" }
            }
        }
    }
}

/// The sidebar of the chat: the product, a button that starts a new chat,
/// the recent conversations and the account menu.
#[component]
pub fn ConversationSidebar(
    conversations: Vec<Conversation>,
    active_id: String,
    person: &'static Person,
    on_select: EventHandler<String>,
    on_new_chat: EventHandler<()>,
) -> Element {
    let indicator = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = reveal_variants_of(should_reduce_motion());
    let list = use_presence_list(
        &conversations,
        |conversation: &Conversation| conversation.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-3",
            div { class: "flex flex-col gap-2",
                div { class: "flex h-9 items-center gap-2 px-1.5",
                    QuillstoneMark {}
                    span { class: "text-[13px] font-semibold", "{PRODUCT_NAME}" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    onclick: move |_| on_new_chat.call(()),
                    class: "w-full justify-start",
                    PlusIcon {}
                    "New chat"
                }
            }
            nav {
                aria_label: "Conversations",
                class: "-mx-2 flex min-h-0 flex-1 flex-col gap-0.5 overflow-y-auto px-2",
                p { class: "text-muted-foreground flex h-6 items-center px-2 text-xs font-medium",
                    "Recent"
                }
                ul { class: "flex flex-col",
                    for row in rows {
                        ConversationRow {
                            key: "{row.key}",
                            conversation: row.item,
                            presence: row.presence,
                            motion,
                            active_id: active_id.clone(),
                            indicator,
                            on_select,
                        }
                    }
                }
            }
            AccountMenu { person }
        }
    }
}
