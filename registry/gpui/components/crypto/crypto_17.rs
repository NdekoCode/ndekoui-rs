use gpui::Role;
use ndekoui_gpui::icons::SignatureIcon;
use ndekoui_gpui::prelude::*;

use crate::components::crypto::parts::panel::{
    DetailRow, Outcome, Panel, morph_state_of, use_work,
};
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels};
use crate::components::ui::status_orb::StatusOrbTone;
use crate::components::ui::token_mark::TokenMark;

const SEND_MS: u64 = 1400;

const NEEDED: usize = 3;

const YOU: usize = 0;

#[derive(Clone)]
struct Signer {
    name: &'static str,
    role: &'static str,
    vote: Option<bool>,
}

static SIGNERS: [Signer; 5] = [
    Signer {
        name: "You",
        role: "Treasurer",
        vote: None,
    },
    Signer {
        name: "Ines Varga",
        role: "Founder",
        vote: Some(true),
    },
    Signer {
        name: "Tomas Lindqvist",
        role: "Operations",
        vote: Some(true),
    },
    Signer {
        name: "Mara Oduya",
        role: "Legal",
        vote: Some(false),
    },
    Signer {
        name: "Jun Aldana",
        role: "Engineering",
        vote: Some(false),
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Waiting,
    Ready,
    Refused,
}

fn vote_of(index: usize, mine: Option<bool>) -> Option<bool> {
    if index == YOU {
        return mine;
    }
    SIGNERS[index].vote
}

fn votes_for(choice: bool, mine: Option<bool>) -> usize {
    (0..SIGNERS.len())
        .filter(|index| vote_of(*index, mine) == Some(choice))
        .count()
}

fn verdict_of(mine: Option<bool>) -> Verdict {
    if votes_for(true, mine) >= NEEDED {
        return Verdict::Ready;
    }
    let most_refusals = SIGNERS.len() - NEEDED;
    if votes_for(false, mine) > most_refusals {
        return Verdict::Refused;
    }
    Verdict::Waiting
}

fn verdict_words_of(mine: Option<bool>) -> String {
    let approvals = votes_for(true, mine);
    match verdict_of(mine) {
        Verdict::Ready => "Enough approvals. Anyone of the group can send it.".to_string(),
        Verdict::Refused => "Too many refusals. This payment is closed.".to_string(),
        Verdict::Waiting => {
            let missing = NEEDED.saturating_sub(approvals);
            let more = count_of(missing, "more approval", None);
            format!("{more} needed before it can go out.")
        }
    }
}

fn vote_label_of(vote: Option<bool>) -> &'static str {
    match vote {
        Some(true) => "Approved",
        Some(false) => "Refused",
        None => "Waiting",
    }
}

fn vote_variant_of(vote: Option<bool>) -> BadgeVariant {
    match vote {
        Some(true) => BadgeVariant::Success,
        Some(false) => BadgeVariant::Destructive,
        None => BadgeVariant::Secondary,
    }
}

fn tick_look_of(is_filled: bool) -> Look {
    if is_filled {
        return Look::new()
            .bg(theme().success)
            .h_1p5()
            .flex_1()
            .rounded_full()
            .transition(Moves::COLORS, 200, Curve::Default);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.1))
        .h_1p5()
        .flex_1()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

pub struct Crypto17 {
    key: Key,
}

component!(Crypto17);
ndekoui_gpui::default_new!(Crypto17);

#[allow(dead_code)]
impl Crypto17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Crypto17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mine = use_signal(window, cx, || None::<bool>);
        let is_sending = use_signal(window, cx, || false);
        let is_sent = use_signal(window, cx, || false);
        let vote = mine();
        let approvals = votes_for(true, vote);
        let is_ready = verdict_of(vote) == Verdict::Ready;
        let words = verdict_words_of(vote);

        use_work(window, cx, is_sending, SEND_MS, {
            let is_sent = is_sent.clone();
            move || is_sent.set(true)
        });

        let restart = {
            let is_sent = is_sent.clone();
            let mine = mine.clone();
            move |_| {
                mine.set(None);
                is_sent.set(false);
            }
        };

        if is_sent() {
            return Panel::new()
                .title("Payment 118")
                .child(
                    Outcome::new(StatusOrbTone::Success)
                        .title("The payment is on its way")
                        .text(format!(
                            "420 OXD to Studio rent, approved by {approvals} people."
                        ))
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .on_click(restart)
                                .child("Open the request again"),
                        ),
                )
                .into_any_element();
        }

        Panel::new()
            .title("Payment 118")
            .hint("Asked by Ines Varga this morning")
            .action(
                TokenMark::new()
                    .seed("OXD")
                    .badge("tarnway")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(DetailRow::new().label("Amount").child("420 OXD"))
                    .child(DetailRow::new().label("To").child("Studio rent"))
                    .child(DetailRow::new().label("Reason").child("January rent")),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_baseline()
                                    .justify_between()
                                    .text_size(px(13.0)),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("Approvals"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(format!("{approvals} of {NEEDED}")),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_1())
                            .data("aria-hidden", true)
                            .children((0..NEEDED).map(|place| {
                                div().id(place).look(tick_look_of(place < approvals))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(words),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .role(Role::List)
                    .children(SIGNERS.iter().enumerate().map(|(index, signer)| {
                        div()
                            .id(signer.name)
                            .look(Look::new().flex().items_center().gap_3())
                            .child(Avatar::new().look(Look::new().size_7()).seed(signer.name))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(signer.name),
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
                                            .child(signer.role),
                                    ),
                            )
                            .child(
                                Badge::new()
                                    .variant(vote_variant_of(vote_of(index, vote)))
                                    .child(vote_label_of(vote_of(index, vote))),
                            )
                    })),
            )
            .map(|parent| {
                if vote.is_none() {
                    return parent.child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .child(
                                Button::new()
                                    .look(Look::new().flex_1())
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Lg)
                                    .on_click({
                                        let mine = mine.clone();
                                        move |_| mine.set(Some(false))
                                    })
                                    .child("Refuse"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().flex_1())
                                    .size(ButtonSize::Lg)
                                    .on_click(move |_| mine.set(Some(true)))
                                    .child(SignatureIcon::new())
                                    .child("Approve"),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(Look::new().flex().gap_2())
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Lg)
                                .disabled(is_sending())
                                .on_click(move |_| mine.set(None))
                                .child("Change my vote"),
                        )
                        .child(
                            MorphButton::new()
                                .look(Look::new().flex_1())
                                .state(morph_state_of(is_sending()))
                                .labels(MorphLabels::new("Send 420 OXD", "Sending", "Sent"))
                                .size(ButtonSize::Lg)
                                .disabled(!is_ready)
                                .on_click(move |_| is_sending.set(true)),
                        ),
                )
            })
            .into_any_element()
    }
}
