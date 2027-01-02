pub mod invoices;
pub mod model;
pub mod order;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::invoices::{FailedNotice, InvoiceRow};
use self::model::Billing;
use self::order::{OrderForm, Summary};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const PAY_MS: u64 = 1_100;

pub struct Settings12 {
    key: Key,
}

component!(Settings12);
ndekoui_gpui::default_new!(Settings12);

#[allow(dead_code)]
impl Settings12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Settings12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let billing = use_signal(window, cx, Billing::new);
        let is_paying = use_memo(window, cx, {
            let billing = billing.clone();
            move || billing.read().is_paying
        });
        let is_retrying = use_memo(window, cx, {
            let billing = billing.clone();
            move || billing.read().is_retrying()
        });
        use_cleanup_effect(window, cx, {
            let billing = billing.clone();
            move || {
                if !is_paying() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let billing = billing.clone();
                        move || billing.write().settle()
                    },
                    PAY_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let billing = billing.clone();
            move || {
                if !is_retrying() {
                    return;
                }
                let timer = start_timeout(
                    {
                        let billing = billing.clone();
                        move || billing.write().finish_retry()
                    },
                    PAY_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let failed = billing.read().failed();
        let invoices = billing.read().invoices.clone();
        let message = billing.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full()
                    .px_4()
                    .py_8(),
            )
            .child(
                div()
                    .look(
                        Look::new().mx_auto().flex().max_w(rems(56.0)).flex_col().gap_5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xl()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Billing"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "What Loom House pays, and what a change would cost.",
                                            ),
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
                                    .child("Illustrative prices"),
                            ),
                    )
                    .when_some(
                        failed,
                        |parent, invoice| {
                            parent.child(FailedNotice::new(invoice, billing))
                        },
                    )
                    .child(
                        div()
                            .look(
                                cn([
                                    card_look(),
                                    Look::new()
                                        .grid()
                                        .items_start()
                                        .gap_6()
                                        .at_container(
                                            px(768.0),
                                            |look| {
                                                look.grid_columns(&[Track::Fr(1.0), Track::Rem(18.0)])
                                            },
                                        ),
                                ]),
                            )
                            .role(Role::Region)
                            .aria_label("Plan and seats")
                            .child(OrderForm::new(billing))
                            .child(Summary::new(billing)),
                    )
                    .child(
                        div()
                            .look(card_look())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Invoices"),
                            )
                            .child(
                                div()
                                    .look(Look::new().mt_1().flex().flex_col())
                                    .role(Role::List)
                                    .children(
                                        invoices
                                            .into_iter()
                                            .map(|invoice| {
                                                InvoiceRow::new(invoice.clone())
                                                    .key(format!("{}-{}", invoice.number, invoice.cents))
                                            }),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
    }
}
