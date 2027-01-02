use gpui::{ClickEvent, Role};
use ndekoui_gpui::drawing::{Drawing, Roots};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::TriangleAlertIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::auth_card::StepSwap;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sparkline::{figure_of, money_of};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::timer_ring::TimerRing;

use super::parts::hold_button::HoldButton;
use super::parts::market::listing_of;
use super::parts::panel::{FigureRow, SIMULATED};
use super::parts::ticket::{Order, OrderKind, Side};

const SYMBOL: &str = "LMRA";

const QUOTE_SECONDS: u32 = 20;

const SECOND_MS: u64 = 1000;

const SEND_MS: u64 = 900;

fn shell_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.035))
        .ring(theme().hairline, theme().border)
        .w_full()
        .min_w_0()
        .max_w_96()
        .rounded(theme().radius_2xl)
        .p_1()
}

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    Review,
    Expired,
    Sending,
    Placed,
}

fn key_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Review => "review",
        Stage::Expired => "expired",
        Stage::Sending => "sending",
        Stage::Placed => "placed",
    }
}

fn spoken_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Review => "",
        Stage::Expired => "The quote expired. Refresh it to go on.",
        Stage::Sending => "Sending the order",
        Stage::Placed => "Order placed",
    }
}

fn first_order() -> Order {
    Order {
        symbol: SYMBOL,
        side: Side::Buy,
        kind: OrderKind::Limit,
        quantity: 15,
        price: listing_of(SYMBOL).price,
    }
}

fn requoted(order: Order) -> Order {
    let price = ((order.price + 0.18) * 100.0).round() / 100.0;
    Order { price, ..order }
}

fn seconds_words_of(seconds: u32) -> String {
    if seconds == 1 {
        return "1 second".to_string();
    }
    format!("{seconds} seconds")
}

fn held_share_of(seconds: u32) -> f64 {
    f64::from(seconds) / f64::from(QUOTE_SECONDS)
}

struct OrderFacts {
    key: Key,
    order: Order,
}

component!(OrderFacts);

impl OrderFacts {
    #[track_caller]
    pub fn new(order: Order) -> Self {
        Self {
            key: Key::here(),
            order,
        }
    }
}

impl RenderOnce for OrderFacts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { order, .. } = self;

        div()
            .look(Look::new().flex().flex_col())
            .child(
                FigureRow::new()
                    .label("Order type")
                    .child(order.kind.word()),
            )
            .child(
                FigureRow::new()
                    .label("Shares")
                    .child(order.quantity.to_string()),
            )
            .child(
                FigureRow::new()
                    .label("Price")
                    .child(figure_of(order.price, 2)),
            )
            .child(FigureRow::new().label("Fee").child(money_of(order.fee())))
            .child(
                FigureRow::new()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .label("Total")
                    .child(money_of(order.total())),
            )
    }
}

pub struct Trading05 {
    key: Key,
}

component!(Trading05);
ndekoui_gpui::default_new!(Trading05);

