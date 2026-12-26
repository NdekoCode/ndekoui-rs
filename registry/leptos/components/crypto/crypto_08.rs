use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, ClockIcon, LoaderCircleIcon, XIcon};

use crate::components::crypto::parts::panel::{Callout, CalloutTone, Panel};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::progress::Progress;
use crate::components::ui::token_mark::TokenMark;

const TICK_MS: u64 = 650;

const NEEDED: u32 = 12;

const FAILS_AT: u32 = 2;

const TRANSACTION_ID: &str = "txsb37p52788b5f3336w8e6adyh7puh3dxykddn2";

const STAGES: [&str; 3] = ["Signed in your wallet", "Seen by the network", "Confirmed"];

const DOT: &str = "relative z-10 flex size-6 shrink-0 items-center justify-center rounded-full text-xs [&>svg]:size-3.5";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StageState {
    Waiting,
    Current,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Tracking {
    ticks: u32,
    has_low_fee: bool,
}

impl Tracking {
    fn is_failed(self) -> bool {
        self.has_low_fee && self.ticks >= FAILS_AT
    }

    fn confirmations(self) -> u32 {
        self.ticks.saturating_sub(1).min(NEEDED)
    }

    fn is_final(self) -> bool {
        self.confirmations() == NEEDED
    }

    fn is_running(self) -> bool {
        !self.is_failed() && !self.is_final()
    }

    fn stage(self) -> usize {
        match self.ticks {
            0 => 1,
            _ => 2,
        }
    }
}

fn stage_state_of(tracking: Tracking, index: usize) -> StageState {
    let current = tracking.stage();
    let is_done = index < current || tracking.is_final();
    if is_done {
        return StageState::Done;
    }
    if index > current {
        return StageState::Waiting;
    }
    if tracking.is_failed() {
        return StageState::Failed;
    }
    StageState::Current
}

fn dot_class_of(state: StageState) -> &'static str {
    match state {
        StageState::Waiting => "bg-muted text-muted-foreground",
        StageState::Current => "bg-primary/10 text-primary-ink",
        StageState::Done => "bg-success/15 text-success-foreground",
        StageState::Failed => "bg-destructive/10 text-destructive-ink",
    }
}

fn stage_hint_of(tracking: Tracking, index: usize) -> String {
    let state = stage_state_of(tracking, index);
    match (index, state) {
        (_, StageState::Failed) => "The network dropped it".to_string(),
        (0, _) => "14:02, fee limit $1.24".to_string(),
        (1, StageState::Done) => "14:02, block 8,204,117".to_string(),
        (1, _) => "Waiting for a block".to_string(),
        (_, StageState::Waiting) => "Final after 12 confirmations".to_string(),
        _ => format!("{} of {NEEDED} confirmations", tracking.confirmations()),
    }
}

fn headline_of(tracking: Tracking) -> &'static str {
    if tracking.is_failed() {
        return "This transaction failed";
    }
    if tracking.is_final() {
        return "This transaction is final";
    }
    "On its way"
}

fn progress_of(tracking: Tracking) -> f64 {
    let done = f64::from(tracking.confirmations());
    done / f64::from(NEEDED) * 100.0
}

fn start(has_low_fee: bool) -> Tracking {
    Tracking {
        ticks: 0,
        has_low_fee,
    }
}

fn dot_icon(state: StageState) -> AnyView {
    match state {
        StageState::Waiting => view! { <ClockIcon /> }.into_any(),
        StageState::Current => view! { <LoaderCircleIcon class="animate-spin" /> }.into_any(),
        StageState::Done => view! { <CheckIcon /> }.into_any(),
        StageState::Failed => view! { <XIcon /> }.into_any(),
    }
}

fn stage_row(tracking: RwSignal<Tracking>, index: usize, name: &'static str) -> impl IntoView {
    let state = Memo::new(move |_| stage_state_of(tracking.get(), index));
    let dot_class = move || cn(&[DOT, dot_class_of(state.get())]);
    let hint = move || stage_hint_of(tracking.get(), index);
    view! {
        <li class="group/stage relative flex gap-3 pb-4 last:pb-0">
            <span
                aria-hidden="true"
                class="bg-border absolute start-3 top-6 bottom-0 w-px -translate-x-1/2 group-last/stage:hidden"
            ></span>
            <span aria-hidden="true" class=dot_class>
                {move || dot_icon(state.get())}
            </span>
            <div class="flex min-w-0 flex-col pt-0.5">
                <span class="text-[13px] font-medium">{name}</span>
                <span class="text-muted-foreground text-xs tabular-nums">{hint}</span>
            </div>
        </li>
    }
}

#[component]
pub fn Crypto08() -> impl IntoView {
    let tracking = RwSignal::new(start(false));
    let is_running = Signal::derive(move || tracking.get().is_running());
    let is_failed = Signal::derive(move || tracking.get().is_failed());
    let headline = Signal::derive(move || headline_of(tracking.get()).to_string());
    let progress = Signal::derive(move || progress_of(tracking.get()));

    Effect::new(move |_| {
        let current = tracking.get();
        if !current.is_running() {
            return;
        }
        let advance = move || {
            let next = Tracking {
                ticks: current.ticks + 1,
                ..current
            };
            tracking.set(next);
        };
        let timer = start_timeout(advance, TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let replay = Callback::new(move |_: ev::MouseEvent| tracking.set(start(false)));
    let replay_low = Callback::new(move |_: ev::MouseEvent| tracking.set(start(true)));
    let rows = STAGES
        .into_iter()
        .enumerate()
        .map(move |(index, name)| stage_row(tracking, index, name));
    let buttons = move || {
        if is_failed.get() {
            return view! {
                <Button class="flex-1" on_click=replay>
                    "Send again with a normal fee"
                </Button>
            }
            .into_any();
        }
        view! {
            <Button
                variant=ButtonVariant::Outline
                class="flex-1"
                disabled=is_running
                on_click=replay
            >
                "Replay"
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                class="flex-1"
                disabled=is_running
                on_click=replay_low
            >
                "Replay with a low fee"
            </Button>
        }
        .into_any()
    };

    view! {
        <Panel
            title=headline
            hint="2.5 TRN to Studio rent"
            action=|| view! { <TokenMark seed="TRN" badge="tarnway" /> }
        >
            <Progress value=progress attr:aria-label="Confirmations" />
            <ol class="flex flex-col">{rows.collect_view()}</ol>
            <div class="flex items-center justify-between gap-3 text-[13px]">
                <span class="text-muted-foreground">"Transaction"</span>
                <AddressText value=TRANSACTION_ID copy_label="Copy the transaction id" />
            </div>
            <Fold open=is_failed>
                <Callout tone=CalloutTone::Danger>
                    "The fee was too low to be picked up. The amount never left your wallet."
                </Callout>
            </Fold>
            <div class="flex gap-2">{buttons}</div>
            <LiveRegion message=headline />
        </Panel>
    }
}
