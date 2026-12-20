use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::InboxIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};

use crate::components::ui::animated_size::AnimatedSize;

use super::data::InboxItem;
use super::inbox_row::InboxRow;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const FADE_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

/// The items the list draws: the current ones, or the last ones once the
/// list leaves empty, as React keeps a leaving child's last render.
fn kept_items_of(current: Vec<InboxItem>, previous: Option<&Vec<InboxItem>>) -> Vec<InboxItem> {
    if !current.is_empty() {
        return current;
    }
    let Some(previous) = previous else {
        return current;
    };
    previous.clone()
}

fn inbox_empty() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center px-6 py-10 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <InboxIcon />
            </span>
            <p class="mt-3 text-sm font-medium">"No notifications"</p>
            <p class="text-muted-foreground mt-1 max-w-64 text-[13px] text-balance">
                "Mentions, assignments and comments on your tasks arrive here"
            </p>
        </div>
    }
}

/// The notifications, each row folding open or closed as it arrives or
/// is archived; or, once none is left, the empty state. The two fade into
/// each other in place.
#[component]
fn InboxPane(
    has_items: bool,
    presence: PresenceRow,
    items: Signal<Vec<InboxItem>>,
    list_class: &'static str,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_MOTION);
    if !has_items {
        return view! {
            <div style=move || presence.style() node_ref=presence.node()>
                {inbox_empty()}
            </div>
        }
        .into_any();
    }
    let shown_items = Memo::new(move |previous: Option<&Vec<InboxItem>>| {
        let current = items.get();
        kept_items_of(current, previous)
    });
    let list = use_presence_list(shown_items, |item: &InboxItem| item.id, PresenceMode::Sync);
    let class = cn(&["px-1.5 pb-1.5", list_class]);
    view! {
        <ul
            aria-label="Notifications"
            class=class
            style=move || presence.style()
            node_ref=presence.node()
        >
            <For each=move || list.rows() key=|row| row.key let:row>
                <InboxRow
                    item=row.item
                    presence=row.presence
                    items=shown_items
                    on_open=on_open
                    on_toggle_read=on_toggle_read
                    on_archive=on_archive
                />
            </For>
        </ul>
    }
    .into_any()
}

/// The notifications of the inbox, easing to the height of the list or of
/// the empty state that takes its place once all is archived.
#[component]
pub fn InboxList(
    #[prop(into)] items: Signal<Vec<InboxItem>>,
    #[prop(optional)] list_class: &'static str,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let has_items = Signal::derive(move || items.with(|all| !all.is_empty()));
    let swap = use_swap(has_items, |has_items: &bool| *has_items);
    view! {
        <AnimatedSize>
            <div class="relative">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <InboxPane
                        has_items=row.item
                        presence=row.presence
                        items=items
                        list_class=list_class
                        on_open=on_open
                        on_toggle_read=on_toggle_read
                        on_archive=on_archive
                    />
                </For>
            </div>
        </AnimatedSize>
    }
}

pub fn unread_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}
