use dioxus::prelude::*;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{InboxItem, WORKSPACE_NAME};
use super::inbox_list::{InboxList, unread_label_of};

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

/// The inbox as a page: how many notifications wait, a way to read them
/// all, and the list.
#[component]
pub fn InboxPage(
    items: Signal<Vec<InboxItem>>,
    on_mark_all_read: EventHandler<()>,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let unread_count = unread_count_of(&items.read());
    let has_unread = unread_count > 0;
    let unread_label = unread_label_of(unread_count);
    rsx! {
        div { class: "min-h-0 flex-1 overflow-y-auto",
            div { class: "mx-auto w-full max-w-2xl px-4 py-6 sm:px-6",
                div { class: "flex items-center justify-between gap-3",
                    div { class: "min-w-0",
                        h1 { class: "truncate text-sm font-semibold", "Inbox" }
                        p { class: "text-muted-foreground text-xs tabular-nums",
                            "{unread_label} · {WORKSPACE_NAME}"
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: !has_unread,
                        onclick: move |_| on_mark_all_read.call(()),
                        class: "text-muted-foreground",
                        CheckIcon {}
                        "Mark all as read"
                    }
                }
                div { class: "bg-card hairline-ring ring-border mt-4 rounded-xl pt-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    InboxList {
                        items,
                        on_open,
                        on_toggle_read,
                        on_archive,
                    }
                }
            }
        }
    }
}
