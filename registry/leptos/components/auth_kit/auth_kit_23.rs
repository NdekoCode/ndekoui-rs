use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronRightIcon, SignatureIcon};

use crate::components::auth_kit::parts::done_step::DoneStep;
use crate::components::auth_kit::parts::step_action::StepAction;
use crate::components::auth_kit::parts::timing::use_after;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::auth_card::{AuthCard, AuthHead, StepSwap, SubmitButton};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SIGN_MS: u64 = 1500;

const ADDRESS: &str = "7Fq2wL9xKd3TzVb8";

const SHORT_ADDRESS: &str = "7Fq2...zVb8";

const WALLET_ROW: &str = "hover:bg-foreground/5 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-start transition-colors duration-150";

const MESSAGE: &str = "bg-foreground/[0.03] rounded-lg p-4 font-mono text-xs leading-5 break-words whitespace-pre-line";

struct Wallet {
    name: &'static str,
    detail: &'static str,
    is_on_phone: bool,
}

const WALLETS: [Wallet; 3] = [
    Wallet {
        name: "Marrowgate",
        detail: "Found in this browser",
        is_on_phone: false,
    },
    Wallet {
        name: "Kestrel Vault",
        detail: "On your phone",
        is_on_phone: true,
    },
    Wallet {
        name: "Palisade Key",
        detail: "On a hardware key",
        is_on_phone: false,
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Wallets,
    Connect(usize),
    Sign(usize),
    Refused(usize),
    Done,
}

fn key_of(step: Step) -> &'static str {
    match step {
        Step::Wallets => "wallets",
        Step::Connect(_) => "connect",
        Step::Sign(_) => "sign",
        Step::Refused(_) => "refused",
        Step::Done => "done",
    }
}

fn first_step_of(index: usize) -> Step {
    if WALLETS[index].is_on_phone {
        return Step::Connect(index);
    }
    Step::Sign(index)
}

fn pairing_link_of(index: usize) -> String {
    let name = WALLETS[index].name;
    let slug = name.to_lowercase().replace(' ', "-");
    format!("wallet:{slug}?app=halden.example&session=4d1e9a70c25b")
}

fn message_text() -> String {
    format!(
        "halden.example asks you to sign in\n\nAccount {ADDRESS}\nRequest 4d1e-9a70\n\nThis moves no money and costs nothing."
    )
}

#[component]
fn WalletRow(index: usize, on_pick: Callback<usize>) -> impl IntoView {
    let wallet = &WALLETS[index];
    view! {
        <li>
            <button
                type="button"
                class=cn(&[WALLET_ROW, FOCUS_RING])
                on:click=move |_| on_pick.run(index)
            >
                <MeshTile seed=wallet.name />
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="truncate text-[13px] font-medium">{wallet.name}</span>
                    <span class="text-muted-foreground text-xs">{wallet.detail}</span>
                </span>
                <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
            </button>
        </li>
    }
}

#[component]
pub fn AuthKit23() -> impl IntoView {
    let step = RwSignal::new(Step::Wallets);
    let is_signing = RwSignal::new(false);
    let finish = move || {
        is_signing.set(false);
        step.set(Step::Done);
    };
    use_after(move || is_signing.get(), SIGN_MS, finish);

    let pick = Callback::new(move |index: usize| step.set(first_step_of(index)));
    let open_wallets = move |_: ()| step.set(Step::Wallets);
    let sign = move |event: ev::SubmitEvent| {
        event.prevent_default();
        is_signing.set(true);
    };

    let wallets_step = move || {
        let wallets =
            (0..WALLETS.len()).map(|index| view! { <WalletRow index=index on_pick=pick /> });
        view! {
            <AuthHead title="Sign in with a wallet">
                "Your wallet proves who you are. Halden never sees its keys."
            </AuthHead>
            <ul class="-mx-3 flex flex-col gap-0.5">{wallets.collect_view()}</ul>
            <p class="text-muted-foreground text-center text-xs">
                "The wallets in this preview are made up."
            </p>
        }
        .into_any()
    };
    let connect_step = move |index: usize| {
        let name = WALLETS[index].name;
        view! {
            <AuthHead title=format!("Scan with {name}")>
                "Open the wallet on your phone and point its camera here."
            </AuthHead>
            <QrCode
                value=pairing_link_of(index)
                label=format!("QR code that connects {name} to Halden")
                class="hairline-ring ring-border size-52 self-center"
            />
            <div class="flex flex-col gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=move |_: ev::MouseEvent| step.set(Step::Sign(index))
                >
                    "Continue as if scanned"
                </Button>
                <StepAction is_quiet=true on_action=open_wallets>
                    "Choose another wallet"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let sign_step = move |index: usize| {
        let name = WALLETS[index].name;
        view! {
            <AuthHead
                mark=move || view! { <MeshTile seed=name size=MeshTileSize::Lg /> }
                title="Sign the message"
            >
                "Connected as "
                <span class="text-foreground font-mono">{SHORT_ADDRESS}</span>
            </AuthHead>
            <div class="flex flex-col gap-2">
                <h3 class="text-muted-foreground flex items-center gap-1.5 text-xs font-medium">
                    <SignatureIcon class="size-3.5" />
                    "What your wallet will show"
                </h3>
                <p class=MESSAGE>{message_text()}</p>
            </div>
            <form on:submit=sign class="flex flex-col gap-2">
                <SubmitButton
                    label="Sign and continue"
                    working_label=format!("Waiting for {name}")
                    is_working=is_signing
                />
                <StepAction
                    is_quiet=true
                    disabled=is_signing
                    on_action=move |_: ()| step.set(Step::Refused(index))
                >
                    "Refuse"
                </StepAction>
            </form>
        }
        .into_any()
    };
    let refused_step = move |index: usize| {
        view! {
            <div role="status">
                <AuthHead
                    mark=|| view! { <StatusOrb tone=StatusOrbTone::Error /> }
                    title="The message was not signed"
                >
                    "Without a signature we cannot tell that the wallet is yours."
                </AuthHead>
            </div>
            <div class="flex flex-col gap-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Lg
                    class="w-full"
                    on_click=move |_: ev::MouseEvent| step.set(Step::Sign(index))
                >
                    "Read the message again"
                </Button>
                <StepAction is_quiet=true on_action=open_wallets>
                    "Choose another wallet"
                </StepAction>
            </div>
        }
        .into_any()
    };
    let done_step = move || {
        view! {
            <DoneStep title="Wallet confirmed" action="Disconnect" on_action=open_wallets>
                "Signed in as "
                <span class="text-foreground font-mono">{SHORT_ADDRESS}</span>
            </DoneStep>
        }
        .into_any()
    };
    let shown_step = move || match step.get() {
        Step::Wallets => wallets_step(),
        Step::Connect(index) => connect_step(index),
        Step::Sign(index) => sign_step(index),
        Step::Refused(index) => refused_step(index),
        Step::Done => done_step(),
    };
    let step_key = Signal::derive(move || key_of(step.get()));

    view! {
        <AuthCard>
            <StepSwap step_key=step_key>{shown_step}</StepSwap>
        </AuthCard>
    }
}
