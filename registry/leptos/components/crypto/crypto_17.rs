use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::SignatureIcon;

use crate::components::crypto::parts::panel::{
    DetailRow, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::status_orb::StatusOrbTone;
use crate::components::ui::token_mark::TokenMark;

const SEND_MS: u64 = 1400;

const NEEDED: usize = 3;

const YOU: usize = 0;

struct Signer {
    name: &'static str,
    role: &'static str,
    vote: Option<bool>,
}

static SIGNERS: [Signer; 5] = [
    Signer {
        name: "You",
        role: "Treasurer",
        vote: None,
    },
    Signer {
        name: "Ines Varga",
        role: "Founder",
        vote: Some(true),
    },
    Signer {
        name: "Tomas Lindqvist",
        role: "Operations",
        vote: Some(true),
    },
    Signer {
        name: "Mara Oduya",
        role: "Legal",
        vote: Some(false),
    },
    Signer {
        name: "Jun Aldana",
        role: "Engineering",
        vote: Some(false),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Waiting,
    Ready,
    Refused,
}

fn vote_of(index: usize, mine: Option<bool>) -> Option<bool> {
    if index == YOU {
        return mine;
    }
    SIGNERS[index].vote
}

fn votes_for(choice: bool, mine: Option<bool>) -> usize {
    (0..SIGNERS.len())
        .filter(|index| vote_of(*index, mine) == Some(choice))
        .count()
}

fn verdict_of(mine: Option<bool>) -> Verdict {
    if votes_for(true, mine) >= NEEDED {
        return Verdict::Ready;
    }
    let most_refusals = SIGNERS.len() - NEEDED;
    if votes_for(false, mine) > most_refusals {
        return Verdict::Refused;
    }
    Verdict::Waiting
}

fn verdict_words_of(mine: Option<bool>) -> String {
    let approvals = votes_for(true, mine);
    match verdict_of(mine) {
        Verdict::Ready => "Enough approvals. Anyone of the group can send it.".to_string(),
        Verdict::Refused => "Too many refusals. This payment is closed.".to_string(),
        Verdict::Waiting => {
            let missing = NEEDED.saturating_sub(approvals);
            let more = count_of(missing, "more approval", None);
            format!("{more} needed before it can go out.")
        }
    }
}

fn vote_label_of(vote: Option<bool>) -> &'static str {
    match vote {
        Some(true) => "Approved",
        Some(false) => "Refused",
        None => "Waiting",
    }
}

fn vote_variant_of(vote: Option<bool>) -> BadgeVariant {
    match vote {
        Some(true) => BadgeVariant::Success,
        Some(false) => BadgeVariant::Destructive,
        None => BadgeVariant::Secondary,
    }
}

fn tick_class_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "bg-success h-1.5 flex-1 rounded-full transition-colors duration-200";
    }
    "bg-foreground/10 h-1.5 flex-1 rounded-full transition-colors duration-200"
}

fn signer_row(
    index: usize,
    signer: &'static Signer,
    mine: RwSignal<Option<bool>>,
) -> impl IntoView {
    let vote = move || vote_of(index, mine.get());
    let variant = Signal::derive(move || vote_variant_of(vote()));
    view! {
        <li class="flex items-center gap-3">
            <Avatar seed=signer.name class="size-7" />
            <div class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{signer.name}</span>
                <span class="text-muted-foreground truncate text-xs">{signer.role}</span>
            </div>
            <Badge variant=variant>{move || vote_label_of(vote())}</Badge>
        </li>
    }
}

#[component]
pub fn Crypto17() -> impl IntoView {
    let mine = RwSignal::new(None::<bool>);
    let is_sending = RwSignal::new(false);
    let is_sent = RwSignal::new(false);
    let approvals = move || votes_for(true, mine.get());
    let is_not_ready = Signal::derive(move || verdict_of(mine.get()) != Verdict::Ready);
    let has_voted = Memo::new(move |_| mine.get().is_some());
    let state = Signal::derive(move || morph_state_of(is_sending.get()));

    use_work(is_sending, SEND_MS, move || is_sent.set(true));

    let vote = move |next: Option<bool>| Callback::new(move |_: ev::MouseEvent| mine.set(next));
    let send = Callback::new(move |_: ev::MouseEvent| is_sending.set(true));
    let restart = Callback::new(move |_: ev::MouseEvent| {
        mine.set(None);
        is_sent.set(false);
    });
    let buttons = move || {
        if !has_voted.get() {
            return view! {
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    class="flex-1"
                    on_click=vote(Some(false))
                >
                    "Refuse"
                </Button>
                <Button size=ButtonSize::Lg class="flex-1" on_click=vote(Some(true))>
                    <SignatureIcon />
                    "Approve"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Lg
                disabled=is_sending
                on_click=vote(None)
            >
                "Change my vote"
            </Button>
            <MorphButton
                state=state
                labels=MorphLabels::new("Send 420 OXD", "Sending", "Sent")
                size=ButtonSize::Lg
                class="flex-1"
                disabled=is_not_ready
                on_click=send
            />
        }
        .into_any()
    };
    let form = move || {
        let ticks = (0..NEEDED).map(move |place| {
            let tick_class = move || tick_class_of(place < approvals());
            view! { <span class=tick_class></span> }
        });
        let rows = SIGNERS
            .iter()
            .enumerate()
            .map(move |(index, signer)| signer_row(index, signer, mine));
        view! {
            <div class="flex flex-col gap-2">
                <DetailRow label="Amount">"420 OXD"</DetailRow>
                <DetailRow label="To">"Studio rent"</DetailRow>
                <DetailRow label="Reason">"January rent"</DetailRow>
            </div>
            <div class="flex flex-col gap-2">
                <div class="flex items-baseline justify-between text-[13px]">
                    <span class="font-medium">"Approvals"</span>
                    <span class="text-muted-foreground tabular-nums">
                        {approvals} " of " {NEEDED}
                    </span>
                </div>
                <div aria-hidden="true" class="flex gap-1">
                    {ticks.collect_view()}
                </div>
                <p aria-live="polite" class="text-muted-foreground text-xs">
                    {move || verdict_words_of(mine.get())}
                </p>
            </div>
            <ul class="flex flex-col gap-3">{rows.collect_view()}</ul>
            <div class="flex gap-2">{buttons}</div>
        }
    };
    let body = move || {
        if !is_sent.get() {
            return form().into_any();
        }
        let count = votes_for(true, mine.get_untracked());
        let words = format!("420 OXD to Studio rent, approved by {count} people.");
        view! {
            <Outcome tone=StatusOrbTone::Success title="The payment is on its way" text=words>
                <Button variant=ButtonVariant::Outline on_click=restart>
                    "Open the request again"
                </Button>
            </Outcome>
        }
        .into_any()
    };

    let hint = Signal::derive(move || {
        let is_open = !is_sent.get();
        is_open.then(|| "Asked by Ines Varga this morning".to_string())
    });
    let action = move || {
        view! {
            <Show when=move || !is_sent.get()>
                <TokenMark seed="OXD" badge="tarnway" />
            </Show>
        }
    };

    view! {
        <Panel title="Payment 118" hint=hint action=action>
            {body}
        </Panel>
    }
}
