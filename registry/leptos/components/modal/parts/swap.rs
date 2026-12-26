use leptos::prelude::*;
use leptos::tachys::reactive_graph::OwnedView;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::motion::{SwapKind, swap_variants_of};

const SWAP: &str = "relative inline-flex items-center";

const CONTENT: &str = "inline-flex items-center gap-[inherit] whitespace-nowrap";

fn follow_or_hold(content: &Owner, is_current: bool) {
    if is_current {
        content.resume();
        return;
    }
    content.pause();
}

#[component]
pub fn Swap(
    #[prop(into)] swap_key: Signal<String>,
    #[prop(optional)] kind: SwapKind,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] content_class: MaybeProp<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get(), kind));
    let list = use_swap(swap_key, String::clone);
    let swap_class = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[SWAP, &caller_classes])
    };
    let row_class = Signal::derive(move || {
        let caller_class = content_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[CONTENT, &caller_classes])
    });
    view! {
        <span class=swap_class>
            <For each=move || list.rows() key=|row| row.key.clone() let:row>
                <SwapRow
                    row_key=row.key
                    swap_key=swap_key
                    presence=row.presence
                    motion=motion
                    class=row_class
                    content=children.clone()
                />
            </For>
        </span>
    }
}

#[component]
fn SwapRow(
    row_key: String,
    swap_key: Signal<String>,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    class: Signal<String>,
    content: ChildrenFn,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let content_owner = Owner::new();
    let held_owner = content_owner.clone();
    ImmediateEffect::new_scoped(move || {
        let is_current = swap_key.with(|current| *current == row_key);
        follow_or_hold(&held_owner, is_current);
    });
    let content_view = content_owner.with(|| content());
    let drawn = OwnedView::new_with_owner(content_view, content_owner);
    view! {
        <span class=class style=move || presence.style() node_ref=presence.node()>
            {drawn}
        </span>
    }
}
