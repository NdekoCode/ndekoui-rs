use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, CheckIcon};
use ndekoui_dioxus::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use super::data::agent_of;
use super::session::NotificationEntry;

const DOT_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const DOT: &str = "bg-primary ring-background absolute end-1 top-1 size-2 rounded-full ring-2";

fn dot_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

/// The dot pops in from a smaller size, or only fades with reduced motion.
fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = dot_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: Target {
            opacity: Some(1.0),
            scale: Some(1.0),
            ..Target::NONE
        },
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Notifications, nothing unread".to_string();
    }
    format!("Notifications, {unread_count} unread")
}

fn unread_line_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}

fn unread_count_of(notifications: &[NotificationEntry]) -> usize {
    let unread = notifications.iter().filter(|note| note.is_unread);
    unread.count()
}

/// One notification: the agent it is about, what happened and when, and a
/// dot while it is unread.
#[component]
fn NotificationRow(note: NotificationEntry) -> Element {
    let agent = agent_of(note.agent_id);
    let color = series_color_of(agent.series);
    rsx! {
        li { class: "flex items-start gap-2.5 rounded-lg px-2 py-2",
            MeshTile { seed: agent.name, color, size: MeshTileSize::Lg }
            div { class: "flex min-w-0 flex-1 flex-col",
                p { class: "text-[13px] leading-5 text-pretty", "{note.text}" }
                p { class: "text-muted-foreground text-xs", "{note.age}" }
            }
            if note.is_unread {
                span {
                    "aria-hidden": "true",
                    class: "bg-primary mt-2 size-1.5 shrink-0 rounded-full",
                }
                span { class: "sr-only", "Unread" }
            }
        }
    }
}

/// The bell of the top bar: a dot while something is unread, and the list
/// of what the agents did and asked, newest first.
#[component]
pub fn NotificationMenu(
    notifications: Vec<NotificationEntry>,
    on_read_all: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let dot_motion = dot_motion_of(should_reduce_motion());
    let unread_count = unread_count_of(&notifications);
    let has_unread = unread_count > 0;
    let dot = use_presence(has_unread, dot_motion);
    let bell_label = bell_label_of(unread_count);
    let unread_line = unread_line_of(unread_count);
    let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_variant, "text-muted-foreground"]);
    rsx! {
        Popover {
            PopoverTrigger { class: trigger_class, aria_label: bell_label,
                BellIcon {}
                if dot.is_mounted() {
                    span {
                        "aria-hidden": "true",
                        class: DOT,
                        style: dot.style(),
                        "data-ndekoui-presence": dot.mark(),
                        onmounted: move |event| dot.on_mounted(event),
                    }
                }
            }
            PopoverContent {
                align: Align::End,
                class: "w-[24rem] max-w-[calc(100vw-1rem)] p-0",
                div { class: "flex h-11 items-center justify-between gap-2 ps-4 pe-2",
                    div { class: "flex items-baseline gap-2",
                        PopoverTitle { class: "text-[13px] leading-none font-semibold", "Notifications" }
                        span { class: "text-muted-foreground text-xs tabular-nums", "{unread_line}" }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: !has_unread,
                        onclick: move |_| on_read_all.call(()),
                        class: "text-muted-foreground",
                        CheckIcon {}
                        "Mark all as read"
                    }
                }
                ul {
                    aria_label: "Notifications",
                    class: "max-h-[22rem] overflow-y-auto px-1.5 pb-1.5",
                    for note in notifications {
                        NotificationRow { key: "{note.id}", note }
                    }
                }
            }
        }
    }
}
