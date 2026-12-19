use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, LinkIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;

use super::data::{Entry, kind_style_of};
use super::groups::day_label_of;
use super::hash::anchor_of;
use super::session::{entry_key_of, is_pressed_on};

const DETAIL_LABELS: [&str; 2] = ["Show details", "Hide details"];

const BULLET: &str = "bg-foreground/25 size-1 shrink-0 -translate-y-[0.2em] rounded-full";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

fn detail_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide details";
    }
    "Show details"
}

fn chevron_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    ""
}

fn detail_labels() -> Vec<String> {
    let labels = DETAIL_LABELS.iter().map(|label| label.to_string());
    labels.collect()
}

/// One entry of the log: its day, title, kind and summary, a button that copies its link, and
/// its changes folding open under Show details.
#[component]
pub fn EntryRow(
    entry: Entry,
    presence: PresenceRow,
    is_open: bool,
    is_copied: bool,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
    on_copy: EventHandler<&'static str>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let details_id = use_id();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let kind = kind_style_of(entry.kind);
    let anchor = anchor_of(entry.id);
    let entry_key = entry_key_of(entry.id);
    let day_label = day_label_of(entry.date);
    let glyph_key = is_copied.to_string();
    let is_copy_pressed = is_pressed_on(pressed, "copy-", entry.id);
    let copy_look = pressed_quiet_of(is_copy_pressed);
    let copy_class = cn(&["text-muted-foreground shrink-0", copy_look]);
    let is_toggle_pressed = is_pressed_on(pressed, "toggle-", entry.id);
    let toggle_look = pressed_quiet_of(is_toggle_pressed);
    let toggle_class = cn(&["text-primary-ink self-start", toggle_look]);
    let detail_label = detail_label_of(is_open);
    let turn = chevron_class_of(is_open);
    let chevron_class = cn(&[CHEVRON, turn]);
    rsx! {
        li {
            id: "{anchor}",
            "data-anchor": "{entry_key}",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            class: "overflow-hidden",
            article { class: "grid gap-2 px-1.5 py-4 @2xl:grid-cols-[6rem_minmax(0,1fr)] @2xl:gap-6",
                time {
                    datetime: entry.date,
                    class: "text-muted-foreground text-[13px] tabular-nums @2xl:pt-1",
                    "{day_label}"
                }
                div { class: "flex min-w-0 flex-col gap-2",
                    div { class: "flex items-start gap-2",
                        h4 { class: "min-w-0 flex-1 text-base font-semibold text-balance",
                            "{entry.title}"
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Copy the link to {entry.title}",
                            onclick: move |_| on_copy.call(entry.id),
                            class: copy_class,
                            Swap { swap_key: glyph_key,
                                if is_copied {
                                    CheckIcon {}
                                }
                                if !is_copied {
                                    LinkIcon {}
                                }
                            }
                        }
                    }
                    div {
                        Chip { color: kind.color, "{kind.label}" }
                    }
                    p { class: "text-muted-foreground text-sm text-pretty", "{entry.summary}" }
                    Fold { open: is_open, id: details_id.clone(),
                        ul { class: "flex flex-col gap-1.5 pt-1 text-[13px]",
                            for change in entry.changes.iter() {
                                li {
                                    key: "{change}",
                                    class: "flex items-baseline gap-2.5",
                                    span { aria_hidden: "true", class: BULLET }
                                    "{change}"
                                }
                            }
                        }
                    }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        aria_expanded: "{is_open}",
                        aria_controls: "{details_id}",
                        onclick: move |_| on_toggle.call(entry.id),
                        class: toggle_class,
                        WordRoll { text: detail_label, labels: detail_labels() }
                        ChevronDownIcon { class: chevron_class }
                    }
                }
            }
        }
    }
}
