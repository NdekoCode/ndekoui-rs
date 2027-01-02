use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, FileTextIcon, SignatureIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dialog::{
    Dialog, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle,
};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke};

use super::parts::ink::{card_look, enter_look, is_signed};

const SEND_MS: u64 = 1000;

fn sign_here_look() -> Look {
    Look::new()
        .border_color(theme().primary.opacity(0.5))
        .text_color(theme().primary_ink)
        .flex()
        .h_20()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .gap_2()
        .rounded(theme().radius_md)
        .border_1()
        .border_dashed()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().primary.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .active(|look| look.scale(0.99))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
        .svg_look(|look| look.size_4())
}

fn signed_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.3))
        .flex()
        .h_20()
        .w_full()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .border_b_1()
        .p_1()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .disabled(|look| look.pointer_events_none())
}

const CLAUSES: [(&str, &str); 3] = [
    (
        "The room",
        "Harbour Hall lends its ground floor to the workshop from 9:00 to 17:00 on Saturday 20 February.",
    ),
    (
        "The deposit",
        "A deposit of 120 is paid with the booking and returned within ten days, less any repair.",
    ),
    (
        "Leaving the room",
        "Tables go back to the store room. The last person out closes the shutters and returns the key.",
    ),
];

fn labels() -> MorphLabels {
    MorphLabels::new("Finish and send", "Sending", "Sent")
}

fn badge_of(is_signed: bool, state: MorphState) -> (BadgeVariant, &'static str) {
    if state == MorphState::Done {
        return (BadgeVariant::Success, "Signed by both");
    }
    if is_signed {
        return (BadgeVariant::Info, "Ready to send");
    }
    (BadgeVariant::Warning, "Waiting for you")
}

pub struct Signature03 {
    key: Key,
}

component!(Signature03);
ndekoui_gpui::default_new!(Signature03);

