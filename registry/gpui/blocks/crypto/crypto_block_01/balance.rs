use gpui::Role;
use ndekoui_gpui::icons::{ArrowUpRightIcon, EyeIcon, EyeOffIcon, QrCodeIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::chart::TrendChart;
use super::data::{change_words, history, total_value};
use super::panel::{Illustrative, surface_look};
use super::wallet::usd_of;

const MASK: &str = "••••••";

fn hide_label_of(is_hidden: bool) -> &'static str {
    if is_hidden {
        return "Show amounts";
    }
    "Hide amounts"
}

pub struct Balance {
    key: Key,
    is_hidden: Signal<bool>,
    on_receive: EventHandler<()>,
}

component!(Balance);

#[allow(dead_code)]
impl Balance {
    #[track_caller]
    pub fn new(is_hidden: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            is_hidden,
            on_receive: Callback::new(|_| {}),
        }
    }

    pub fn on_receive(mut self, on_receive: impl Fn(()) + 'static) -> Self {
        self.on_receive = Callback::new(on_receive);
        self
    }
}

impl RenderOnce for Balance {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_hidden,
            on_receive,
            ..
        } = self;

        let is_hidden = is_hidden;
        let hidden = is_hidden();
        div()
            .look(cn([
                surface_look(),
                Look::new().flex().flex_col().gap_4().p_5(),
            ]))
            .role(Role::Region)
            .aria_label("Balance")
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child("Total balance"),
                            )
                            .child(
                                Swap::new()
                                    .look(
                                        Look::new()
                                            .text_3xl()
                                            .line_height(rems(2.25))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .tabular()
                                            .sm(|look| {
                                                look.text_size(rems(2.25)).line_height(rems(2.5))
                                            }),
                                    )
                                    .swap_key(hidden.to_string())
                                    .content({
                                        let hidden = hidden.clone();
                                        move || {
                                            if hidden {
                                                div()
                                                    .look(Look::new())
                                                    .aria_label("Amount hidden")
                                                    .child(MASK)
                                                    .into_any_element()
                                            } else {
                                                usd_of(total_value()).into_any_element()
                                            }
                                        }
                                    }),
                            )
                            .when(!hidden, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().success_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .tabular(),
                                        )
                                        .child(change_words()),
                                )
                            }),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(hide_label_of(hidden))
                            .aria_pressed(hidden)
                            .on_click(move |_| is_hidden.toggle())
                            .map(|parent| {
                                if hidden {
                                    return parent.child(EyeOffIcon::new());
                                }
                                parent.child(EyeIcon::new())
                            }),
                    ),
            )
            .child(
                TrendChart::new(history())
                    .look(Look::new().h(rems(7.0)))
                    .label("Balance over two weeks, rising"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_cols(2)
                            .gap_2()
                            .sm(|look| look.flex()),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::Lg)
                            .on_click(move |_| {
                                toast::message(
                                    "The send screen would open here",
                                    ToastOptions::new(),
                                );
                            })
                            .child(ArrowUpRightIcon::new())
                            .child("Send"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .on_click(move |_| on_receive.call(()))
                            .child(QrCodeIcon::new())
                            .child("Receive"),
                    ),
            )
            .child(Illustrative::new())
    }
}
