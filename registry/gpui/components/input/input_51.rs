use gpui::Role;
use ndekoui_gpui::icons::CreditCardIcon;
use ndekoui_gpui::input::Input as InputPrimitive;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::payment_card::{CARD_IMAGE_VIEW_BOX, CardType};
use ndekoui_gpui::payment_inputs::use_payment_inputs;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::label::label_recipe;

fn card_group_layout_look() -> Look {
    Look::new().flex().flex_col().overflow_hidden()
}

fn card_group_focus_look() -> Look {
    Look::new()
        .focus_within(|look| {
            look.border_color(theme().foreground.opacity(0.3))
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .dark(|look| look.focus_within(|look| look.border_color(theme().foreground.opacity(0.25))))
}

fn bare_input_look() -> Look {
    Look::new()
        .h_8()
        .w_full()
        .min_w_0()
        .bg(transparent_black())
        .px_2p5()
        .tabular()
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
}

fn hairline_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.12))
        .flex_shrink_0()
        .dark(|look| look.bg(theme().foreground.opacity(0.15)))
}

fn card_mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .right_0()
        .flex()
        .w_8()
        .items_center()
        .justify_center()
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn card_key_of(card_type: Option<CardType>) -> &'static str {
    let Some(card) = card_type else {
        return "unknown";
    };
    card.display_name()
}

pub struct Input51 {
    key: Key,
}

component!(Input51);
ndekoui_gpui::default_new!(Input51);

#[allow(dead_code)]
impl Input51 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input51 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = use_id(window, cx);
        let number_id = format!("{id}-number");
        let expiry_id = format!("{id}-expiry");
        let cvc_id = format!("{id}-cvc");
        let payment = use_payment_inputs(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let card_type = payment.card_type();
        let swap = use_swap(window, cx, &card_type, |card: &Option<CardType>| {
            card_key_of(*card)
        });
        let swap_rows = swap.rows();
        let number_attributes = payment.card_number_attributes(&number_id);
        let expiry_attributes = payment.expiry_date_attributes(&expiry_id);
        let cvc_attributes = payment.cvc_attributes(&cvc_id);
        let legend_look = cn([label_recipe(), Look::new().mb_1p5()]);
        let group_look = cn([
            control_recipe(),
            card_group_layout_look(),
            card_group_focus_look(),
        ]);
        let number_look = cn([bare_input_look(), Look::new().pr_8()]);
        let row_rule_look = cn([hairline_look(), Look::new().h(theme().hairline)]);
        let column_rule_look = cn([hairline_look(), Look::new().w(theme().hairline)]);
        div()
            .look(Look::new().w_full().max_w_80())
            .role(Role::Group)
            .child(div().look(legend_look).child("Card details"))
            .child(
                div()
                    .look(group_look)
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                InputPrimitive::new()
                                    .look(number_look)
                                    .id(number_id)
                                    .when_some(payment.card_number(), |parent, value| {
                                        parent.value(value)
                                    })
                                    .on_input({
                                        let payment = payment.clone();
                                        move |event| payment.change_card_number(event)
                                    })
                                    .placeholder(payment.card_number_placeholder())
                                    .attributes(number_attributes),
                            )
                            .child(div().look(card_mark_look()).children(
                                swap_rows.into_iter().map(|row| {
                                    SwapRow::new(row.presence, swap_variants)
                                        .key(row.key)
                                        .when_some(row.item, |parent, card| parent.card(card))
                                }),
                            )),
                    )
                    .child(div().look(row_rule_look).data("aria-hidden", true))
                    .child(
                        div()
                            .look(Look::new().flex())
                            .child(
                                InputPrimitive::new()
                                    .look(bare_input_look())
                                    .id(expiry_id)
                                    .when_some(payment.expiry_date(), |parent, value| {
                                        parent.value(value)
                                    })
                                    .on_input({
                                        let payment = payment.clone();
                                        move |event| payment.change_expiry_date(event)
                                    })
                                    .on_key_down({
                                        let payment = payment.clone();
                                        move |event| payment.leave_expiry_date(event)
                                    })
                                    .placeholder(payment.expiry_date_placeholder())
                                    .attributes(expiry_attributes),
                            )
                            .child(div().look(column_rule_look).data("aria-hidden", true))
                            .child(
                                InputPrimitive::new()
                                    .look(bare_input_look())
                                    .id(cvc_id)
                                    .when_some(payment.cvc(), |parent, value| parent.value(value))
                                    .on_input({
                                        let payment = payment.clone();
                                        move |event| payment.change_cvc(event)
                                    })
                                    .on_key_down(move |event| payment.leave_cvc(event))
                                    .placeholder(payment.cvc_placeholder())
                                    .attributes(cvc_attributes),
                            ),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    card: Option<CardType>,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            card: None,
            presence,
            motion,
        }
    }

    pub fn card(mut self, card: CardType) -> Self {
        self.card = Some(card);
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            card,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .when_some(card, |parent, card| {
                parent.child(
                    div()
                        .look(cn([
                            Look::new().h(px(13.0)).w(px(20.0)),
                            Look::new().overflow_hidden().rounded(px(3.0)),
                        ]))
                        .aria_label(card.display_name())
                        .child(paint::markup(CARD_IMAGE_VIEW_BOX, card.image())),
                )
            })
            .when(card.is_none(), |parent| {
                parent.child(CreditCardIcon::new().look(Look::new().size_4()))
            })
            .carried(presence)
    }
}
