use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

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
    #[prop(into)] items: Signal<Vec<InboxItem>>,
    on_mark_all_read: Callback<()>,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let unread_count = Signal::derive(move || items.with(|all| unread_count_of(all)));
    let has_none_unread = Signal::derive(move || unread_count.get() == 0);
    let summary = move || {
        let unread_label = unread_label_of(unread_count.get());
        format!("{unread_label} · {WORKSPACE_NAME}")
    };
    let read_all = move |_: MouseEvent| on_mark_all_read.run(());
    view! {
        <div class="min-h-0 flex-1 overflow-y-auto">
            <div class="mx-auto w-full max-w-2xl px-4 py-6 sm:px-6">
                <div class="flex items-center justify-between gap-3">
                    <div class="min-w-0">
                        <h1 class="truncate text-sm font-semibold">"Inbox"</h1>
                        <p class="text-muted-foreground text-xs tabular-nums">{summary}</p>
                    </div>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=has_none_unread
                        on_click=read_all
                        class="text-muted-foreground"
                    >
                        <CheckIcon />
                        "Mark all as read"
                    </Button>
                </div>
                <div class="bg-card hairline-ring ring-border mt-4 rounded-xl pt-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <InboxList
                        items=items
                        on_open=on_open
                        on_toggle_read=on_toggle_read
                        on_archive=on_archive
                    />
                </div>
            </div>
        </div>
    }
}
