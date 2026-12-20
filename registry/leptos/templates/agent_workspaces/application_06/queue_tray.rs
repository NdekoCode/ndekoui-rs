use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::count_of;

use super::session::Outgoing;

const REMOVE: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn item_key_of(item: &Outgoing) -> String {
    item.id.to_string()
}

/// Where a message waits in the queue, from 1.
fn position_in(queue: &[Outgoing], id: usize) -> Option<usize> {
    let index = queue.iter().position(|item| item.id == id)?;
    Some(index + 1)
}

/// A message that waits, with its place in the queue. A row that leaves
/// keeps the place it had.
#[component]
fn QueueRow(
    item: Outgoing,
    queue: Signal<Vec<Outgoing>>,
    on_remove: Callback<usize>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = item.id;
    let position = Memo::new(move |previous: Option<&usize>| {
        let found = queue.with(|current| position_in(current, id));
        let kept = previous.copied().unwrap_or(1);
        found.unwrap_or(kept)
    });
    let label = format!("Remove from the queue: {}", item.text);

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-8 items-center gap-2 ps-2 pe-1 text-[13px]">
                <span class="text-muted-foreground w-3 shrink-0 text-xs tabular-nums">
                    {move || position.get()}
                </span>
                <span class="min-w-0 flex-1 truncate">{item.text}</span>
                <button
                    type="button"
                    aria-label=label
                    on:click=move |_| on_remove.run(id)
                    class=REMOVE
                >
                    <XIcon class="size-3.5" />
                </button>
            </div>
        </li>
    }
}

/// The messages that wait for the agent to be done, each one removable.
#[component]
pub fn QueueTray(
    #[prop(into)] queue: Signal<Vec<Outgoing>>,
    on_remove: Callback<usize>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let rows = use_presence_list(queue, item_key_of, PresenceMode::Sync);
    let count = move || {
        let total = queue.with(Vec::len);
        count_of(total, "message", None)
    };

    view! {
        <section
            aria-label="Queued messages"
            class="bg-foreground/[0.04] mb-2 flex flex-col rounded-xl p-1"
        >
            <h3 class="text-muted-foreground flex items-center gap-1.5 px-2 pt-1 pb-0.5 text-xs">
                "Up next" <span class="tabular-nums">{count}</span>
            </h3>
            <ul class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <QueueRow
                        item=row.item
                        queue=queue
                        on_remove=on_remove
                        presence=row.presence
                        motion=motion
                    />
                </For>
            </ul>
        </section>
    }
}
