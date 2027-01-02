use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::input::Input;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad, Stroke};

use super::parts::ink::{card_look, enter_look, is_signed};

fn hand_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().border)
        .flex()
        .h_16()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .px_4()
        .text_3xl()
        .line_height(rems(2.25))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.02)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .when_data("aria-pressed", |look| look.ring(px(2.0), theme().primary))
}

#[derive(Clone)]
struct Hand {
    name: &'static str,
    style: fn() -> Look,
}

static HANDS: [Hand; 3] = [
    Hand {
        name: "Round",
        style: || Look::new().font_family("Snell Roundhand"),
    },
    Hand {
        name: "Quick",
        style: || Look::new().font_family("Bradley Hand").italic(),
    },
    Hand {
        name: "Classic",
        style: || Look::new().font_family("Savoye LET").italic(),
    },
];

fn way_segments() -> Vec<Segment> {
    vec![
        Segment::new("type", "Type it"),
        Segment::new("draw", "Draw it"),
    ]
}

fn shown_name_of(name: &str) -> String {
    let typed = name.trim();
    if typed.is_empty() {
        return "Your name".to_string();
    }
    typed.to_string()
}

pub struct Signature02 {
    key: Key,
}

component!(Signature02);
ndekoui_gpui::default_new!(Signature02);

#[allow(dead_code)]
impl Signature02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Signature02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let way = use_signal(window, cx, || "type".to_string());
        let name = use_signal(window, cx, || "Saoirse Byrne".to_string());
        let hand = use_signal(window, cx, || 0_usize);
        let strokes = use_signal(window, cx, Vec::<Stroke>::new);
        let has_agreed = use_signal(window, cx, || false);
        let is_adopted = use_signal(window, cx, || false);
        let is_typed = way() == "type";
        let has_name = !name.read().trim().is_empty();
        let is_ready = match is_typed {
            true => has_name,
            false => is_signed(&strokes.read()),
        };
        let can_adopt = is_ready && has_agreed();
        let shown = shown_name_of(&name.read());
        if is_adopted() {
            return div()
                .look(cn([
                    card_look(),
                    enter_look(),
                    Look::new()
                        .flex()
                        .w_full()
                        .min_w_0()
                        .max_w(rems(28.0))
                        .flex_col()
                        .gap_4()
                        .p_5(),
                ]))
                .role(Role::Region)
                .aria_label("Adopted signature")
                .child(
                    div()
                        .look(
                            Look::new()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_sm()
                                .line_height(rems(1.25))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .role(Role::Status)
                        .child(
                            CheckIcon::new()
                                .look(Look::new().text_color(theme().success_foreground).size_4()),
                        )
                        .child("This is now your signature"),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .border_color(theme().foreground.opacity(0.2))
                                .flex()
                                .h(rems(7.0))
                                .items_end()
                                .justify_center()
                                .overflow_hidden()
                                .border_b_1()
                                .pb_2(),
                        )
                        .map(|parent| {
                            if is_typed {
                                return parent.child(
                                    div()
                                        .look(cn([
                                            Look::new()
                                                .truncate()
                                                .text_size(rems(2.25))
                                                .line_height(relative(1.625)),
                                            (HANDS[hand()].style)(),
                                        ]))
                                        .child(shown),
                                );
                            }
                            parent.child(
                                SignatureInk::new()
                                    .look(Look::new().h_full().w_auto())
                                    .strokes(strokes()),
                            )
                        }),
                )
                .child(
                    Button::new()
                        .look(Look::new().self_end())
                        .variant(ButtonVariant::Outline)
                        .on_click(move |_| is_adopted.set(false))
                        .child("Make another"),
                )
                .into_any_element();
        }
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .min_w_0()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_4()
                    .p_5(),
            ]))
            .role(Role::Region)
            .aria_label("Make a signature")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Make a signature"),
                    )
                    .child(
                        Segments::new()
                            .label("Way to sign")
                            .value(way())
                            .segments(way_segments())
                            .on_value_change(move |next| way.set(next)),
                    ),
            )
            .map(|parent| {
                if is_typed {
                    return parent.child(
                        div()
                            .look(cn([
                                enter_look(),
                                Look::new().flex().min_h_64().flex_col().gap_3(),
                            ]))
                            .child(
                                Input::new()
                                    .aria_label("Full name")
                                    .placeholder("Full name")
                                    .value(name())
                                    .on_value_change(move |next: String| name.set(next)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_2())
                                    .role(Role::Group)
                                    .aria_label("Handwriting")
                                    .children(HANDS.iter().enumerate().map(|(index, choice)| {
                                        html::button()
                                            .key(choice.name)
                                            .look(cn([hand_look(), (choice.style)()]))
                                            .aria_pressed(index == hand())
                                            .aria_label(format!("{} handwriting", choice.name))
                                            .on_click({
                                                let hand = hand.clone();
                                                move |_| hand.set(index)
                                            })
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .line_height(relative(1.625)),
                                                    )
                                                    .child(shown.clone()),
                                            )
                                    })),
                            ),
                    );
                }
                parent.child(
                    div()
                        .look(cn([
                            enter_look(),
                            Look::new().flex().min_h_64().flex_col().justify_center(),
                        ]))
                        .child(
                            SignaturePad::new()
                                .strokes(strokes())
                                .on_strokes_change(move |next| strokes.set(next)),
                        ),
                )
            })
            .child(
                html::label()
                    .look(
                        Look::new()
                            .flex()
                            .cursor_pointer()
                            .items_start()
                            .gap_2p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        Checkbox::new()
                            .look(Look::new().mt_px())
                            .checked(has_agreed())
                            .on_checked_change(move |next| has_agreed.set(next)),
                    )
                    .child("I agree that this signature stands for my handwritten one."),
            )
            .child(
                Button::new()
                    .look(Look::new().w_full())
                    .disabled(!can_adopt)
                    .on_click(move |_| is_adopted.set(true))
                    .child("Adopt this signature"),
            )
            .into_any_element()
    }
}
