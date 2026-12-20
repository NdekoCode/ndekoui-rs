use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::InboxIcon;
use ndekoui_dioxus::motion::{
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

fn key_of(item: &InboxItem) -> &'static str {
    item.id
}

/// The notifications, each row folding open or closed as it arrives or
/// is archived; or, once none is left, the empty state. The two fade into
/// each other in place.
#[component]
fn InboxPane(
    items: Vec<InboxItem>,
    presence: PresenceRow,
    list_class: &'static str,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, FADE_MOTION);
    let list = use_presence_list(&items, key_of, PresenceMode::Sync);
    let rows = list.rows();
    if items.is_empty() {
        return rsx! {
            div {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "flex flex-col items-center px-6 py-10 text-center",
                    span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                        InboxIcon {}
                    }
                    p { class: "mt-3 text-sm font-medium", "No notifications" }
                    p { class: "text-muted-foreground mt-1 max-w-64 text-[13px] text-balance",
                        "Mentions, assignments and comments on your tasks arrive here"
                    }
                }
            }
        };
    }
    let class = cn(&["px-1.5 pb-1.5", list_class]);
    rsx! {
        ul {
            aria_label: "Notifications",
            class,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            for row in rows {
                InboxRow {
                    key: "{row.key}",
                    item: row.item,
                    presence: row.presence,
                    on_open,
                    on_toggle_read,
                    on_archive,
                }
            }
        }
    }
}

/// The notifications of the inbox, easing to the height of the list or of
/// the empty state that takes its place once all is archived.
#[component]
pub fn InboxList(
    items: Signal<Vec<InboxItem>>,
    #[props(default)] list_class: &'static str,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let current = items.read().clone();
    let swap = use_swap(&current, |list: &Vec<InboxItem>| !list.is_empty());
    let panes = swap.rows();
    rsx! {
        AnimatedSize {
            div { class: "relative",
                for pane in panes {
                    InboxPane {
                        key: "{pane.key}",
                        items: pane.item,
                        presence: pane.presence,
                        list_class,
                        on_open,
                        on_toggle_read,
                        on_archive,
                    }
                }
            }
        }
    }
}

pub fn unread_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}
