use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;

use super::data::{HERO, VISIBLE_COUNT};
use super::stack::Stack;

const AVATAR: &str = "outline-background absolute top-0 left-0 size-9 translate-x-[calc(var(--slot)*1.5rem)] outline-2 transition-[translate,opacity] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none";

const ARRIVING: &str = "starting:opacity-0 starting:translate-x-[calc((var(--slot)_-_1)*1.5rem)]";

fn slot_style_of(slot: usize) -> String {
    format!("--slot:{slot}")
}

/// The newest avatar slides in from beside the stack; the first ones are
/// simply there.
fn arrival_class_of(is_newest: bool, has_joined: bool) -> &'static str {
    let is_arriving = is_newest && has_joined;
    if is_arriving {
        return ARRIVING;
    }
    ""
}

fn tuck_class_of(is_tucked: bool) -> &'static str {
    if is_tucked {
        return "opacity-0";
    }
    "opacity-100"
}

fn avatar_class_of(slot: usize, has_joined: bool) -> String {
    let tuck = tuck_class_of(slot >= VISIBLE_COUNT);
    let arrival = arrival_class_of(slot == 0, has_joined);
    cn(&[AVATAR, tuck, arrival])
}

/// Avatars overlap in slots. Each one reads its slot from a custom property
/// and its position follows it with a transition, so a new member shifts
/// the others along without any layout work.
#[component]
pub fn AvatarStack(stack: Stack, has_joined: bool) -> Element {
    let count = f64::from(stack.count);
    rsx! {
        div { class: "flex items-center gap-3",
            div { class: "flex items-center",
                div {
                    "aria-hidden": "true",
                    class: "relative h-9 w-24 shrink-0",
                    for (slot, member) in stack.members.iter().enumerate() {
                        Avatar {
                            key: "{member.id}",
                            seed: member.name.clone(),
                            style: slot_style_of(slot),
                            class: avatar_class_of(slot, has_joined),
                        }
                    }
                }
                span { class: "bg-card hairline-ring ring-border outline-background relative z-10 inline-flex h-9 items-center rounded-full px-3 text-[13px] font-medium outline-2",
                    MotionNumber { value: count, class: "tabular-nums" }
                }
            }
            div { class: "flex flex-col items-start text-start",
                p { class: "text-[13px]", "{HERO.count_caption}" }
                p { class: "text-muted-foreground text-xs", "{HERO.count_note}" }
            }
        }
    }
}
