use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::ArrowUpDownIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;

use super::choice_menu::ChoiceMenu;
use super::data::TOKENS;
use super::model::Wallet;
use super::parts::{DetailRow, PageCard, token_choices};

pub struct SwapPage {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(SwapPage);

#[allow(dead_code)]
impl SwapPage {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for SwapPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let from = wallet.read().swap_from;
        let to = wallet.read().swap_to;
        let amount = wallet.read().swap_amount.clone();
        let error = wallet.read().swap_error.clone();
        let quote = wallet.read().swap_quote();
        let from_holding = wallet.read().holding_label(from);
        let to_holding = wallet.read().holding_label(to);
        let submit = {
            let wallet = wallet.clone();
            move |_: FormEvent| {
                prevent_default();
                wallet.write().swap();
            }
        };
        PageCard::new()
            .title("Swap")
            .line("Trade one token for another at the shown rate.")
            .child(control::form(
                submit,
                div()
                    .look(Look::new().flex().flex_col().gap_4())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_center().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .w_full()
                                            .rounded(theme().radius_lg)
                                            .p_3(),
                                    )
                                    .child(
                                        Field::new()
                                            .look(Look::new().gap_0())
                                            .invalid(error.is_some())
                                            .child(
                                                FieldLabel::new()
                                                    .look(Look::new().mb_1p5())
                                                    .child("You pay"),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().gap_2())
                                                    .child(
                                                        Input::new()
                                                            .look(Look::new().tabular())
                                                            .value(amount)
                                                            .placeholder("0")
                                                            .on_value_change({
                                                                let wallet = wallet.clone();
                                                                move |text: String| {
                                                                    wallet
                                                                        .write()
                                                                        .change_swap_amount(text)
                                                                }
                                                            }),
                                                    )
                                                    .child(
                                                        ChoiceMenu::new(token_choices())
                                                            .look(
                                                                Look::new()
                                                                    .w(rems(7.0))
                                                                    .flex_shrink_0(),
                                                            )
                                                            .label("Token you pay with")
                                                            .value(TOKENS[from].symbol)
                                                            .on_change({
                                                                let wallet = wallet.clone();
                                                                move |symbol: String| {
                                                                    wallet
                                                                        .write()
                                                                        .pick_from(&symbol)
                                                                }
                                                            }),
                                                    ),
                                            )
                                            .child(ErrorPresence::new().error(error)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mt_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!("You hold {from_holding}")),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().z(10).my_neg_3())
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Swap the two tokens")
                                    .on_click({
                                        let wallet = wallet.clone();
                                        move |_| wallet.write().flip()
                                    })
                                    .child(ArrowUpDownIcon::new()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .w_full()
                                            .rounded(theme().radius_lg)
                                            .p_3(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .mb_1p5()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("You get"),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .min_w_0()
                                                            .flex_1()
                                                            .truncate()
                                                            .text_lg()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .tabular(),
                                                    )
                                                    .child(quote.gets_text.clone()),
                                            )
                                            .child(
                                                ChoiceMenu::new(token_choices())
                                                    .look(Look::new().w(rems(7.0)).flex_shrink_0())
                                                    .label("Token you get")
                                                    .value(TOKENS[to].symbol)
                                                    .on_change(move |symbol: String| {
                                                        wallet.write().pick_to(&symbol)
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .mt_1p5()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!("You hold {to_holding}")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(DetailRow::new().label("Rate").value(quote.rate.clone()))
                            .child(
                                DetailRow::new()
                                    .label("Fees, included")
                                    .value(quote.fee.clone()),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .r#type("submit")
                            .child("Swap"),
                    ),
            ))
    }
}
