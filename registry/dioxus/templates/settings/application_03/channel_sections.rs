use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::ui::animated_size::AnimatedSize;

use super::data::{Channel, NotificationValues, SwitchKey};
use super::settings_kit::{SETTINGS_SURFACE_BASE, SwitchRow};

const FOLD: &str = "hairline-t border-border hairline-divide-y divide-border";

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const LINE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

/// Channels live in a static list, so the same channel is the same address.
impl PartialEq for Channel {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

fn line_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LINE_VARIANTS
}

#[component]
fn LineRow(text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "block",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

/// A row line that swaps with the value it describes.
#[component]
pub fn SwappingLine(#[props(into)] text: String) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = line_variants_of(should_reduce_motion());
    let lines = use_swap(&text, String::clone);
    let rows = lines.rows();
    rsx! {
        span { class: "relative block",
            for row in rows {
                LineRow {
                    key: "{row.key}",
                    text: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// Rows that fold into the row above them. The surface resizes, the rows below stay put.
#[component]
pub fn Fold(is_open: bool, children: Element) -> Element {
    rsx! {
        AnimatedSize { class: "m-0", content_class: "p-0",
            if is_open {
                div { class: FOLD, {children} }
            }
        }
    }
}

fn master_line_of(channel: &'static Channel, is_on: bool) -> &'static str {
    if is_on {
        return channel.master_line;
    }
    channel.off_line
}

/// The channel switch heads its own list; turning it off folds the events away.
#[component]
pub fn ChannelEvents(
    channel: &'static Channel,
    values: NotificationValues,
    on_switch: EventHandler<(SwitchKey, bool)>,
) -> Element {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    let master_key = channel.master_key;
    let is_on = values.is_on(master_key);
    let master_line = master_line_of(channel, is_on);
    let switch_master = move |checked: bool| on_switch.call((master_key, checked));
    rsx! {
        section { aria_labelledby: labelled_by, class: "flex flex-col gap-3",
            h2 { id: heading_id, class: "text-sm font-medium", "{channel.events_title}" }
            div { class: SETTINGS_SURFACE_BASE,
                SwitchRow {
                    label: channel.master_label,
                    line: rsx! {
                        SwappingLine { text: master_line }
                    },
                    checked: is_on,
                    on_checked_change: switch_master,
                }
                Fold { is_open: is_on,
                    for event in channel.events {
                        SwitchRow {
                            key: "{event.key}",
                            label: event.label,
                            line: rsx! { "{event.line}" },
                            checked: values.is_on(event.key),
                            on_checked_change: move |checked: bool| {
                                on_switch.call((event.key, checked));
                            },
                        }
                    }
                }
            }
        }
    }
}
