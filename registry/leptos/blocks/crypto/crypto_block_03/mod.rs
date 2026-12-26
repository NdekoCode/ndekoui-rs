pub mod data;
pub mod panel;
pub mod wallet;

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{ArrowLeftIcon, ArrowUpRightIcon};
use ndekoui_leptos::toast::ToastOptions;
use ndekoui_leptos::{cn, toast};

use self::data::{
    AMOUNT, FACTS, FEE_LIMIT, FEE_USED, NEEDED, RAW, RECEIVER, RECEIVER_NAME,
    STARTING_CONFIRMATIONS, TRANSACTION_ID, fee_share, progress_of, state_label_of,
    state_variant_of, state_words_of,
};
use self::panel::{DetailRow, Illustrative, SURFACE};
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, amount_of, token_amount_of, token_of, usd_of};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::progress::Progress;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const TICK_MS: u64 = 1200;

const PAGE: &str = "bg-background text-foreground min-h-dvh w-full";

const CONTENT: &str = "mx-auto flex w-full max-w-3xl flex-col gap-4 px-4 py-6 md:px-6 md:py-10";

const CARD: &str = "flex flex-col gap-4 p-5";

const PARTY: &str = "bg-foreground/[0.03] flex min-w-0 items-center gap-3 rounded-lg p-3";

fn say(text: &'static str) {
    toast::message(text, ToastOptions::new());
}

#[component]
fn Party(
    #[prop(into)] label: String,
    #[prop(into)] name: String,
    #[prop(into)] address: String,
    #[prop(into)] mark: ViewFn,
) -> impl IntoView {
    view! {
        <div class=PARTY>
            {mark.run()}
            <div class="flex min-w-0 flex-col">
                <span class="text-muted-foreground text-xs">{label}</span>
                <span class="truncate text-[13px] font-medium">{name}</span>
                <AddressText value=address class="text-muted-foreground -ms-1" />
            </div>
        </div>
    }
}

#[component]
pub fn CryptoBlock03() -> impl IntoView {
    let confirmations = RwSignal::new(STARTING_CONFIRMATIONS);
    let token = token_of("TRN");
    let progress = Signal::derive(move || progress_of(confirmations.get()));
    let variant = Signal::derive(move || state_variant_of(confirmations.get()));
    let is_confirming = Signal::derive(move || confirmations.get() < NEEDED);
    let facts = FACTS
        .iter()
        .map(|fact| view! { <DetailRow label=fact.label>{fact.value}</DetailRow> });

    Effect::new(move |_| {
        let count = confirmations.get();
        if count >= NEEDED {
            return;
        }
        let timer = start_timeout(move || confirmations.set(count + 1), TICK_MS);
        on_cleanup(move || timer.clear());
    });

    let go_back = |_: ev::MouseEvent| say("The activity page would open here");
    let send_again = |_: ev::MouseEvent| say("The send screen would open with the same receiver");
    let replay = Callback::new(move |_: ev::MouseEvent| confirmations.set(STARTING_CONFIRMATIONS));

    view! {
        <div class=PAGE>
            <main class=CONTENT>
                <div>
                    <Button
                        variant=ButtonVariant::Ghost
                        class="text-muted-foreground -ms-3"
                        on_click=go_back
                    >
                        <ArrowLeftIcon />
                        "Activity"
                    </Button>
                </div>
                <section aria-label="Summary" class=cn(&[SURFACE, CARD])>
                    <div class="flex items-start justify-between gap-3">
                        <div class="flex min-w-0 items-center gap-3">
                            <TokenMark
                                seed=token.symbol
                                badge=token.network
                                size=TokenMarkSize::Lg
                            />
                            <div class="flex min-w-0 flex-col">
                                <h1 class="text-xl font-semibold tabular-nums">
                                    "Sent " {amount_of(AMOUNT)} " TRN"
                                </h1>
                                <p class="text-muted-foreground text-[13px] tabular-nums">
                                    {usd_of(AMOUNT * token.price)} ", today at 14:02"
                                </p>
                            </div>
                        </div>
                        <Badge variant=variant class="shrink-0">
                            {move || state_label_of(confirmations.get())}
                        </Badge>
                    </div>
                    <Progress value=progress attr:aria-label="Confirmations" />
                    <div class="flex items-baseline justify-between gap-3 text-xs">
                        <p aria-live="polite" class="text-muted-foreground">
                            {move || state_words_of(confirmations.get())}
                        </p>
                        <span class="shrink-0 tabular-nums">
                            {move || confirmations.get()} " of " {NEEDED}
                        </span>
                    </div>
                </section>
                <section aria-label="Sender and receiver" class=cn(&[SURFACE, CARD])>
                    <div class="grid gap-2 sm:grid-cols-2">
                        <Party
                            label="From"
                            name=WALLET_NAME
                            address=WALLET_ADDRESS
                            mark=|| view! { <TokenMark seed=WALLET_NAME /> }
                        />
                        <Party
                            label="To"
                            name=RECEIVER_NAME
                            address=RECEIVER
                            mark=|| view! { <Avatar seed=RECEIVER_NAME /> }
                        />
                    </div>
                </section>
                <div class="grid items-start gap-4 sm:grid-cols-2">
                    <section aria-label="Details" class=cn(&[SURFACE, CARD])>
                        <h2 class="text-sm font-medium">"Details"</h2>
                        <div class="flex flex-col gap-2.5">
                            <DetailRow label="Transaction">
                                <AddressText
                                    value=TRANSACTION_ID
                                    copy_label="Copy the transaction id"
                                />
                            </DetailRow>
                            {facts.collect_view()}
                        </div>
                    </section>
                    <section aria-label="Fee" class=cn(&[SURFACE, CARD])>
                        <h2 class="text-sm font-medium">"Fee"</h2>
                        <div class="flex flex-col gap-2.5">
                            <DetailRow label="Paid">{token_amount_of(FEE_USED, "TRN")}</DetailRow>
                            <DetailRow label="Limit you set">
                                {token_amount_of(FEE_LIMIT, "TRN")}
                            </DetailRow>
                            <DetailRow label="Worth">{usd_of(FEE_USED * token.price)}</DetailRow>
                        </div>
                        <Progress value=fee_share() attr:aria-label="Share of the fee limit used" />
                        <p class="text-muted-foreground text-xs text-pretty">
                            "The part of the limit that was not used stayed in your wallet."
                        </p>
                    </section>
                </div>
                <section aria-label="Raw data" class=cn(&[SURFACE, CARD])>
                    <div class="flex items-center justify-between gap-3">
                        <h2 class="text-sm font-medium">"Raw data"</h2>
                        <CopyButton text=RAW label="Copy the raw data" />
                    </div>
                    <pre class="bg-foreground/[0.04] overflow-x-auto rounded-lg p-3 font-mono text-xs">
                        {RAW}
                    </pre>
                </section>
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <Illustrative text="Illustrative transaction and prices" />
                    <div class="flex gap-2">
                        <Button
                            variant=ButtonVariant::Ghost
                            disabled=is_confirming
                            on_click=replay
                        >
                            "Replay"
                        </Button>
                        <Button variant=ButtonVariant::Outline on_click=send_again>
                            <ArrowUpRightIcon />
                            "Send again"
                        </Button>
                    </div>
                </div>
            </main>
        </div>
    }
}
