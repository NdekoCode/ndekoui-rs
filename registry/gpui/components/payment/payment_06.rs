use gpui::Role;
use ndekoui_gpui::icons::{DownloadIcon, LockIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast;
use ndekoui_gpui::toast::ToastOptions;

use crate::components::payment::parts::money::money_of_cents;
use crate::components::payment::parts::panel::{
    Callout, CalloutTone, DetailRow, Panel, morph_state_of, use_work,
};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::segments::{Segment, Segments};

const PAY_MS: u64 = 1400;

const TAX_PERCENT: i64 = 8;

#[derive(Clone)]
struct Line {
    name: &'static str,
    detail: &'static str,
    cents: i64,
}

static LINES: [Line; 3] = [
    Line {
        name: "Brand workshop",
        detail: "2 days at $640",
        cents: 128_000,
    },
    Line {
        name: "Icon set",
        detail: "48 icons",
        cents: 72_000,
    },
    Line {
        name: "Print proofs",
        detail: "3 rounds",
        cents: 13_500,
    },
];

fn subtotal() -> i64 {
    LINES.iter().map(|line| line.cents).sum()
}

fn tax() -> i64 {
    let share = subtotal() * TAX_PERCENT;
    (share + 50) / 100
}

fn total() -> i64 {
    subtotal() + tax()
}

fn due_now(is_half: bool, paid: i64) -> i64 {
    let left = total() - paid;
    let pays_half = is_half && paid == 0;
    if pays_half {
        return (left + 1) / 2;
    }
    left
}

fn state_label_of(paid: i64) -> &'static str {
    if paid == 0 {
        return "Due in 5 days";
    }
    if paid < total() {
        return "Half paid";
    }
    "Paid"
}

fn state_variant_of(paid: i64) -> BadgeVariant {
    if paid == 0 {
        return BadgeVariant::Warning;
    }
    if paid < total() {
        return BadgeVariant::Info;
    }
    BadgeVariant::Success
}

fn choices() -> Vec<Segment> {
    vec![
        Segment::new("full", "Pay in full"),
        Segment::new("half", "Pay half now"),
    ]
}

pub struct Payment06 {
    key: Key,
}

component!(Payment06);
ndekoui_gpui::default_new!(Payment06);

#[allow(dead_code)]
impl Payment06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Payment06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = use_signal(window, cx, || "full".to_string());
        let paid = use_signal(window, cx, || 0_i64);
        let is_paying = use_signal(window, cx, || false);
        let is_settled = paid() >= total();
        let due = due_now(choice() == "half", paid());

        use_work(window, cx, is_paying, PAY_MS, {
            let choice = choice.clone();
            let paid = paid.clone();
            move || {
                let due = due_now(choice() == "half", paid());
                *paid.write() += due;
                toast::success("Payment received", ToastOptions::new());
            }
        });

        Panel::new()
            .title("Invoice 0147")
            .hint("From Studio Marram to Fieldnote")
            .action(
                Badge::new()
                    .variant(state_variant_of(paid()))
                    .child(state_label_of(paid()))
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(LINES.iter().map(|line| {
                        div()
                            .id(line.name)
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .gap_4(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(line.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(line.detail),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)).tabular())
                                    .child(money_of_cents(line.cents)),
                            )
                    })),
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
                    .child(
                        DetailRow::new()
                            .label("Subtotal")
                            .child(money_of_cents(subtotal())),
                    )
                    .child(
                        DetailRow::new()
                            .label(format!("Tax, {TAX_PERCENT}%"))
                            .child(money_of_cents(tax())),
                    )
                    .child(
                        DetailRow::new().label("Total").child(
                            div()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .child(money_of_cents(total())),
                        ),
                    )
                    .when(paid() > 0, |parent| {
                        parent.child(
                            DetailRow::new()
                                .label("Already paid")
                                .child(money_of_cents(paid())),
                        )
                    }),
            )
            .map(|parent| {
                if is_settled {
                    return parent
                        .child(
                            Callout::new()
                                .tone(CalloutTone::Success)
                                .child("This invoice is settled. Thank you for paying on time."),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_2())
                                .child(
                                    Button::new()
                                        .look(Look::new().flex_1())
                                        .variant(ButtonVariant::Outline)
                                        .on_click(move |_| {
                                            toast::message(
                                                "The receipt would download here",
                                                ToastOptions::new(),
                                            );
                                        })
                                        .child(DownloadIcon::new())
                                        .child("Download the receipt"),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(move |_| paid.set(0))
                                        .child("Start over"),
                                ),
                        );
                }
                parent
                    .when(paid() == 0, |parent| {
                        parent.child(
                            Segments::new()
                                .look(Look::new().w_full())
                                .value(choice())
                                .segments(choices())
                                .label("How much to pay now")
                                .item_look(Look::new().flex_1())
                                .on_value_change({
                                    let is_paying = is_paying.clone();
                                    move |next: String| {
                                        if !is_paying() {
                                            choice.set(next);
                                        }
                                    }
                                }),
                        )
                    })
                    .child(
                        MorphButton::new()
                            .look(Look::new().w_full())
                            .state(morph_state_of(is_paying()))
                            .labels(MorphLabels::new(
                                format!("Pay {}", money_of_cents(due)),
                                "Paying",
                                "Paid",
                            ))
                            .idle_icon(move || LockIcon::new().into_any_element())
                            .size(ButtonSize::Lg)
                            .on_click(move |_| is_paying.set(true)),
                    )
            })
    }
}
