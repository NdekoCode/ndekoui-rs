use leptos::prelude::*;

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::qr_code::QrCode;

use super::choice_menu::ChoiceMenu;
use super::data::TOKENS;
use super::model::Wallet;
use super::parts::{PageCard, token_choices};

#[component]
pub fn ReceivePage(wallet: RwSignal<Wallet>) -> impl IntoView {
    let place = Memo::new(move |_| wallet.with(|wallet| wallet.receive_token));
    let symbol = Signal::derive(move || TOKENS[place.get()].symbol.to_string());
    let address = Signal::derive(move || TOKENS[place.get()].address.to_string());
    let choices = Signal::derive(token_choices);
    let pick = Callback::new(move |symbol: String| {
        wallet.update(|wallet| wallet.pick_receive(&symbol));
    });
    let picture = move || {
        let token = &TOKENS[place.get()];
        let label = format!("Code of the {} address", token.symbol);
        view! { <QrCode value=token.address label=label class="size-44" /> }
    };
    view! {
        <PageCard title="Receive" line="Share this address with the person who pays you.">
            <div class="flex flex-col items-center gap-4">
                <ChoiceMenu
                    label="Token to receive"
                    value=symbol
                    choices=choices
                    on_change=pick
                    class="w-32"
                />
                {picture}
                <p class="text-muted-foreground max-w-64 text-center text-xs text-pretty">
                    "Scan it with a wallet, or copy the address below."
                </p>
            </div>
            <div class="bg-foreground/[0.03] flex items-center gap-2 rounded-lg py-2 ps-3 pe-2">
                <p class="min-w-0 flex-1 font-mono text-xs break-all">{move || address.get()}</p>
                <CopyButton text=address label="Copy the address" />
            </div>
            <p class="text-muted-foreground text-xs text-pretty">
                "Only send " {move || symbol.get()} " on the Veyra network here."
            </p>
        </PageCard>
    }
}
