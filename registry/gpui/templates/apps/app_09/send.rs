use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::CircleCheckIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};

use super::choice_menu::ChoiceMenu;
use super::data::{NETWORK_NAME, PEOPLE, TOKENS};
use super::format::{money_of, short_address_of};
use super::model::{Page, SPEEDS, SendStep, Wallet};
use super::parts::{DetailRow, PageCard, token_choices};

pub fn speed_segments() -> Vec<Segment> {
    let speeds = SPEEDS.into_iter();
    let segments = speeds.map(|speed| Segment::new(speed.id(), speed.label()));
    segments.collect()
}

struct SendForm {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(SendForm);

impl SendForm {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for SendForm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let address = wallet.read().address.clone();
        let address_error = wallet.read().address_error.clone();
        let amount = wallet.read().amount.clone();
        let amount_error = wallet.read().amount_error.clone();
        let token = wallet.read().token;
        let holding = wallet.read().holding_label(token);
        let worth = wallet.read().amount_worth();
        let speed = wallet.read().speed;
        let submit = {
            let wallet = wallet.clone();
            move |_: FormEvent| {
                prevent_default();
                wallet.write().review();
            }
        };
        control::form(
            submit,
            div()
                .look(Look::new().flex().flex_col().gap_5())
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(address_error.is_some())
                        .child(FieldLabel::new().look(Look::new().mb_1p5()).child("To"))
                        .child(
                            Input::new()
                                .value(address)
                                .placeholder("vy1")
                                .on_value_change({
                                    let wallet = wallet.clone();
                                    move |text: String| wallet.write().change_address(text)
                                }),
                        )
                        .child(ErrorPresence::new().error(address_error)),
                )
                .child(
                    div()
                        .look(Look::new().mt_neg_2().flex().flex_wrap().gap_1p5())
                        .role(Role::Group)
                        .aria_label("People you know")
                        .children(PEOPLE.iter().map(|person| {
                            Button::new()
                                .key(person.address)
                                .r#type("button")
                                .variant(ButtonVariant::Secondary)
                                .size(ButtonSize::Sm)
                                .on_click({
                                    let person = person.clone();
                                    let wallet = wallet.clone();
                                    move |_| {
                                        wallet.write().change_address(person.address.to_string())
                                    }
                                })
                                .child(Avatar::new().look(Look::new().size_4()).seed(person.name))
                                .child(person.name)
                        })),
                )
                .child(
                    Field::new()
                        .look(Look::new().gap_0())
                        .invalid(amount_error.is_some())
                        .child(FieldLabel::new().look(Look::new().mb_1p5()).child("Amount"))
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
                                            move |text: String| wallet.write().change_amount(text)
                                        }),
                                )
                                .child(
                                    ChoiceMenu::new(token_choices())
                                        .look(Look::new().w(rems(7.0)).flex_shrink_0())
                                        .label("Token")
                                        .value(TOKENS[token].symbol)
                                        .on_change({
                                            let wallet = wallet.clone();
                                            move |symbol: String| wallet.write().pick_token(&symbol)
                                        }),
                                ),
                        )
                        .child(ErrorPresence::new().error(amount_error))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .mt_1p5()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child(div().child(worth))
                                .child(
                                    html::button()
                                        .look(
                                            Look::new()
                                                .cursor_pointer()
                                                .rounded(theme().radius_sm)
                                                .hover(|look| {
                                                    look.text_color(theme().foreground).underline()
                                                })
                                                .focus_visible(|look| {
                                                    look.ring(px(3.0), theme().ring.opacity(0.25))
                                                }),
                                        )
                                        .on_click({
                                            let wallet = wallet.clone();
                                            move |_| wallet.write().use_all()
                                        })
                                        .child(format!("Use all, {holding}")),
                                ),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            Segments::new()
                                .look(Look::new().w_full())
                                .label("Speed")
                                .value(speed.id())
                                .segments(speed_segments())
                                .on_value_change(move |id: String| wallet.write().change_speed(&id))
                                .item_look(Look::new().flex_1()),
                        )
                        .child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .tabular(),
                                )
                                .child("Fee ")
                                .child(money_of(speed.fee()))
                                .child(format!(", arrives in {}", speed.wait())),
                        ),
                )
                .child(
                    Button::new()
                        .look(Look::new().w_full())
                        .r#type("submit")
                        .child("Continue"),
                ),
        )
    }
}

struct SendReview {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(SendReview);

impl SendReview {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for SendReview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let token = &TOKENS[wallet.read().token];
        let amount = wallet.read().amount.trim().to_string();
        let worth = wallet.read().amount_worth();
        let recipient = wallet.read().recipient();
        let address = short_address_of(wallet.read().address.trim());
        let speed = wallet.read().speed;
        div()
            .look(Look::new().flex().flex_col().gap_5())
            .child(
                html::inline()
                    .look(Look::new().text_center())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(format!("{amount} {}", token.symbol)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(worth),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(DetailRow::new().label("To").value(recipient))
                    .child(DetailRow::new().label("Address").value(address))
                    .child(
                        DetailRow::new()
                            .label("Network")
                            .value(NETWORK_NAME.to_string()),
                    )
                    .child(DetailRow::new().label("Fee").value(money_of(speed.fee())))
                    .child(
                        DetailRow::new()
                            .label("Arrives in")
                            .value(speed.wait().to_string()),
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
                    .child(
                        "A transfer cannot be undone. Check the last characters of the address.",
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let wallet = wallet.clone();
                                move |_| wallet.write().back_to_form()
                            })
                            .child("Back"),
                    )
                    .child(
                        Button::new()
                            .on_click(move |_| wallet.write().send())
                            .child("Send now"),
                    ),
            )
    }
}

struct SendDone {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(SendDone);

impl SendDone {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for SendDone {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let wallet = wallet;
        let recipient = wallet.read().recipient();
        let wait = wallet.read().speed.wait();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_4()
                    .py_4()
                    .text_center(),
            )
            .child(
                CircleCheckIcon::new()
                    .look(Look::new().text_color(theme().success_foreground).size_10()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("On its way to {recipient}")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(format!("The network confirms it in {wait}.")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().w_full().grid_cols(2).gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click({
                                let wallet = wallet.clone();
                                move |_| wallet.write().start_sending()
                            })
                            .child("Send again"),
                    )
                    .child(
                        Button::new()
                            .on_click(move |_| wallet.write().go_to(Page::Activity))
                            .child("See activity"),
                    ),
            )
    }
}

pub struct SendPage {
    key: Key,
    wallet: Signal<Wallet>,
}

component!(SendPage);

#[allow(dead_code)]
impl SendPage {
    #[track_caller]
    pub fn new(wallet: Signal<Wallet>) -> Self {
        Self {
            key: Key::here(),
            wallet,
        }
    }
}

impl RenderOnce for SendPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallet, .. } = self;

        let step = wallet.read().send_step;
        PageCard::new()
            .title("Send")
            .line("To anyone with an address on the Veyra network.")
            .child(match step {
                SendStep::Form => SendForm::new(wallet).into_any_element(),
                SendStep::Review => SendReview::new(wallet).into_any_element(),
                SendStep::Sent => SendDone::new(wallet).into_any_element(),
            })
    }
}
