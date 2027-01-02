use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{ArrowUpRightIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::parts::collapse::row_collapse_of;

fn notice_look() -> Look {
    Look::new()
        .bg(theme().card)
        .using(|look, vars| {
            look.ring(
                theme().hairline,
                mix(vars.color("tone"), theme().border, 0.28),
            )
        })
        .relative()
        .flex()
        .items_start()
        .gap_3()
        .overflow_hidden()
        .rounded(theme().radius_2xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn glow_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .inset_0()
        .z(-10)
        .using(|look, vars| {
            look.radial(RadialGradient {
                center: (0.0, 0.0),
                radius: (1.2, 1.4),
                stops: vec![
                    (vars.color("tone").opacity(0.11), 0.0),
                    (vars.color("tone").opacity(0.0), 0.55),
                ],
            })
        })
}

#[derive(Clone, Copy, PartialEq)]
struct ToneCard {
    id: &'static str,
    tone: StatusOrbTone,
    color: &'static str,
    title: &'static str,
    description: &'static str,
    action: &'static str,
}

const CARDS: [ToneCard; 3] = [
    ToneCard {
        id: "paid",
        tone: StatusOrbTone::Success,
        color: "var(--success)",
        title: "Invoice 2041 is paid",
        description: "Fernhall Studio settled the March invoice. The receipt is in Billing.",
        action: "View receipt",
    },
    ToneCard {
        id: "sync",
        tone: StatusOrbTone::Error,
        color: "var(--destructive)",
        title: "Calendar sync stopped",
        description: "The connection to your work calendar expired. Plans after Friday are not imported.",
        action: "Reconnect calendar",
    },
    ToneCard {
        id: "sign-in",
        tone: StatusOrbTone::Info,
        color: "var(--info)",
        title: "New sign-in on a laptop",
        description: "Someone signed in from Lisbon at 08:12. If it was not you, end that session.",
        action: "Review sessions",
    },
];

fn key_of(card: &ToneCard) -> &'static str {
    card.id
}

struct ToneNotice {
    key: Key,
    card: ToneCard,
    on_dismiss: EventHandler<&'static str>,
}

component!(ToneNotice);

impl ToneNotice {
    #[track_caller]
    pub fn new(card: ToneCard) -> Self {
        Self {
            key: Key::here(),
            card,
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&'static str) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for ToneNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            card, on_dismiss, ..
        } = self;

        let tone_style = Look::new().var("tone", css_color(card.color));
        let dismiss_label = format!("Dismiss: {}", card.title);
        let card_id = card.id;
        let dismiss = move |_| on_dismiss.call(card_id);
        div()
            .look(cn([tone_style, notice_look()]))
            .role(Role::Status)
            .child(div().look(glow_look()).data("aria-hidden", true))
            .child(StatusOrb::new().tone(card.tone))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_col()
                            .gap_2()
                            .pt_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .text_size(px(13.0))
                                    .line_height(rems(1.25)),
                            )
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child(card.title),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_color(theme().muted_foreground))
                                    .child(card.description),
                            ),
                    )
                    .child(
                        div().look(Look::new().flex().h_6().items_center()).child(
                            Button::new()
                                .look(Look::new().h_auto().px_0().text_size(px(13.0)))
                                .variant(ButtonVariant::Link)
                                .size(ButtonSize::Sm)
                                .child(card.action)
                                .child(ArrowUpRightIcon::new()),
                        ),
                    ),
            )
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mr_neg_1p5()
                            .mt_neg_1p5(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(dismiss_label)
                    .on_click(dismiss)
                    .child(XIcon::new()),
            )
    }
}

struct CardRow {
    key: Key,
    card: ToneCard,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_dismiss: EventHandler<&'static str>,
}

component!(CardRow);

impl CardRow {
    #[track_caller]
    pub fn new(card: ToneCard, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            card,
            presence,
            motion,
            on_dismiss: Callback::new(|_| {}),
        }
    }

    pub fn on_dismiss(mut self, on_dismiss: impl Fn(&'static str) + 'static) -> Self {
        self.on_dismiss = Callback::new(on_dismiss);
        self
    }
}

impl RenderOnce for CardRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            card,
            presence,
            motion,
            on_dismiss,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().px_1().pt_1().pb_2())
                    .child(ToneNotice::new(card).on_dismiss(move |event| on_dismiss.call(event))),
            )
            .carried(presence)
    }
}

pub struct Notification29 {
    key: Key,
}

component!(Notification29);
ndekoui_gpui::default_new!(Notification29);

#[allow(dead_code)]
impl Notification29 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notification29 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let cards = use_signal(window, cx, || CARDS.to_vec());
        let is_empty = cards.read().is_empty();
        let collapse = row_collapse_of(should_reduce_motion());
        let dismiss = {
            let cards = cards.clone();
            move |card_id: &'static str| cards.write().retain(|card| card.id != card_id)
        };
        let restore = {
            let cards = cards.clone();
            move |_| cards.set(CARDS.to_vec())
        };
        let list = use_presence_list(window, cx, &cards.read(), key_of, PresenceMode::Sync);
        let rows = list.rows();
        let empty = use_presence(window, cx, is_empty, collapse);
        div()
            .look(
                Look::new()
                    .mx_neg_1()
                    .mt_neg_1()
                    .mb_neg_2()
                    .flex()
                    .w_full()
                    .max_w(rems(26.0))
                    .flex_col(),
            )
            .children(rows.into_iter().map(|row| {
                CardRow::new(row.item, row.presence, collapse)
                    .key(row.key)
                    .on_dismiss(dismiss)
            }))
            .when(empty.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), empty.look()]))
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_3()
                                        .px_1()
                                        .pt_6()
                                        .pb_8()
                                        .text_center(),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("Every notice is cleared"),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Outline)
                                        .on_click(restore)
                                        .child(RotateCcwIcon::new())
                                        .child("Show them again"),
                                ),
                        )
                        .carried(empty),
                )
            })
    }
}
