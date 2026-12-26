pub mod choice_menu;
pub mod invite;
pub mod member_list;
pub mod model;

use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::ui::live_region::LiveRegion;

use self::invite::{InvitationRow, InviteForm};
use self::member_list::{MemberList, RemoveDialog};
use self::model::Team;

const CARD: &str = "bg-card hairline-ring ring-border flex flex-col gap-4 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[component]
pub fn Settings10() -> impl IntoView {
    let team = RwSignal::new(Team::new());
    let invitations = Memo::new(move |_| team.with(|team| team.invitations.clone()));
    let has_invitations = move || invitations.with(|invitations| !invitations.is_empty());
    let seats = move || team.with(Team::seats_text);
    let message = Signal::derive(move || team.with(|team| team.spoken.clone()));
    let rows = move || {
        let invitations = invitations.get().into_iter();
        invitations
            .map(|invitation| view! { <InvitationRow invitation=invitation team=team /> })
            .collect_view()
    };
    view! {
        <div class="bg-background text-foreground @container min-h-dvh w-full px-4 py-8">
            <div class="mx-auto flex max-w-3xl flex-col gap-5">
                <header class="flex flex-wrap items-end justify-between gap-2">
                    <div>
                        <h1 class="text-xl font-semibold">"Members"</h1>
                        <p class="text-muted-foreground text-[13px]">
                            "Who works here and what each person can change."
                        </p>
                    </div>
                    <p class="text-muted-foreground text-xs tabular-nums">{seats}</p>
                </header>
                <section aria-label="Invitations" class=CARD>
                    <InviteForm team=team />
                    <Show when=has_invitations>
                        <div>
                            <h2 class="text-sm font-medium">"Waiting for an answer"</h2>
                            <ul class="flex flex-col">{rows}</ul>
                        </div>
                    </Show>
                </section>
                <section aria-label="Members" class=cn(&[CARD, "min-w-0"])>
                    <MemberList team=team />
                </section>
            </div>
            <RemoveDialog team=team />
            <LiveRegion message=message />
        </div>
    }
}
