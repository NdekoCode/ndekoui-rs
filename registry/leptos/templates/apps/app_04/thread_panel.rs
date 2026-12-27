use leptos::prelude::*;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::words::count_of;

use super::composer::Composer;
use super::dom::reveal_later;
use super::message_row::MessageRow;
use super::model::Place;
use super::parts::TypingNote;
use super::store::Store;

#[component]
pub fn ThreadPanel(store: Store, parent: u32) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let replies = Memo::new(move |_| store.with(|chat| chat.replies_to(parent)));
    let target = Memo::new(move |_| {
        let last = replies.with(|replies| replies.last().copied());
        store.with(|chat| chat.found.or(last))
    });
    Effect::new(move |_| {
        if let Some(id) = target.get() {
            let selector = format!("[data-thread-log] [data-message=\"{id}\"]");
            reveal_later(selector, should_reduce_motion.get_untracked());
        }
    });
    let count = move || count_of(replies.with(Vec::len), "reply", Some("replies"));
    let row = move |id: u32| {
        let is_grouped = Memo::new(move |_| {
            let replies = replies.get();
            store.with(|chat| chat.follows_same_author(&replies, id))
        });
        view! { <MessageRow store=store id=id is_grouped=is_grouped /> }
    };
    view! {
        <div data-thread-log="true" class="min-h-0 flex-1 overflow-y-auto px-1 pt-3 pb-2">
            <ul>
                <MessageRow store=store id=parent is_grouped=false />
            </ul>
            <p class="text-muted-foreground px-3 pt-3 pb-1 text-xs tabular-nums">{count}</p>
            <ol aria-label="Replies" class="flex flex-col">
                <For each=move || replies.get() key=|id| *id children=row />
            </ol>
        </div>
        <div class="shrink-0 px-3 pb-3">
            <TypingNote store=store place=Place::Thread />
            <Composer store=store place=Place::Thread placeholder="Reply" />
        </div>
    }
}
