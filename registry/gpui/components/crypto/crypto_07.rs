use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::crypto::parts::panel::{
    Callout, CalloutTone, DetailRow, Illustrative, Outcome, Panel, morph_state_of, orb_tone_of,
    use_work,
};
use crate::components::crypto::parts::wallet::{MONEY, usd_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::token_mark::{TokenMark, TokenMarkSize};

const CONFIRM_MS: u64 = 1400;

const SENT_USD: f64 = 602.5;

const BALANCE_USD: f64 = 605.0;

fn choice_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::COLORS, 150, Curve::Default)
        .has_data("checked", |look| look.bg(theme().foreground.opacity(0.07)))
}

#[derive(Debug, PartialEq, Clone)]
struct Speed {
    id: &'static str,
    name: &'static str,
    wait: &'static str,
    fee_usd: f64,
}

static SPEEDS: [Speed; 3] = [
    Speed {
        id: "slow",
        name: "Slow",
        wait: "About 10 minutes",
        fee_usd: 0.42,
    },
    Speed {
        id: "normal",
        name: "Normal",
        wait: "About 2 minutes",
        fee_usd: 1.24,
    },
    Speed {
        id: "fast",
        name: "Fast",
        wait: "Under 20 seconds",
        fee_usd: 3.9,
    },
];

fn speed_of(id: &str) -> &'static Speed {
    let speed = SPEEDS.iter().find(|speed| speed.id == id);
    speed.unwrap_or(&SPEEDS[1])
}

fn is_short_of(id: &str) -> bool {
    let total = SENT_USD + speed_of(id).fee_usd;
    total > BALANCE_USD
}

fn missing_words_of(id: &str) -> String {
    let total = SENT_USD + speed_of(id).fee_usd;
    let missing = usd_of(total - BALANCE_USD);
    format!("You are {missing} short with this fee. Choose a slower one or send less.")
}

fn outcome_title_of(is_sent: bool) -> &'static str {
    if is_sent {
        return "Transaction sent";
    }
    "Transaction rejected"
}

fn outcome_words_of(is_sent: bool, id: &str) -> String {
    if is_sent {
        let wait = speed_of(id).wait;
        return format!(
            "The network has it. Expected time: {}.",
            wait.to_lowercase()
        );
    }
    "Nothing left your wallet and no fee was paid.".to_string()
}

pub struct Crypto07 {
    key: Key,
}

component!(Crypto07);
ndekoui_gpui::default_new!(Crypto07);

#[allow(dead_code)]
impl Crypto07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let picked = use_signal(window, cx, || "normal".to_string());
        let is_confirming = use_signal(window, cx, || false);
        let outcome = use_signal(window, cx, || None::<bool>);
        let id = picked();
        let is_short = is_short_of(&id);
        let total = SENT_USD + speed_of(&id).fee_usd;

        use_work(window, cx, is_confirming, CONFIRM_MS, {
            let outcome = outcome.clone();
            move || outcome.set(Some(true))
        });

        let reopen = {
            let outcome = outcome.clone();
            move |_| outcome.set(None)
        };

        if let Some(is_sent) = outcome() {
            let title = outcome_title_of(is_sent);
            let text = outcome_words_of(is_sent, &id);
            return Panel::new()
                .title("Review the transaction")
                .child(
                    Outcome::new(orb_tone_of(is_sent))
                        .title(title)
                        .text(text)
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(reopen)
                                .child("Back to the review"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Review the transaction")
            .hint("Check who gets what before you approve.")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        TokenMark::new()
                            .seed("TRN")
                            .badge("tarnway")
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
                                    .child("12.5 TRN"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_size(px(13.0)),
                                    )
                                    .child("to Ines Varga, on Tarnway"),
                            ),
                    ),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().flex_col().gap_1p5())
                    .aria_label("Network fee")
                    .value(id.clone())
                    .disabled(is_confirming())
                    .on_value_change(move |next: String| picked.set(next))
                    .children(SPEEDS.iter().map(|speed| {
                        html::label()
                            .key(speed.id)
                            .look(choice_look())
                            .child(RadioGroupItem::new().value(speed.id))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(speed.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(speed.wait),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)).tabular())
                                    .child(usd_of(speed.fee_usd)),
                            )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(DetailRow::new().label("Amount").child(usd_of(SENT_USD)))
                    .child(
                        DetailRow::new()
                            .label("Network fee")
                            .child(usd_of(speed_of(&id).fee_usd)),
                    )
                    .child(
                        DetailRow::new().label("Total").child(
                            MotionNumber::new()
                                .look(Look::new().font_weight(FontWeight::MEDIUM))
                                .value(total)
                                .format(MONEY),
                        ),
                    ),
            )
            .child(
                Fold::new().open(is_short).child(
                    Callout::new()
                        .tone(CalloutTone::Danger)
                        .child(missing_words_of(&id)),
                ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Lg)
                            .disabled(is_confirming())
                            .on_click(move |_| outcome.set(Some(false)))
                            .child("Reject"),
                    )
                    .child(
                        MorphButton::new()
                            .look(Look::new().flex_1())
                            .state(morph_state_of(is_confirming()))
                            .labels(MorphLabels::new(
                                "Approve and send",
                                "Approving",
                                "Approved",
                            ))
                            .size(ButtonSize::Lg)
                            .disabled(is_short)
                            .on_click(move |_| is_confirming.set(true)),
                    ),
            )
            .child(
                Illustrative::new()
                    .text("Illustrative prices. An approved transfer cannot be undone."),
            )
            .into_any_element()
    }
}
