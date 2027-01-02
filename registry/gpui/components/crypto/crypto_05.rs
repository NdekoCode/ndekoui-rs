use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{Callout, CalloutTone, Panel};
use crate::components::crypto::parts::token_field::amount_text_of;
use crate::components::crypto::parts::wallet::{NETWORKS, TOKENS, WALLET_ADDRESS, network_of};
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

pub struct Crypto05 {
    key: Key,
}

component!(Crypto05);
ndekoui_gpui::default_new!(Crypto05);

#[allow(dead_code)]
impl Crypto05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picked = use_signal(window, cx, || "tarnway".to_string());
        let amount = use_signal(window, cx, String::new);
        let id = picked();
        let request = request_of(&id, &amount());

        Panel::new()
            .look(Look::new().max_w_96())
            .title("Receive")
            .hint("Pick the network the sender will use.")
            .child(
                RadioGroup::new()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .aria_label("Network")
                    .value(id.clone())
                    .on_value_change(move |next: String| picked.set(next))
                    .children(NETWORKS.iter().map(|network| {
                        html::label()
                            .key(network.id)
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_lg)
                                    .p_2()
                                    .text_size(px(13.0))
                                    .transition(Moves::COLORS, 150, Curve::Default)
                                    .has_data("checked", |look| {
                                        look.bg(theme().foreground.opacity(0.07))
                                    }),
                            )
                            .child(TokenMark::new().seed(network.id).size(TokenMarkSize::Sm))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1().truncate())
                                    .child(network.name),
                            )
                            .child(RadioGroupItem::new().value(network.id))
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_3().py_2())
                    .child(Swap::new().swap_key(id.clone()).content({
                        let id = id.clone();
                        move || {
                            QrCode::new()
                                .look(Look::new().size(rems(11.0)))
                                .value(request.clone())
                                .label(qr_label_of(&id))
                        }
                    }))
                    .child(AddressText::new().value(address_of(&id))),
            )
            .child(
                Field::new()
                    .look(Look::new().gap_1p5())
                    .child(FieldLabel::new().child("Amount to request"))
                    .child(
                        Input::new()
                            .look(Look::new().tabular())
                            .placeholder("0")
                            .value(amount())
                            .on_value_change(move |typed: String| {
                                amount.set(amount_text_of(&typed))
                            }),
                    )
                    .child(
                        FieldDescription::new()
                            .look(Look::new().text_xs().line_height(rems(1.0)))
                            .child(native_hint_of(&id)),
                    ),
            )
            .child(
                Callout::new()
                    .tone(CalloutTone::Warning)
                    .child(warning_of(&id)),
            )
    }
}
