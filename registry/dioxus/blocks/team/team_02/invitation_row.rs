//! A pending invitation inside the table: a dashed avatar slot, its state
//! chip and its actions in the row menu.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ClockIcon, EllipsisIcon, MailIcon, SendIcon, TrashIcon};
use ndekoui_dioxus::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
    DropdownMenuSeparator, DropdownMenuTrigger,
};

use super::data::{Invitation, role_label_of};
use super::member_parts::{SwapSlot, TABLE_GRID, TABLE_ROW_HEIGHT, label_swap_of, row_presence_of};

const SENT_CELL: &str = "hairline-l border-border text-muted-foreground hidden min-w-0 items-center gap-2.5 px-4 py-3 text-xs md:col-span-2 md:flex xl:col-span-4";

fn sent_key_of(label: &&'static str) -> &'static str {
    label
}

/// Someone invited who has not joined: an empty dashed slot with an
/// envelope and a clock.
#[component]
fn PendingAvatar() -> Element {
    rsx! {
        span { aria_hidden: "true", class: "relative inline-flex shrink-0",
            span { class: "hairline-border border-foreground/25 text-muted-foreground flex size-9 items-center justify-center rounded-full border-dashed",
                MailIcon { class: "size-4" }
            }
            span { class: "bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px",
                span { class: "chip-3d flex size-4 items-center justify-center rounded-full [--chip:var(--warning)]",
                    ClockIcon { class: "size-2.5", stroke_width: 2.75 }
                }
            }
        }
    }
}

/// When the invitation is sent again, the sent line becomes the new one in
/// place.
#[component]
fn SentLabel(label: &'static str) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = label_swap_of(should_reduce_motion());
    let labels = use_swap(&label, sent_key_of);
    let label_rows = labels.rows();
    rsx! {
        span { class: "relative inline-flex min-w-0",
            for row in label_rows {
                SwapSlot {
                    key: "{row.key}",
                    class: "truncate",
                    presence: row.presence,
                    motion: variants,
                    "{row.item}"
                }
            }
        }
    }
}

/// The waiting state of an invitation, as a warning chip.
#[component]
fn PendingChip() -> Element {
    rsx! {
        Chip { color: "var(--warning)",
            ClockIcon { stroke_width: 2.25 }
            "Pending"
        }
    }
}

/// A pending invitation inside the table: a dashed avatar slot, its state
/// chip and its actions in the row menu.
#[component]
pub fn InvitationRow(
    invitation: Invitation,
    presence: PresenceRow,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let row_presence = use_row_presence(presence, row_motion);
    let role_label = role_label_of(invitation.role);
    let role_line = format!("Invited as {role_label}");
    let resend_id = invitation.id.clone();
    let revoke_id = invitation.id.clone();
    let email = invitation.email;
    let trigger_label = format!("Actions for the invitation of {email}");
    let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_look, "text-muted-foreground"]);
    let row_class = cn(&[TABLE_GRID, "bg-card"]);
    let name_cell_class = cn(&[
        TABLE_ROW_HEIGHT,
        "flex min-w-0 items-center gap-3 px-4 py-3",
    ]);
    rsx! {
        div {
            role: "row",
            class: row_class,
            style: row_presence.style(),
            "data-ndekoui-presence": row_presence.mark(),
            onmounted: move |event| row_presence.on_mounted(event),
            div { role: "cell", class: name_cell_class,
                PendingAvatar {}
                div { class: "flex min-w-0 flex-col gap-0.5",
                    p { class: "truncate text-[13px] font-medium", "{email}" }
                    p { class: "text-muted-foreground truncate text-xs", "{role_line}" }
                }
            }
            div { role: "cell", class: SENT_CELL,
                PendingChip {}
                SentLabel { label: invitation.sent_label }
            }
            div { role: "cell", class: "flex items-center md:hidden", PendingChip {} }
            div {
                role: "cell",
                class: "md:hairline-l border-border flex items-center justify-center",
                DropdownMenu {
                    DropdownMenuTrigger { aria_label: trigger_label, class: trigger_class, EllipsisIcon {} }
                    DropdownMenuContent { align: Align::End, class: "w-48",
                        DropdownMenuItem { onclick: move |_| on_resend.call(resend_id.clone()),
                            SendIcon {}
                            "Resend invitation"
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuItem {
                            variant: DropdownMenuItemVariant::Destructive,
                            onclick: move |_| on_revoke.call(revoke_id.clone()),
                            TrashIcon {}
                            "Revoke invitation"
                        }
                    }
                }
            }
        }
    }
}
