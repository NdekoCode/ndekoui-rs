pub mod data;
pub mod panel;
pub mod wallet;

use gpui::{Empty, Role};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{ArrowLeftIcon, ArrowUpRightIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::address_text::AddressText;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::progress::Progress;
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

use self::data::{
    AMOUNT, FACTS, FEE_LIMIT, FEE_USED, NEEDED, RAW, RECEIVER, RECEIVER_NAME,
    STARTING_CONFIRMATIONS, TRANSACTION_ID, fee_share, progress_of, state_label_of,
    state_variant_of, state_words_of,
};
use self::panel::{DetailRow, Illustrative, surface_look};
use self::wallet::{WALLET_ADDRESS, WALLET_NAME, amount_of, token_amount_of, token_of, usd_of};

const TICK_MS: u64 = 1200;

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
        .max_w(rems(48.0))
        .flex_col()
        .gap_4()
        .px_4()
        .py_6()
        .md(|look| look.px_6().py_10())
}

fn card_look() -> Look {
    Look::new().flex().flex_col().gap_4().p_5()
}

fn party_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .min_w_0()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
}

fn say(text: &'static str) {
    toast::message(text, ToastOptions::new());
}

struct Party {
    key: Key,
    label: String,
    name: String,
    address: String,
    mark: AnyElement,
}

component!(Party);

impl Party {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            name: String::new(),
            address: String::new(),
            mark: Empty.into_any_element(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn address(mut self, address: impl Into<String>) -> Self {
        self.address = address.into();
        self
    }

    pub fn mark(mut self, mark: impl IntoElement) -> Self {
        self.mark = mark.into_any_element();
        self
    }
}

impl RenderOnce for Party {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            name,
            address,
            mark,
            ..
        } = self;

        div().look(party_look()).child(mark).child(
            div()
                .look(Look::new().flex().min_w_0().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(label),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(name),
                )
                .child(
                    AddressText::new()
                        .look(Look::new().text_color(theme().muted_foreground).ml_neg_1())
                        .value(address),
                ),
        )
    }
}

pub struct CryptoBlock03 {
    key: Key,
}

component!(CryptoBlock03);
ndekoui_gpui::default_new!(CryptoBlock03);

