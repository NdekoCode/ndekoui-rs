//! A pending invitation inside the table: a dashed avatar slot, its state
//! chip and its actions in the row menu.

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ClockIcon, EllipsisIcon, MailIcon, SendIcon, TrashIcon};
use ndekoui_leptos::motion::{PresenceRow, use_row_presence, use_swap};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chip::Chip;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuItemVariant,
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
fn PendingAvatar() -> impl IntoView {
    view! {
        <span aria-hidden="true" class="relative inline-flex shrink-0">
            <span class="hairline-border border-foreground/25 text-muted-foreground flex size-9 items-center justify-center rounded-full border-dashed">
                <MailIcon class="size-4" />
            </span>
            <span class="bg-card absolute -right-0.5 -bottom-0.5 flex rounded-full p-px">
                <span class="chip-3d flex size-4 items-center justify-center rounded-full [--chip:var(--warning)]">
                    <ClockIcon class="size-2.5" stroke_width=2.75 />
                </span>
            </span>
        </span>
    }
}

/// When the invitation is sent again, the sent line becomes the new one in
/// place.
#[component]
fn SentLabel(#[prop(into)] label: Signal<&'static str>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let variants = Signal::derive(move || label_swap_of(should_reduce_motion.get()));
    let labels = use_swap(label, sent_key_of);
    view! {
        <span class="relative inline-flex min-w-0">
            <For each=move || labels.rows() key=|row| row.key let:row>
                <SwapSlot class="truncate" presence=row.presence motion=variants>
                    {row.item}
                </SwapSlot>
            </For>
        </span>
    }
}

/// The waiting state of an invitation, as a warning chip.
#[component]
fn PendingChip() -> impl IntoView {
    view! {
        <Chip color="var(--warning)">
            <ClockIcon stroke_width=2.25 />
            "Pending"
        </Chip>
    }
}

/// A pending invitation inside the table: a dashed avatar slot, its state
/// chip and its actions in the row menu.
#[component]
pub fn InvitationRow(
    #[prop(into)] invitation: Signal<Invitation>,
    presence: PresenceRow,
    on_resend: Callback<String>,
    on_revoke: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let row_presence = use_row_presence(presence, row_motion);
    let first = invitation.get_untracked();
    let email = first.email;
    let invitation_id = first.id;
    let role_label = role_label_of(first.role);
    let role_line = format!("Invited as {role_label}");
    let sent_label = Signal::derive(move || invitation.with(|current| current.sent_label));
    let resend_id = invitation_id.clone();
    let resend = Callback::new(move |_: ev::MouseEvent| on_resend.run(resend_id.clone()));
    let revoke = Callback::new(move |_: ev::MouseEvent| on_revoke.run(invitation_id.clone()));
    let trigger_label = format!("Actions for the invitation of {email}");
    let trigger_look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let trigger_class = cn(&[&trigger_look, "text-muted-foreground"]);
    let row_class = cn(&[TABLE_GRID, "bg-card"]);
    let name_cell_class = cn(&[
        TABLE_ROW_HEIGHT,
        "flex min-w-0 items-center gap-3 px-4 py-3",
    ]);
    view! {
        <div
            role="row"
            class=row_class
            style=move || row_presence.style()
            node_ref=row_presence.node()
        >
            <div role="cell" class=name_cell_class>
                <PendingAvatar />
                <div class="flex min-w-0 flex-col gap-0.5">
                    <p class="truncate text-[13px] font-medium">{email}</p>
                    <p class="text-muted-foreground truncate text-xs">{role_line}</p>
                </div>
            </div>
            <div role="cell" class=SENT_CELL>
                <PendingChip />
                <SentLabel label=sent_label />
            </div>
            <div role="cell" class="flex items-center md:hidden">
                <PendingChip />
            </div>
            <div role="cell" class="md:hairline-l border-border flex items-center justify-center">
                <DropdownMenu>
                    <DropdownMenuTrigger attr:aria-label=trigger_label class=trigger_class>
                        <EllipsisIcon />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End class="w-48">
                        <DropdownMenuItem on_click=resend>
                            <SendIcon />
                            "Resend invitation"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem
                            variant=DropdownMenuItemVariant::Destructive
                            on_click=revoke
                        >
                            <TrashIcon />
                            "Revoke invitation"
                        </DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>
        </div>
    }
}