#[allow(dead_code)]
impl Signature03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Signature03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, Vec::<Stroke>::new);
        let signature = use_signal(window, cx, Vec::<Stroke>::new);
        let state = use_signal(window, cx, || MorphState::Idle);
        let has_signature = !signature.read().is_empty();
        let is_settled = state() != MorphState::Idle;
        let (badge_variant, badge_text) = badge_of(has_signature, state());

        use_cleanup_effect(window, cx, {
            let state = state.clone();
            move || {
                if state() != MorphState::Busy {
                    return;
                }
                let timer = start_timeout(
                    {
                        let state = state.clone();
                        move || state.set(MorphState::Done)
                    },
                    SEND_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let open = {
            let draft = draft.clone();
            let is_open = is_open.clone();
            let signature = signature.clone();
            move || {
                let current = signature.peek().clone();
                draft.set(current);
                is_open.set(true);
            }
        };
        let place = {
            let draft = draft.clone();
            let is_open = is_open.clone();
            let signature = signature.clone();
            move |_| {
                let drawn = draft.peek().clone();
                signature.set(drawn);
                is_open.set(false);
            }
        };
        let restart = {
            let signature = signature.clone();
            let state = state.clone();
            move |_| {
                signature.set(Vec::new());
                state.set(MorphState::Idle);
            }
        };
        div()
            .child(
                div()
                    .look(
                        cn([
                            card_look(),
                            Look::new().w_full().min_w_0().max_w(rems(32.0)).p_1p5(),
                        ]),
                    )
                    .role(Role::Region)
                    .aria_label("Room agreement")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .px_3()
                                    .pt_2()
                                    .pb_3(),
                            )
                            .child(
                                FileTextIcon::new()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).size_4(),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Room agreement, Harbour Hall"),
                            )
                            .child(Badge::new().variant(badge_variant).child(badge_text)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().background)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .flex_col()
                                    .gap_4()
                                    .rounded(theme().radius_lg)
                                    .px_6()
                                    .py_7(),
                            )
                            .children(
                                CLAUSES
                                    .into_iter()
                                    .enumerate()
                                    .map(|(index, (title, text))| {
                                        div()
                                            .id(title)
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .gap_3()
                                                    .text_size(px(13.0))
                                                    .line_height(rems(1.5)),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .w_4()
                                                            .tabular(),
                                                    )
                                                    .child(format!("{}.", index + 1)),
                                            )
                                            .child(
                                                html::inline()
                                                    .child(
                                                        div()
                                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                            .child(format!("{title}. ")),
                                                    )
                                                    .child(text),
                                            )
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .gap_6()
                                            .pt_4()
                                            .sm(|look| look.grid_cols(2)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .border_color(theme().foreground.opacity(0.3))
                                                            .flex()
                                                            .h_20()
                                                            .items_end()
                                                            .border_b_1()
                                                            .pb_2(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                cn([
                                                                    Look::new()
                                                                        .truncate()
                                                                        .text_2xl()
                                                                        .line_height(relative(1.625)),
                                                                    Look::new().font_family("Snell Roundhand"),
                                                                ]),
                                                            )
                                                            .child("Oskar Lindqvist"),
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
                                                    .child("Oskar Lindqvist, for the hall"),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1p5())
                                            .map(|parent| {
                                                if has_signature {
                                                    return parent
                                                        .child(
                                                            html::button()
                                                                .look(signed_look())
                                                                .aria_label("Change your signature")
                                                                .disabled(is_settled)
                                                                .on_click(move |_| open())
                                                                .child(
                                                                    SignatureInk::new()
                                                                        .look(Look::new().h_full().w_auto())
                                                                        .strokes(signature()),
                                                                ),
                                                        );
                                                }
                                                parent
                                                    .child(
                                                        html::button()
                                                            .look(sign_here_look())
                                                            .on_click(move |_| open())
                                                            .child(SignatureIcon::new())
                                                            .child("Sign here"),
                                                    )
                                            })
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child("Tomasa Reyes, for the workshop"),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h(rems(3.5))
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_2()
                                    .px_3()
                                    .pt_3()
                                    .pb_1p5(),
                            )
                            .map(|parent| {
                                if state() == MorphState::Done {
                                    return parent
                                        .child(
                                            div()
                                                .look(
                                                    cn([
                                                        enter_look(),
                                                        Look::new()
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_size(px(13.0)),
                                                    ]),
                                                )
                                                .role(Role::Status)
                                                .child(
                                                    CheckIcon::new()
                                                        .look(
                                                            Look::new().text_color(theme().success_foreground).size_4(),
                                                        ),
                                                )
                                                .child("Both sides have a copy."),
                                        )
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::Sm)
                                                .on_click(restart)
                                                .child("Start again"),
                                        );
                                }
                                parent
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Fictional agreement"),
                                    )
                                    .child(
                                        MorphButton::new()
                                            .state(state())
                                            .labels(labels())
                                            .disabled(!has_signature)
                                            .on_click(move |_| {
                                                if !is_settled {
                                                    state.set(MorphState::Busy);
                                                }
                                            }),
                                    )
                            }),
                    ),
            )
            .child(
                Dialog::new()
                    .open(is_open())
                    .on_open_change({
                        let is_open = is_open.clone();
                        move |next| is_open.set(next)
                    })
                    .child(
                        DialogContent::new()
                            .look(Look::new().sm(|look| look.max_w(rems(28.0))))
                            .child(
                                DialogHeader::new()
                                    .child(DialogTitle::new().child("Sign as Tomasa Reyes"))
                                    .child(
                                        DialogDescription::new()
                                            .child(
                                                "Use a finger, a pen or the mouse. You can change it until you send.",
                                            ),
                                    ),
                            )
                            .child(
                                SignaturePad::new()
                                    .strokes(draft())
                                    .on_strokes_change({
                                        let draft = draft.clone();
                                        move |next| draft.set(next)
                                    }),
                            )
                            .child(
                                DialogFooter::new()
                                    .child(
                                        Button::new()
                                            .variant(ButtonVariant::Outline)
                                            .on_click(move |_| is_open.set(false))
                                            .child("Cancel"),
                                    )
                                    .child(
                                        Button::new()
                                            .disabled(!is_signed(&draft.read()))
                                            .on_click(place)
                                            .child("Place signature"),
                                    ),
                            ),
                    ),
            )
            .into_any_element()
    }
}
