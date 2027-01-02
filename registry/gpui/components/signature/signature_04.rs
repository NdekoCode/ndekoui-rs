use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowDownIcon, CheckIcon, PencilIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::progress::Progress;
use crate::components::ui::signature_pad::{SignatureInk, SignaturePad};

use super::parts::field::focus_on;
use super::parts::ink::{card_look, enter_look, is_signed, sample_initials};

fn place_look() -> Look {
    Look::new()
        .flex()
        .h_11()
        .w_20()
        .flex_shrink_0()
        .cursor_pointer()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .border_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .active(|look| look.scale(0.97))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn place_empty_look() -> Look {
    Look::new()
        .border_dashed()
        .border_color(theme().primary.opacity(0.5))
        .text_color(theme().primary_ink)
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.bg(theme().primary.opacity(0.05)))
}

fn place_done_look() -> Look {
    Look::new()
        .border_color(transparent_black())
        .bg(theme().foreground.opacity(0.04))
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
}

const PLACE_COUNT: usize = 4;

static PLACES: [(&str, &str); PLACE_COUNT] = [
    (
        "Opening hours",
        "The studio is open to members from 8:00 to 22:00, every day except the first Monday of the month.",
    ),
    (
        "Kiln",
        "Only people who followed the kiln session may start it. Write the temperature in the book.",
    ),
    (
        "Materials",
        "Clay and glazes are counted by weight and paid at the end of the month.",
    ),
    (
        "Leaving",
        "A month of notice is enough. Shelves are emptied within two weeks.",
    ),
];

type Placed = [bool; PLACE_COUNT];

fn placed_count_of(placed: &Placed) -> usize {
    placed.iter().filter(|is_placed| **is_placed).count()
}

fn next_open_of(placed: &Placed) -> Option<usize> {
    placed.iter().position(|is_placed| !is_placed)
}

fn place_look_of(is_placed: bool) -> Look {
    match is_placed {
        true => cn([place_look(), place_done_look()]),
        false => cn([place_look(), place_empty_look()]),
    }
}

fn place_label_of(is_placed: bool, title: &str) -> String {
    match is_placed {
        true => format!("Remove your initials from {title}"),
        false => format!("Initial {title}"),
    }
}

fn place_id_of(prefix: &str, index: usize) -> String {
    format!("{prefix}-place-{index}")
}

pub struct Signature04 {
    key: Key,
}

component!(Signature04);
ndekoui_gpui::default_new!(Signature04);

#[allow(dead_code)]
impl Signature04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Signature04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prefix = use_id(window, cx);
        let initials = use_signal(window, cx, sample_initials);
        let is_editing = use_signal(window, cx, || false);
        let placed = use_signal(window, cx, || [true, false, false, false]);
        let is_done = use_signal(window, cx, || false);
        let count = placed_count_of(&placed.read());
        let is_complete = count == PLACE_COUNT;
        let has_initials = is_signed(&initials.read());
        let toggle_prefix = prefix.clone();
        let place_prefix = prefix.clone();
        let toggle = {
            let placed = placed.clone();
            move |index: usize| {
                let placed = placed;
                let mut next = *placed.peek();
                next[index] = !next[index];
                placed.set(next);
                let following = next_open_of(&next).filter(|_| next[index]);
                if let Some(following) = following {
                    focus_on(&place_id_of(&toggle_prefix, following));
                }
            }
        };
        let go_next = {
            let placed = placed.clone();
            move |_| {
                let open = next_open_of(&placed.peek());
                if let Some(index) = open {
                    focus_on(&place_id_of(&prefix, index));
                }
            }
        };
        let restart = {
            let is_done = is_done.clone();
            let placed = placed.clone();
            move |_| {
                placed.set([false; PLACE_COUNT]);
                is_done.set(false);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(32.0))
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Initials on every part")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .flex()
                                    .h(rems(3.5))
                                    .w(rems(7.0))
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg)
                                    .p_1(),
                            )
                            .child(
                                SignatureInk::new()
                                    .look(Look::new().h_full().w_auto())
                                    .strokes(initials())
                                    .weight(2.5),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Studio rules"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Press each box to place your initials."),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(is_done())
                            .aria_expanded(is_editing())
                            .on_click({
                                let is_editing = is_editing.clone();
                                move |_| is_editing.toggle()
                            })
                            .child(PencilIcon::new())
                            .child("Change"),
                    ),
            )
            .when(is_editing(), |parent| {
                parent.child(
                    div()
                        .look(cn([enter_look(), Look::new().flex().flex_col().gap_2()]))
                        .child(
                            SignaturePad::new()
                                .label("Initials")
                                .hint("Draw your initials")
                                .weight(2.5)
                                .strokes(initials())
                                .on_strokes_change({
                                    let initials = initials.clone();
                                    move |next| initials.set(next)
                                }),
                        )
                        .child(
                            Button::new()
                                .look(Look::new().self_end())
                                .size(ButtonSize::Sm)
                                .disabled(!has_initials)
                                .on_click(move |_| is_editing.set(false))
                                .child("Use these initials"),
                        ),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(px(1.0))
                                        .border_color(theme().foreground.opacity(0.08))
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(
                        PLACES
                            .iter()
                            .copied()
                            .enumerate()
                            .map(|(index, (title, text))| {
                                div()
                                    .id(title)
                                    .look(Look::new().flex().items_center().gap_4().py_3())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex_col()
                                                    .gap_0p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.25)),
                                                    )
                                                    .child(text),
                                            ),
                                    )
                                    .child(
                                        html::button()
                                            .look(place_look_of(placed()[index]))
                                            .id(place_id_of(&place_prefix, index))
                                            .aria_label(place_label_of(placed()[index], title))
                                            .aria_pressed(placed()[index])
                                            .disabled(is_done() || !has_initials)
                                            .on_click({
                                                let toggle = toggle.clone();
                                                {
                                                    let index = index.clone();
                                                    move |_| toggle(index)
                                                }
                                            })
                                            .map(|parent| {
                                                if placed()[index] {
                                                    return parent.child(
                                                        div()
                                                            .look(cn([
                                                                Look::new()
                                                                    .flex()
                                                                    .h_full()
                                                                    .items_center()
                                                                    .justify_center(),
                                                                enter_look(),
                                                            ]))
                                                            .child(
                                                                SignatureInk::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .h_full()
                                                                            .w_auto(),
                                                                    )
                                                                    .strokes(initials())
                                                                    .weight(2.5),
                                                            ),
                                                    );
                                                }
                                                parent.child("Initial")
                                            }),
                                    )
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        Progress::new()
                            .look(Look::new().flex_1())
                            .value(count as f64)
                            .max(PLACE_COUNT as f64)
                            .aria_label("Places initialled"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(format!("{count} of {PLACE_COUNT}")),
                    )
                    .map(|parent| {
                        if is_done() {
                            return parent.child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(restart)
                                    .child(
                                        CheckIcon::new().look(
                                            Look::new().text_color(theme().success_foreground),
                                        ),
                                    )
                                    .child("Done, start again"),
                            );
                        }
                        if is_complete {
                            return parent.child(
                                Button::new()
                                    .size(ButtonSize::Sm)
                                    .on_click(move |_| is_done.set(true))
                                    .child("Finish"),
                            );
                        }
                        parent.child(
                            Button::new()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .on_click(go_next)
                                .child(ArrowDownIcon::new())
                                .child("Next place"),
                        )
                    }),
            )
    }
}
