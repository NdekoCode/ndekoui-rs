use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronRightIcon, ShieldAlertIcon, ShieldBanIcon};
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{DetailRow, Outcome, Panel, orb_tone_of};
use crate::components::crypto::parts::wallet::{token_of, usd_of, value_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

const SITE: &str = "claim.pinecone-market.example";

const RAW: &str =
    "approve(spender: trn17be1…q940c9, amount: unlimited)\nvalid until: never\nnetwork: tarnway";

#[derive(Clone)]
struct Finding {
    title: &'static str,
    text: &'static str,
}

const FINDINGS: [Finding; 3] = [
    Finding {
        title: "It can take all your TRN",
        text: "The request has no limit and no end date.",
    },
    Finding {
        title: "The site is 2 days old",
        text: "It copies the name of an app you already use.",
    },
    Finding {
        title: "The receiver is unknown",
        text: "None of your past transactions went there.",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Choice {
    Open,
    Rejected,
    Signed,
}

fn choice_title_of(choice: Choice) -> &'static str {
    match choice {
        Choice::Signed => "The request is signed",
        _ => "The request is rejected",
    }
}

fn choice_words_of(choice: Choice) -> &'static str {
    match choice {
        Choice::Signed => {
            "This app can now move your TRN. Revoke the permission as soon as you can."
        }
        _ => "Nothing was signed. The site is blocked on this device.",
    }
}

pub struct Crypto20 {
    key: Key,
}

component!(Crypto20);
ndekoui_gpui::default_new!(Crypto20);

#[allow(dead_code)]
impl Crypto20 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto20 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let choice = use_signal(window, cx, || Choice::Open);
        let accepts = use_signal(window, cx, || false);
        let shows_raw = use_signal(window, cx, || false);
        let check_id = use_id(window, cx);
        let current = choice();
        let is_signed = current == Choice::Signed;
        let at_risk = usd_of(value_of(token_of("TRN")));

        let reopen = {
            let accepts = accepts.clone();
            let choice = choice.clone();
            move |_| {
                accepts.set(false);
                choice.set(Choice::Open);
            }
        };

        if current != Choice::Open {
            return Panel::new()
                .title("Signature request")
                .child(
                    Outcome::new(orb_tone_of(!is_signed))
                        .title(choice_title_of(current))
                        .text(choice_words_of(current))
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(reopen)
                                .child("Look at the request again"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Signature request")
            .hint(SITE)
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().destructive.opacity(0.1))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_4(),
                    )
                    .role(Role::Alert)
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().destructive_ink)
                                    .flex()
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(
                                ShieldAlertIcon::new().look(Look::new().size_5().flex_shrink_0()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child("This request looks like a theft"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2p5())
                            .role(Role::List)
                            .children(FINDINGS.into_iter().map(|finding| {
                                div()
                                    .id(finding.title)
                                    .look(Look::new().flex().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(finding.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(finding.text),
                                    )
                            })),
                    ),
            )
            .child(
                DetailRow::new()
                    .label("You could lose")
                    .child(format!("{at_risk}, illustrative")),
            )
            .child(
                div()
                    .child(
                        html::button()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .cursor_pointer()
                                    .items_center()
                                    .gap_1p5()
                                    .rounded(theme().radius_sm)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .transition(Moves::COLORS, 150, Curve::Default)
                                    .hover(|look| look.text_color(theme().foreground))
                                    .focus_visible(|look| {
                                        look.ring(px(3.0), theme().ring.opacity(0.25))
                                    }),
                            )
                            .aria_expanded(shows_raw())
                            .on_click({
                                let shows_raw = shows_raw.clone();
                                move |_| shows_raw.toggle()
                            })
                            .child(
                                ChevronRightIcon::new().look(
                                    Look::new()
                                        .size_3p5()
                                        .transition(Moves::MOVE, 150, Curve::Default)
                                        .in_data("aria-expanded", |look| look.rotate(90.0)),
                                ),
                            )
                            .child("What the site asked, word for word"),
                    )
                    .child(
                        Fold::new().open(shows_raw()).child(
                            div()
                                .look(cn([
                                    Look::new().font_family(MONO),
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.04))
                                        .mt_2()
                                        .rounded(theme().radius_lg)
                                        .p_3()
                                        .font_family(MONO)
                                        .text_xs()
                                        .line_height(rems(1.0))
                                        .whitespace_normal(),
                                ]))
                                .child(RAW),
                        ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .size(ButtonSize::Lg)
                    .on_click({
                        let choice = choice.clone();
                        move |_| choice.set(Choice::Rejected)
                    })
                    .child(ShieldBanIcon::new())
                    .child("Reject and block the site"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_2p5())
                            .child(
                                Checkbox::new()
                                    .look(Look::new().mt_0p5())
                                    .id(check_id.clone())
                                    .checked(accepts())
                                    .on_checked_change({
                                        let accepts = accepts.clone();
                                        move |next: bool| accepts.set(next)
                                    }),
                            )
                            .child(
                                Label::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .line_height(relative(1.375))
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .r#for(check_id)
                                    .child(
                                        "I know this app and accept that it can take all my TRN.",
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().w_full())
                            .variant(ButtonVariant::Destructive)
                            .disabled(!accepts())
                            .on_click(move |_| choice.set(Choice::Signed))
                            .child("Sign anyway"),
                    ),
            )
            .into_any_element()
    }
}
