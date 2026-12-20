use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, CheckIcon};
use ndekoui_dioxus::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, OpenChangeReason, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::InboxItem;
use super::inbox_list::{InboxList, unread_label_of};

const DOT_TRANSITION: Transition = Transition::tween(0.18, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

fn dot_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = dot_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    let shown = Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: shown,
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Inbox, nothing unread".to_string();
    }
    if unread_count == 1 {
        return "Inbox, 1 unread".to_string();
    }
    format!("Inbox, {unread_count} unread")
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

/// The bell of the top bar: its dot tells something is unread, and it opens
/// the inbox. Opening a notification closes it.
#[component]
pub fn InboxPopover(
    items: Signal<Vec<InboxItem>>,
    on_mark_all_read: EventHandler<()>,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut is_open = use_signal(|| false);
    let unread_count = unread_count_of(&items.read());
    let has_unread = unread_count > 0;
    let dot_motion = dot_motion_of(should_reduce_motion());
    let dot = use_presence(has_unread, dot_motion);
    let bell_label = bell_label_of(unread_count);
    let unread_label = unread_label_of(unread_count);
    let change_open = move |(next_open, _reason): (bool, OpenChangeReason)| {
        is_open.set(next_open);
    };
    let open_item = move |item_id: &'static str| {
        is_open.set(false);
        on_open.call(item_id);
    };
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_variants, "text-muted-foreground"]);
    rsx! {
        Popover { open: is_open(), on_open_change: change_open,
            PopoverTrigger { class: trigger_class, aria_label: bell_label,
                BellIcon {}
                if dot.is_mounted() {
                    span {
                        aria_hidden: "true",
                        class: "bg-primary ring-background absolute top-1 right-1 size-2 rounded-full ring-2",
                        style: dot.style(),
                        "data-ndekoui-presence": dot.mark(),
                        onmounted: move |event| dot.on_mounted(event),
                    }
                }
            }
            PopoverContent {
                align: Align::End,
                class: "w-[26rem] max-w-[calc(100vw-1rem)] p-0",
                div { class: "flex h-11 items-center justify-between gap-2 ps-4 pe-2",
                    div { class: "flex items-baseline gap-2",
                        PopoverTitle { class: "text-[13px] leading-none font-semibold", "Inbox" }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{unread_label}" }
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
                InboxList {
                    items,
                    list_class: "max-h-[24rem] overflow-y-auto",
                    on_open: open_item,
                    on_toggle_read,
                    on_archive,
                }
            }
        }
    }
}
