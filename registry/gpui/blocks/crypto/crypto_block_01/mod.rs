pub mod activity;
pub mod balance;
pub mod chart;
pub mod data;
pub mod lists;
pub mod panel;
pub mod wallet;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::address_text::AddressText;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle,
};
use crate::components::ui::qr_code::QrCode;
use crate::components::ui::token_mark::TokenMark;

use self::balance::Balance;
use self::lists::{RecentActivity, TokenList};
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, network_of};

fn page_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .min_h(vh(100.0))
        .w_full()
}

fn content_look() -> Look {
    Look::new()
        .mx_auto()
        .flex()
        .w_full()
        .max_w(rems(64.0))
        .flex_col()
        .gap_4()
        .px_4()
        .py_6()
        .md(|look| look.px_6().py_10())
}

pub struct CryptoBlock01 {
    key: Key,
}

component!(CryptoBlock01);
ndekoui_gpui::default_new!(CryptoBlock01);

#[allow(dead_code)]
impl CryptoBlock01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CryptoBlock01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_hidden = use_signal(window, cx, || false);
        let is_receiving = use_signal(window, cx, || false);
        let network = network_of("tarnway");
        div()
            .look(page_look())
            .child(
                div()
                    .look(content_look())
                    .role(Role::Main)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_3())
                                    .child(TokenMark::new().seed(WALLET_NAME).badge(network.id))
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(WALLET_NAME),
                                            )
                                            .child(
                                                AddressText::new()
                                                    .look(
                                                        Look::new().text_color(theme().muted_foreground).ml_neg_1(),
                                                    )
                                                    .value(WALLET_ADDRESS),
                                            ),
                                    ),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Success)
                                    .child(format!("Connected to {}", network.name)),
                            ),
                    )
                    .child(
                        Balance::new(is_hidden)
                            .on_receive({
                                let is_receiving = is_receiving.clone();
                                move |_| is_receiving.set(true)
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .items_start()
                                    .gap_4()
                                    .lg(|look| {
                                        look.grid_columns(&[Track::Fr(3.0), Track::Fr(2.0)])
                                    }),
                            )
                            .child(TokenList::new().is_hidden(is_hidden()))
                            .child(RecentActivity::new().is_hidden(is_hidden())),
                    ),
            )
            .child(
                Dialog::new()
                    .open(is_receiving())
                    .on_open_change(move |next: bool| is_receiving.set(next))
                    .child(
                        DialogContent::new()
                            .look(Look::new().max_w_80())
                            .child(
                                DialogHeader::new()
                                    .child(
                                        DialogTitle::new()
                                            .child(format!("Receive on {}", network.name)),
                                    )
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "Send only TRN and OXD to this address. Tokens from another network are lost.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().items_center().gap_3())
                                    .child(
                                        QrCode::new()
                                            .look(Look::new().size(rems(11.0)))
                                            .value(format!("tarnway:{WALLET_ADDRESS}"))
                                            .label("QR code of your Tarnway address"),
                                    )
                                    .child(AddressText::new().value(WALLET_ADDRESS)),
                            ),
                    ),
            )
    }
}
