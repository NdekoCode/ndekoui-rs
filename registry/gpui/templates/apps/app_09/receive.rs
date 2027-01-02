use ndekoui_gpui::prelude::*;

use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::qr_code::QrCode;

use super::choice_menu::ChoiceMenu;
use super::data::TOKENS;
use super::model::Wallet;
use super::parts::{PageCard, token_choices};

pub struct ReceivePage {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(ReceivePage);

#[allow(dead_code)]
impl ReceivePage {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for ReceivePage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let token = &TOKENS[wallet.read().receive_token];
        PageCard::new()
            .title("Receive")
            .line("Share this address with the person who pays you.")
            .child(
                div()
                    .look(Look::new().flex().flex_col().items_center().gap_4())
                    .child(
                        ChoiceMenu::new(token_choices())
                            .look(Look::new().w_32())
                            .label("Token to receive")
                            .value(token.symbol)
                            .on_change(move |symbol: String| wallet.write().pick_receive(&symbol)),
                    )
                    .child(
                        QrCode::new()
                            .look(Look::new().size(rems(11.0)))
                            .value(token.address)
                            .label(format!("Code of the {} address", token.symbol)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .max_w_64()
                                    .text_center()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Scan it with a wallet, or copy the address below."),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .py_2()
                            .pl_3()
                            .pr_2(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(token.address),
                    )
                    .child(
                        CopyButton::new()
                            .text(token.address)
                            .label("Copy the address"),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(format!(
                        "Only send {} on the Veyra network here.",
                        token.symbol
                    )),
            )
    }
}
