//! A pending invitation: not a member yet, so its outline is dashed.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::MailIcon;
use ndekoui_leptos::motion::{PresenceMotion, PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn SentLine(
    sent_label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {sent_line_of(sent_label)}
        </span>
    }
}

/// A pending invitation: not a member yet, so its outline is dashed.
#[component]
pub fn InvitationRow(
    #[prop(into)] invitation: Signal<Invitation>,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let first = invitation.get_untracked();
    let email = first.email;
    let role_label = role_label_of(first.role);
    let role_line = format!("Invited as {role_label}");
    let sent_label = Signal::derive(move || invitation.with(|current| current.sent_label));
    let sent_lines = use_swap(sent_label, sent_key_of);
    let resend_id = first.id.clone();
    let revoke_id = first.id;
    let resend = move |_: ev::MouseEvent| on_resend.run(resend_id.clone());
    let revoke = move |_: ev::MouseEvent| on_revoke.run(revoke_id.clone());
    let row_class = cn(&[MEMBER_GRID, MEMBER_CARD_HEIGHT, ROW_OUTLINE]);
    view! {
        <div class=row_class>
            <div class="col-span-3 flex min-w-0 items-center gap-3 px-4 py-3 xl:col-span-1">
                <span class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-full">
                    <MailIcon class="size-4" />
                </span>
                <div class="flex min-w-0 flex-col gap-0.5">
                    <p class="truncate text-[13px] font-medium">{email}</p>
                    <p class="text-muted-foreground truncate text-xs">{role_line}</p>
                </div>
            </div>
            <div class="xl:hairline-l border-foreground/20 col-span-3 flex min-w-0 flex-wrap items-center gap-x-3 gap-y-2 border-dashed px-4 pb-3 xl:col-span-5 xl:py-3">
                <span class="text-muted-foreground relative inline-flex text-xs">
                    <For each=move || sent_lines.rows() key=|row| row.key let:row>
                        <SentLine sent_label=row.item presence=row.presence motion=variants />
                    </For>
                </span>
                <div class="ml-auto flex items-center gap-1">
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=resend>
                        "Resend"
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=revoke
                        class=REVOKE
                    >
                        "Revoke"
                    </Button>
                </div>
            </div>
        </div>
    }
}
