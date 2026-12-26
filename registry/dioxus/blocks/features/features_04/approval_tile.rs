use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CircleDashedIcon, XIcon};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::wash::Wash;

use super::data::{APPROVAL, TILES};
use super::session::Approval;
use super::tile::Tile;

fn layer_class_of(is_active: bool) -> &'static str {
    if is_active {
        return "opacity-100 transition-opacity delay-100 duration-200 ease-(--ease-out-strong)";
    }
    "pointer-events-none opacity-0 transition-opacity duration-150"
}

#[component]
pub fn ApprovalTile(
    approval: Approval,
    is_approve_pressed: bool,
    on_approve: EventHandler<()>,
    on_decline: EventHandler<()>,
) -> Element {
    let is_none = approval == Approval::None;
    let is_waiting = approval == Approval::Waiting;
    let is_approved = approval == Approval::Approved;
    let is_declined = approval == Approval::Declined;
    let copy = &TILES.approval;
    let inert = (!is_none).then_some(true);
    let aria_hidden = !is_none;
    let class = cn(&[
        "text-muted-foreground flex items-center gap-2 text-[13px]",
        layer_class_of(is_none),
    ]);
    let inert_2 = (!is_waiting).then_some(true);
    let aria_hidden_2 = !is_waiting;
    let class_2 = cn(&[
        "bg-card dark:bg-foreground/[0.06] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
        layer_class_of(is_waiting),
    ]);
    let class_3 = pressed_solid_of(is_approve_pressed);
    let inert_3 = (!is_approved).then_some(true);
    let aria_hidden_3 = !is_approved;
    let class_4 = cn(&[
        "flex items-center gap-2 text-[13px]",
        layer_class_of(is_approved),
    ]);
    let inert_4 = (!is_declined).then_some(true);
    let aria_hidden_4 = !is_declined;
    let class_5 = cn(&[
        "text-muted-foreground flex items-center gap-2 text-[13px]",
        layer_class_of(is_declined),
    ]);
    rsx! {
        Tile { copy,
            Wash { color: "var(--warning)", is_shown: is_waiting }
            div { class: "grid *:col-start-1 *:row-start-1",
                p { inert, aria_hidden: "{aria_hidden}", class,
                    CircleDashedIcon { class: "size-4 shrink-0" }
                    "Nothing is waiting for you"
                }
                div {
                    inert: inert_2,
                    aria_hidden: "{aria_hidden_2}",
                    class: class_2,
                    div { class: "flex flex-col gap-1",
                        p { class: "text-[13px] font-medium", "{APPROVAL.title}" }
                        p { class: "text-muted-foreground text-xs text-pretty", "{APPROVAL.detail}" }
                    }
                    div { class: "flex flex-wrap gap-2",
                        Button {
                            size: ButtonSize::Sm,
                            onclick: move |_| on_approve.call(()),
                            class: "{class_3}",
                            "Approve"
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            onclick: move |_| on_decline.call(()),
                            "Decline"
                        }
                    }
                }
                p {
                    inert: inert_3,
                    aria_hidden: "{aria_hidden_3}",
                    class: class_4,
                    if is_approved {
                        DrawnCheck {
                            tone: DrawnCheckTone::Success,
                            entrance: DrawnCheckEntrance::Draw,
                        }
                    }
                    "Approved, 38 matches posted"
                }
                p {
                    inert: inert_4,
                    aria_hidden: "{aria_hidden_4}",
                    class: class_5,
                    XIcon { class: "size-4 shrink-0" }
                    "Declined, the step was skipped"
                }
            }
        }
    }
}
