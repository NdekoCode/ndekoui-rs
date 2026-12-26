use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronRightIcon, UnlinkIcon, WalletIcon};

use crate::components::crypto::parts::panel::{Callout, CalloutTone, LINK_ROW, use_work};
use crate::components::crypto::parts::wallet::WALLET_ADDRESS;
use crate::components::ui::address_text::{AddressText, short_address_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
    DialogTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const CONNECT_MS: u64 = 1300;

const TILE: &str = "keycap-3d flex size-9 shrink-0 items-center justify-center rounded-lg";

#[derive(Debug, PartialEq)]
struct Wallet {
    id: &'static str,
    name: &'static str,
    hint: &'static str,
    is_locked: bool,
}

static WALLETS: [Wallet; 4] = [
    Wallet {
        id: "alder",
        name: "Alder",
        hint: "Found in this browser",
        is_locked: false,
    },
    Wallet {
        id: "pocketfern",
        name: "Pocketfern",
        hint: "Opens on your phone",
        is_locked: false,
    },
    Wallet {
        id: "stonekey",
        name: "Stonekey",
        hint: "Hardware key, plug it in first",
        is_locked: true,
    },
    Wallet {
        id: "harbor-vault",
        name: "Harbor vault",
        hint: "Shared wallet for a team",
        is_locked: false,
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Choosing,
    Asking(&'static Wallet),
    Refused(&'static Wallet),
    Connected(&'static Wallet),
}

fn stage_after(wallet: &'static Wallet, attempts: u32) -> Stage {
    let is_refused = wallet.is_locked && attempts < 2;
    if is_refused {
        return Stage::Refused(wallet);
    }
    Stage::Connected(wallet)
}

fn title_of(stage: Stage) -> String {
    match stage {
        Stage::Choosing => "Connect a wallet".to_string(),
        Stage::Asking(wallet) => format!("Waiting for {}", wallet.name),
        Stage::Refused(wallet) => format!("{} did not answer", wallet.name),
        Stage::Connected(wallet) => format!("{} is connected", wallet.name),
    }
}

fn text_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Choosing => {
            "The app sees your address and balances. It cannot move anything without your approval."
        }
        Stage::Asking(_) => "Approve the request in your wallet. This window follows on its own.",
        Stage::Refused(_) => "The device is locked. Unlock it, keep it plugged in, then ask again.",
        Stage::Connected(_) => "Each payment or signature will still ask for your approval.",
    }
}

fn wallet_of(stage: Stage) -> Option<&'static Wallet> {
    match stage {
        Stage::Choosing => None,
        Stage::Asking(wallet) | Stage::Refused(wallet) | Stage::Connected(wallet) => Some(wallet),
    }
}

fn trigger_class() -> String {
    button_variants(ButtonVariant::Outline, ButtonSize::Lg)
}

fn wallet_row(wallet: &'static Wallet, on_pick: Callback<&'static Wallet>) -> impl IntoView {
    view! {
        <button type="button" class=LINK_ROW on:click=move |_| on_pick.run(wallet)>
            <span class=TILE>
                <TokenMark seed=wallet.id size=TokenMarkSize::Sm />
            </span>
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{wallet.name}</span>
                <span class="text-muted-foreground truncate text-xs">{wallet.hint}</span>
            </span>
            <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
        </button>
    }
}

fn trigger_view(is_connected: bool) -> AnyView {
    if is_connected {
        return view! {
            <span aria-hidden="true" class="bg-success size-2 rounded-full"></span>
            <span class="font-mono">{short_address_of(WALLET_ADDRESS)}</span>
        }
        .into_any();
    }
    view! {
        <WalletIcon />
        "Connect wallet"
    }
    .into_any()
}

#[component]
pub fn Crypto01() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let stage = RwSignal::new(Stage::Choosing);
    let attempts = RwSignal::new(0_u32);
    let is_asking = RwSignal::new(false);
    let title = Signal::derive(move || title_of(stage.get()));

    use_work(is_asking, CONNECT_MS, move || {
        let Some(wallet) = wallet_of(stage.get_untracked()) else {
            return;
        };
        stage.set(stage_after(wallet, attempts.get_untracked()));
    });

    let ask = Callback::new(move |wallet: &'static Wallet| {
        attempts.update(|count| *count += 1);
        stage.set(Stage::Asking(wallet));
        is_asking.set(true);
    });
    let start_over = move || {
        is_asking.set(false);
        attempts.set(0);
        stage.set(Stage::Choosing);
    };
    let reset = Callback::new(move |_: ev::MouseEvent| start_over());
    let close = Callback::new(move |_: ev::MouseEvent| is_open.set(false));
    let change_open = move |next: bool| {
        is_open.set(next);
        let is_done = matches!(stage.get_untracked(), Stage::Connected(_));
        let should_reset = !next && !is_done;
        if should_reset {
            start_over();
        }
    };

    let body = move || {
        match stage.get() {
        Stage::Choosing => {
            let rows = WALLETS.iter().map(move |wallet| wallet_row(wallet, ask));
            view! { <div class="-mx-2.5 flex flex-col gap-0.5">{rows.collect_view()}</div> }
                .into_any()
        }
        Stage::Asking(wallet) => view! {
            <div class="flex flex-col items-center gap-4 py-3">
                <div class="relative flex items-center justify-center">
                    <TokenMark seed=wallet.id size=TokenMarkSize::Lg />
                    <span class="border-foreground/10 border-t-primary absolute -inset-2 animate-spin rounded-full border-2"></span>
                </div>
                <Button variant=ButtonVariant::Ghost on_click=reset>
                    "Cancel the request"
                </Button>
            </div>
        }
        .into_any(),
        Stage::Refused(wallet) => view! {
            <Callout tone=CalloutTone::Danger>
                "No connection was made and nothing was shared."
            </Callout>
            <DialogFooter>
                <Button variant=ButtonVariant::Outline on_click=reset>
                    "Choose another wallet"
                </Button>
                <Button on_click=move |_: ev::MouseEvent| ask.run(wallet)>"Ask again"</Button>
            </DialogFooter>
        }
        .into_any(),
        Stage::Connected(wallet) => view! {
            <div class="bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-3">
                <TokenMark seed=wallet.id />
                <div class="flex min-w-0 flex-1 flex-col">
                    <span class="text-[13px] font-medium">"Main account"</span>
                    <AddressText value=WALLET_ADDRESS class="-ms-1" />
                </div>
            </div>
            <DialogFooter>
                <Button variant=ButtonVariant::Outline on_click=reset>
                    <UnlinkIcon />
                    "Disconnect"
                </Button>
                <Button on_click=close>"Go to the app"</Button>
            </DialogFooter>
        }
        .into_any(),
    }
    };

    view! {
        <Dialog open=is_open on_open_change=change_open>
            <DialogTrigger class=trigger_class()>
                {move || trigger_view(matches!(stage.get(), Stage::Connected(_)))}
            </DialogTrigger>
            <DialogContent class="max-w-sm">
                <DialogHeader>
                    <DialogTitle>{move || title.get()}</DialogTitle>
                    <DialogDescription>{move || text_of(stage.get())}</DialogDescription>
                </DialogHeader>
                {body}
                <LiveRegion message=title />
            </DialogContent>
        </Dialog>
    }
}
