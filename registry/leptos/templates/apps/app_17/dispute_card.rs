use leptos::prelude::*;
use ndekoui_leptos::icons::{SendIcon, UndoIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;

use super::data::PROOFS;
use super::model::{Console, Dispute, Stage, documents_of};

fn hint_of(dispute: &Dispute) -> String {
    let documents = documents_of(dispute.sent);
    match dispute.stage {
        Stage::Open => dispute.due.to_string(),
        Stage::Sent => format!("{documents} sent, the bank decides within 2 weeks"),
        Stage::Accepted => "You accepted it, the customer has the money back".to_string(),
    }
}

fn hint_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "text-warning-foreground text-xs";
    }
    "text-muted-foreground text-xs"
}

#[component]
fn ProofRow(proof: &'static str, desk: RwSignal<Console>) -> impl IntoView {
    let is_checked = Memo::new(move |_| desk.with(|desk| desk.has_proof(proof)));
    view! {
        <label class="flex cursor-pointer items-center gap-2.5 text-[13px]">
            <Checkbox
                checked=is_checked
                on_checked_change=move |_: bool| desk.update(|desk| desk.toggle_proof(proof))
            />
            {proof}
        </label>
    }
}

#[component]
pub fn DisputeCard(dispute: Dispute, desk: RwSignal<Console>) -> impl IntoView {
    let is_open = dispute.stage == Stage::Open;
    let has_no_proof = Signal::derive(move || desk.with(|desk| desk.proof_count() == 0));
    let proofs = PROOFS
        .into_iter()
        .map(|proof| view! { <ProofRow proof=proof desk=desk /> })
        .collect_view();
    let answer = is_open.then(|| {
        view! {
            <fieldset class="flex flex-col gap-2.5">
                <legend class="text-muted-foreground mb-2 text-xs">"What you can show"</legend>
                {proofs}
            </fieldset>
            <div class="flex flex-wrap gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=has_no_proof
                    on_click=move |_| desk.update(Console::send_proofs)
                >
                    <SendIcon />
                    "Send the answer"
                </Button>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="text-destructive-ink"
                    on_click=move |_| desk.update(|desk| desk.is_accepting = true)
                >
                    <UndoIcon />
                    "Accept and refund"
                </Button>
            </div>
        }
    });
    view! {
        <section
            aria-label="Dispute"
            class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3"
        >
            <div>
                <h3 class="text-sm font-medium">{dispute.reason}</h3>
                <p class=hint_look_of(is_open)>{hint_of(&dispute)}</p>
            </div>
            {answer}
        </section>
    }
}