#[allow(dead_code)]
impl Trading05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trading05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let listing = listing_of(SYMBOL);
        let order = use_signal(window, cx, first_order);
        let stage = use_signal(window, cx, || Stage::Review);
        let seconds = use_signal(window, cx, || QUOTE_SECONDS);
        let current = order();
        let shown_stage = stage();

        use_cleanup_effect(window, cx, {
            let seconds = seconds.clone();
            let stage = stage.clone();
            move || {
                if stage() != Stage::Review {
                    return;
                }
                let left = seconds();
                let tick = {
                    let seconds = seconds.clone();
                    let stage = stage.clone();
                    move || {
                        if left <= 1 {
                            stage.set(Stage::Expired);
                            return;
                        }
                        seconds.set(left - 1);
                    }
                };
                let timer = start_timeout(tick, SECOND_MS);
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let stage = stage.clone();
            move || {
                if stage() != Stage::Sending {
                    return;
                }
                let timer = start_timeout(
                    {
                        let stage = stage.clone();
                        move || stage.set(Stage::Placed)
                    },
                    SEND_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let refresh = {
            let order = order.clone();
            let seconds = seconds.clone();
            let stage = stage.clone();
            move |_: ClickEvent| {
                let next = requoted(order());
                order.set(next);
                seconds.set(QUOTE_SECONDS);
                stage.set(Stage::Review);
            }
        };
        let start_over = {
            let seconds = seconds.clone();
            let stage = stage.clone();
            move |_: ClickEvent| {
                order.set(first_order());
                seconds.set(QUOTE_SECONDS);
                stage.set(Stage::Review);
            }
        };
        let content = Drawing::new({
            let current = current.clone();
            let shown_stage = shown_stage.clone();
            move || match shown_stage {
                Stage::Review => Roots::new()
                    .child(OrderFacts::new(current))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_1p5()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                TimerRing::new()
                                    .share(held_share_of(seconds()))
                                    .seconds(1.0),
                            )
                            .child(format!("Price held for {}", seconds_words_of(seconds()))),
                    )
                    .child(
                        HoldButton::new()
                            .label("Hold to place the order")
                            .on_complete({
                                let stage = stage.clone();
                                move |_| stage.set(Stage::Sending)
                            }),
                    )
                    .into_any_element(),
                Stage::Expired => Roots::new()
                    .child(OrderFacts::new(current))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().warning.opacity(0.1))
                                    .text_color(theme().warning_foreground)
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .rounded(theme().radius_md)
                                    .px_3()
                                    .py_2()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                TriangleAlertIcon::new().look(Look::new().size_4().flex_shrink_0()),
                            )
                            .child("This price has expired. Nothing was sent."),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .size(ButtonSize::Lg)
                            .on_click(refresh.clone())
                            .child("Get a new price"),
                    )
                    .into_any_element(),
                Stage::Sending => div()
                    .look(
                        Look::new()
                            .flex()
                            .h(rems(13.0))
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap_3(),
                    )
                    .child(
                        Spinner::new()
                            .look(Look::new().size_5())
                            .label("Sending the order"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child("Sending to the simulated market"),
                    )
                    .into_any_element(),
                Stage::Placed => Roots::new()
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h(rems(13.0))
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_3()
                                    .text_center(),
                            )
                            .child(
                                DrawnCheck::new()
                                    .tone(DrawnCheckTone::Success)
                                    .label("Done"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(current.words()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .balance()
                                            .tabular(),
                                    )
                                    .child(format!(
                                        "Resting at {}. {} is set aside until it fills.",
                                        figure_of(current.price, 2),
                                        money_of(current.total())
                                    )),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click(start_over.clone())
                            .child("Review it again"),
                    )
                    .into_any_element(),
            }
        });

        div()
            .look(shell_look())
            .role(Role::Region)
            .aria_label("Confirm the order")
            .child(
                div()
                    .look(card_look())
                    .child(
                        div()
                            .look(Look::new().mb_4().flex().items_center().gap_3())
                            .child(
                                CompanyMark::new()
                                    .seed(listing.name)
                                    .size(CompanyMarkSize::Lg),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().flex_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .tabular(),
                                            )
                                            .child(current.words()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(listing.name),
                                    ),
                            )
                            .child(
                                Badge::new()
                                    .variant(BadgeVariant::Secondary)
                                    .child(SIMULATED),
                            ),
                    )
                    .child(
                        StepSwap::new()
                            .step_key(key_of(shown_stage))
                            .content(move || {
                                div()
                                    .look(Look::new().flex().flex_col().gap_4())
                                    .child(content.clone())
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .px_5()
                            .py_3()
                            .text_center()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Letting go before the bar is full keeps the order unsent."),
            )
            .child(LiveRegion::new().message(spoken_of(shown_stage)))
    }
}
