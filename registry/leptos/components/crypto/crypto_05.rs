use leptos::prelude::*;

use crate::components::crypto::parts::panel::{Callout, CalloutTone, Panel};
use crate::components::crypto::parts::token_field::amount_text_of;
use crate::components::crypto::parts::wallet::{
    NETWORKS, Network, TOKENS, WALLET_ADDRESS, network_of,
};
use crate::components::ui::address_text::AddressText;
use crate::components::ui::amount_input::number_of;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::field::{Field, FieldDescription, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

fn address_of(id: &str) -> &'static str {
    match id {
        "veldra" => "vld1tb999c39wfgrmevf8dq472sgrw8mursftfmemt",
        "quorin" => "qrn1ft6bumncaqaxztkdqwhjjsxqcxrzf7ukqkn447",
        "lumeth" => "lmh1qq3mpvpd2rm7p2aj0vf6d7bkvb06u3yd6yyu4d",
        _ => WALLET_ADDRESS,
    }
}

fn symbols_on(id: &str) -> String {
    let symbols: Vec<&str> = TOKENS
        .iter()
        .filter(|token| token.network == id)
        .map(|token| token.symbol)
        .collect();
    symbols.join(" and ")
}

fn request_of(id: &str, amount: &str) -> String {
    let network = network_of(id);
    let address = address_of(id);
    let count = number_of(amount);
    if count <= 0.0 {
        return format!("{}:{address}", network.id);
    }
    format!("{}:{address}?amount={amount}", network.id)
}

fn qr_label_of(id: &str) -> String {
    let network = network_of(id);
    format!("QR code of your {} address", network.name)
}

fn warning_of(id: &str) -> String {
    let network = network_of(id);
    let symbols = symbols_on(id);
    format!(
        "Send only {symbols} on {} to this address. Tokens sent from another network are lost.",
        network.name
    )
}

fn native_hint_of(id: &str) -> String {
    let network = network_of(id);
    format!(
        "Optional, in {}. The code fills it in for the sender.",
        network.native
    )
}

fn network_choice(network: &'static Network) -> impl IntoView {
    view! {
        <label class="bg-foreground/[0.03] has-data-checked:bg-foreground/[0.07] flex cursor-pointer items-center gap-2 rounded-lg p-2 text-[13px] transition-colors duration-150">
            <TokenMark seed=network.id size=TokenMarkSize::Sm />
            <span class="min-w-0 flex-1 truncate">{network.name}</span>
            <RadioGroupItem value=network.id />
        </label>
    }
}

#[component]
pub fn Crypto05() -> impl IntoView {
    let picked = RwSignal::new("tarnway".to_string());
    let amount = RwSignal::new(String::new());
    let request = Signal::derive(move || request_of(&picked.get(), &amount.get()));
    let qr_label = Signal::derive(move || qr_label_of(&picked.get()));
    let address = Signal::derive(move || address_of(&picked.get()).to_string());
    let choices = NETWORKS.iter().map(network_choice);

    view! {
        <Panel title="Receive" hint="Pick the network the sender will use." class="max-w-sm">
            <RadioGroup
                attr:aria-label="Network"
                class="grid grid-cols-2 gap-2"
                value=picked
                on_value_change=move |next: String| picked.set(next)
            >
                {choices.collect_view()}
            </RadioGroup>
            <div class="flex flex-col items-center gap-3 py-2">
                <Swap swap_key=picked>
                    <QrCode value=request label=qr_label class="size-44" />
                </Swap>
                <AddressText value=address />
            </div>
            <Field class="gap-1.5">
                <FieldLabel>"Amount to request"</FieldLabel>
                <Input
                    attr:inputmode="decimal"
                    attr:placeholder="0"
                    class="tabular-nums"
                    value=amount
                    on_value_change=move |typed: String| amount.set(amount_text_of(&typed))
                />
                <FieldDescription class="text-xs">
                    {move || native_hint_of(&picked.get())}
                </FieldDescription>
            </Field>
            <Callout tone=CalloutTone::Warning>{move || warning_of(&picked.get())}</Callout>
        </Panel>
    }
}
