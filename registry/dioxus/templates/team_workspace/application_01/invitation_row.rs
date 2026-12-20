//! A pending invitation: not a member yet, so its outline is dashed.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MailIcon;
use ndekoui_dioxus::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Invitation, role_label_of};
use super::member_parts::{MEMBER_CARD_HEIGHT, MEMBER_GRID, swap_variants_of};

const ROW_OUTLINE: &str = "hairline-border border-foreground/20 rounded-xl border-dashed";

const REVOKE: &str = "text-destructive-ink hover:bg-destructive/10 hover:text-destructive-ink";

fn sent_line_of(sent_label: &str) -> String {
    format!("Waiting for them to join · {sent_label}")
}

fn sent_key_of(sent_label: &&'static str) -> &'static str {
    sent_label
}

/// The sent line: sending again swaps it for the new one in place.
#[component]
fn SentLine(sent_label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    let line = sent_line_of(sent_label);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{line}"
        }
    }
}

/// A pending invitation: not a member yet, so its outline is dashed.
#[component]
pub fn InvitationRow(
    invitation: Invitation,
    on_resend: EventHandler<String>,
    on_revoke: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = swap_variants_of(should_reduce_motion());
    let role_label = role_label_of(invitation.role);
    let role_line = format!("Invited as {role_label}");
    let sent_lines = use_swap(&invitation.sent_label, sent_key_of);
    let line_rows = sent_lines.rows();
    let resend_id = invitation.id.clone();
    let revoke_id = invitation.id;
    let row_class = cn(&[MEMBER_GRID, MEMBER_CARD_HEIGHT, ROW_OUTLINE]);
    let email = invitation.email;
    rsx! {
        div { class: row_class,
            div { class: "col-span-3 flex min-w-0 items-center gap-3 px-4 py-3 xl:col-span-1",
                span { class: "keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-full",
                    MailIcon { class: "size-4" }
                }
                div { class: "flex min-w-0 flex-col gap-0.5",
                    p { class: "truncate text-[13px] font-medium", "{email}" }
                    p { class: "text-muted-foreground truncate text-xs", "{role_line}" }
                }
            }
            div { class: "xl:hairline-l border-foreground/20 col-span-3 flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 border-dashed px-4 pb-3 xl:col-span-5 xl:py-3",
                span { class: "text-muted-foreground relative inline-flex text-xs",
                    for row in line_rows {
                        SentLine {
                            key: "{row.key}",
                            sent_label: row.item,
                            presence: row.presence,
                            motion: variants,
                        }
                    }
                }
                div { class: "ml-auto flex items-center gap-1",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_resend.call(resend_id.clone()),
                        "Resend"
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_revoke.call(revoke_id.clone()),
                        class: REVOKE,
                        "Revoke"
                    }
                }
            }
        }
    }
}