#[allow(dead_code)]
impl CryptoBlock03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for CryptoBlock03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let confirmations = use_signal(window, cx, || STARTING_CONFIRMATIONS);
        let token = token_of("TRN");
        let count = confirmations();
        let words = state_words_of(count);

        use_cleanup_effect(window, cx, {
            let confirmations = confirmations.clone();
            move || {
                let count = confirmations();
                if count >= NEEDED {
                    return;
                }
                let timer = start_timeout(
                    {
                        let confirmations = confirmations.clone();
                        move || confirmations.set(count + 1)
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        div()
            .look(page_look())
            .child(
                div()
                    .look(content_look())
                    .role(Role::Main)
                    .child(
                        div()
                            .child(
                                Button::new()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).ml_neg_3(),
                                    )
                                    .variant(ButtonVariant::Ghost)
                                    .on_click(move |_| say("The activity page would open here"))
                                    .child(ArrowLeftIcon::new())
                                    .child("Activity"),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([surface_look(), card_look()]))
                            .role(Role::Region)
                            .aria_label("Summary")
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_start().justify_between().gap_3(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().items_center().gap_3())
                                            .child(
                                                TokenMark::new()
                                                    .seed(token.symbol)
                                                    .badge(token.network)
                                                    .size(TokenMarkSize::Lg),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_xl()
                                                                    .line_height(rems(1.75))
                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                    .tabular(),
                                                            )
                                                            .child(format!("Sent {} TRN", amount_of(AMOUNT))),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(theme().muted_foreground)
                                                                    .text_size(px(13.0))
                                                                    .tabular(),
                                                            )
                                                            .child(
                                                                format!("{}, today at 14:02", usd_of(AMOUNT * token.price)),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Badge::new()
                                            .look(Look::new().flex_shrink_0())
                                            .variant(state_variant_of(count))
                                            .child(state_label_of(count)),
                                    ),
                            )
                            .child(
                                Progress::new()
                                    .value(progress_of(count))
                                    .aria_label("Confirmations"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_3()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(words),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex_shrink_0().tabular())
                                            .child(format!("{count} of {NEEDED}")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([surface_look(), card_look()]))
                            .role(Role::Region)
                            .aria_label("Sender and receiver")
                            .child(
                                div()
                                    .look(
                                        Look::new().grid().gap_2().sm(|look| look.grid_cols(2)),
                                    )
                                    .child(
                                        Party::new()
                                            .label("From")
                                            .name(WALLET_NAME)
                                            .address(WALLET_ADDRESS)
                                            .mark(TokenMark::new().seed(WALLET_NAME).into_any_element()),
                                    )
                                    .child(
                                        Party::new()
                                            .label("To")
                                            .name(RECEIVER_NAME)
                                            .address(RECEIVER)
                                            .mark(Avatar::new().seed(RECEIVER_NAME).into_any_element()),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .items_start()
                                    .gap_4()
                                    .sm(|look| look.grid_cols(2)),
                            )
                            .child(
                                div()
                                    .look(cn([surface_look(), card_look()]))
                                    .role(Role::Region)
                                    .aria_label("Details")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Details"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_2p5())
                                            .child(
                                                DetailRow::new()
                                                    .label("Transaction")
                                                    .child(
                                                        AddressText::new()
                                                            .value(TRANSACTION_ID)
                                                            .copy_label("Copy the transaction id"),
                                                    ),
                                            )
                                            .children(
                                                FACTS
                                                    .iter()
                                                    .map(|fact| {
                                                        DetailRow::new()
                                                            .key(fact.label)
                                                            .label(fact.label)
                                                            .child(fact.value)
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(cn([surface_look(), card_look()]))
                                    .role(Role::Region)
                                    .aria_label("Fee")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Fee"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_2p5())
                                            .child(
                                                DetailRow::new()
                                                    .label("Paid")
                                                    .child(token_amount_of(FEE_USED, "TRN")),
                                            )
                                            .child(
                                                DetailRow::new()
                                                    .label("Limit you set")
                                                    .child(token_amount_of(FEE_LIMIT, "TRN")),
                                            )
                                            .child(
                                                DetailRow::new()
                                                    .label("Worth")
                                                    .child(usd_of(FEE_USED * token.price)),
                                            ),
                                    )
                                    .child(
                                        Progress::new()
                                            .value(fee_share())
                                            .aria_label("Share of the fee limit used"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(
                                                "The part of the limit that was not used stayed in your wallet.",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([surface_look(), card_look()]))
                            .role(Role::Region)
                            .aria_label("Raw data")
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().items_center().justify_between().gap_3(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Raw data"),
                                    )
                                    .child(
                                        CopyButton::new().text(RAW).label("Copy the raw data"),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        cn([
                                            Look::new().font_family(MONO),
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.04))
                                                .overflow_x_scroll()
                                                .rounded(theme().radius_lg)
                                                .p_3()
                                                .font_family(MONO)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        ]),
                                    )
                                    .child(RAW),
                            ),
                    )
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
                                Illustrative::new()
                                    .text("Illustrative transaction and prices"),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().gap_2())
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Ghost)
                                            .disabled(count < NEEDED)
                                            .on_click(move |_| {
                                                confirmations.set(STARTING_CONFIRMATIONS)
                                            })
                                            .child("Replay"),
                                    )
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| say(
                                                "The send screen would open with the same receiver",
                                            ))
                                            .child(ArrowUpRightIcon::new())
                                            .child("Send again"),
                                    ),
                            ),
                    ),
            )
    }
}
