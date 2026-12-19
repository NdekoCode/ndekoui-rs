use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::use_presence;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::{OWNERS, OwnerId};
use super::session::BulkMode;

/// What the bar offers arrives with a fade, since the bar changes width
/// around it.
const CHOICES: &str = "flex items-center gap-1 transition-opacity duration-200 starting:opacity-0";

const BAR: &str = "surface-raised pointer-events-auto flex h-11 max-w-full items-center gap-2 rounded-full ps-4 pe-1.5";

const COUNT: &str = "shrink-0 items-baseline gap-1 text-[13px] font-medium";

fn export_word_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Exported";
    }
    "Export"
}

/// On a narrow bar the names of the owners need the room the count takes
/// while one is picked.
fn count_visibility_of(is_picking_owner: bool) -> &'static str {
    if is_picking_owner {
        return "hidden @lg:flex";
    }
    "flex"
}

/// What the bar shows: the live count and mode, or the last ones while the
/// bar leaves with nothing selected.
fn shown_of(count: usize, mode: BulkMode, last: (usize, BulkMode)) -> (usize, BulkMode) {
    if count > 0 {
        return (count, mode);
    }
    last
}

fn owner_class_of(pressed: Option<&'static str>, owner_key: &str) -> String {
    let press_key = format!("owner-{owner_key}");
    let is_pressed = pressed == Some(press_key.as_str());
    cn(&["gap-1 px-1.5 @lg:gap-1.5", pressed_quiet_of(is_pressed)])
}

/// The bar keeps its place at the foot of the block whether it shows or
/// not, so selecting a row moves nothing. The owners are picked in the bar
/// itself: no layer opens over the table.
#[component]
pub fn BulkBar(
    count: usize,
    mode: BulkMode,
    is_exported: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_show_owners: EventHandler<()>,
    on_hide_owners: EventHandler<()>,
    on_assign: EventHandler<OwnerId>,
    on_export: EventHandler<()>,
    on_clear: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = rise_presence_of(should_reduce_motion());
    let has_selection = count > 0;
    let presence = use_presence(has_selection, motion);
    let mut kept = use_hook(|| CopyValue::new((count, mode)));
    let last = kept.cloned();
    let (shown_count, shown_mode) = shown_of(count, mode, last);
    kept.set((shown_count, shown_mode));
    let is_picking_owner = shown_mode == BulkMode::Owners;
    let count_class = cn(&[COUNT, count_visibility_of(is_picking_owner)]);
    let export_word = export_word_of(is_exported);
    let is_assign_pressed = pressed == Some("assign");
    let assign_class = pressed_quiet_of(is_assign_pressed);
    let leave_owners_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let leaves = is_escape && is_picking_owner;
        if leaves {
            on_hide_owners.call(());
        }
    };
    rsx! {
        div { class: "pointer-events-none sticky bottom-4 z-10 flex h-11 justify-center",
            if presence.is_mounted() {
                section {
                    aria_label: "Selected accounts",
                    onkeydown: leave_owners_on_escape,
                    class: BAR,
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    p { class: count_class,
                        MotionNumber { value: shown_count as f64 }
                        "selected"
                    }
                    AnimatedSize { axis: SizeAxis::Width,
                        if is_picking_owner {
                            div {
                                role: "group",
                                aria_label: "Assign to",
                                class: CHOICES,
                                span { class: "text-muted-foreground hidden pe-1 text-xs @lg:inline",
                                    "Assign to"
                                }
                                for owner in OWNERS.iter() {
                                    Button {
                                        key: "{owner.key}",
                                        r#type: "button",
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        "data-bulk-owner": owner.key,
                                        aria_label: "Assign to {owner.name}",
                                        onclick: move |_| on_assign.call(owner.id),
                                        class: owner_class_of(pressed, owner.key),
                                        Avatar {
                                            seed: owner.name,
                                            class: "size-4 @lg:size-5",
                                        }
                                        "{owner.first_name}"
                                    }
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    aria_label: "Back to the actions",
                                    onclick: move |_| on_hide_owners.call(()),
                                    class: "text-muted-foreground",
                                    XIcon {}
                                }
                            }
                        }
                        if !is_picking_owner {
                            div { class: CHOICES,
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    "data-bulk-assign": "true",
                                    onclick: move |_| on_show_owners.call(()),
                                    class: assign_class,
                                    "Assign owner"
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    onclick: move |_| on_export.call(()),
                                    Swap { swap_key: export_word, "{export_word}" }
                                }
                                Button {
                                    r#type: "button",
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::IconSm,
                                    aria_label: "Clear the selection",
                                    onclick: move |_| on_clear.call(()),
                                    class: "text-muted-foreground",
                                    XIcon {}
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
