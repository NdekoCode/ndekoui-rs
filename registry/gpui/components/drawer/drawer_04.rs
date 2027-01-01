use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowLeftIcon, ChevronRightIcon, TruckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::drawer::{
    Drawer, DrawerBody, DrawerClose, DrawerContent, DrawerDescription, DrawerFooter, DrawerHeader,
    DrawerTitle, DrawerTrigger,
};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckTone};
use crate::components::ui::textarea::Textarea;

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w_96()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn choice_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const SEND_MS: u64 = 1100;

const SHORTEST: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Reason,
    Details,
    Sending,
    Sent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reason {
    title: &'static str,
    hint: &'static str,
    question: &'static str,
}

const REASONS: [Reason; 4] = [
    Reason {
        title: "It never arrived",
        hint: "The tracking says delivered",
        question: "Where should it have been left?",
    },
    Reason {
        title: "Something is broken",
        hint: "Damaged on the way",
        question: "What is damaged, and how was it packed?",
    },
    Reason {
        title: "An item is missing",
        hint: "The box was not complete",
        question: "Which item is not in the box?",
    },
    Reason {
        title: "It is the wrong item",
        hint: "Another colour, size or product",
        question: "What did you receive instead?",
    },
];

fn missing_text_of(text: &str) -> String {
    let written = text.trim().chars().count();
    if written >= SHORTEST {
        return "Enough to look into it.".to_string();
    }
    let left = SHORTEST - written;
    match left {
        1 => "1 more character.".to_string(),
        _ => format!("{left} more characters."),
    }
}

fn is_enough(text: &str) -> bool {
    text.trim().chars().count() >= SHORTEST
}

fn state_label_of(is_reported: bool) -> &'static str {
    if is_reported {
        return "Being looked into";
    }
    "Delivered"
}

fn state_tone_of(is_reported: bool) -> BadgeVariant {
    if is_reported {
        return BadgeVariant::Warning;
    }
    BadgeVariant::Success
}

fn send_label_of(is_sending: bool) -> &'static str {
    if is_sending {
        return "Sending";
    }
    "Send the report"
}

pub struct Drawer04 {
    key: Key,
}

component!(Drawer04);
ndekoui_gpui::default_new!(Drawer04);

#[allow(dead_code)]
impl Drawer04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Drawer04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || Step::Reason);
        let reason = use_signal(window, cx, || REASONS[0]);
        let text = use_signal(window, cx, String::new);
        let is_reported = use_signal(window, cx, || false);
        let restart = {
            let step = step.clone();
            let text = text.clone();
            move || {
                step.set(Step::Reason);
                text.set(String::new());
            }
        };
        use_cleanup_effect(window, cx, {
            let is_reported = is_reported.clone();
            let step = step.clone();
            move || {
                if step() != Step::Sending {
                    return;
                }
                let timer = start_timeout(
                    {
                        let is_reported = is_reported.clone();
                        let step = step.clone();
                        move || {
                            is_reported.set(true);
                            step.set(Step::Sent);
                        }
                    },
                    SEND_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let is_sending = step() == Step::Sending;
        let current = reason();
        div()
            .look(card_look())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.06))
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_10()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .child(TruckIcon::new().look(Look::new().size_5())),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Desk lamp and two bulbs"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Parcel PX 4471, Monday 11:20"),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(state_tone_of(is_reported()))
                            .child(state_label_of(is_reported())),
                    ),
            )
            .child(
                Drawer::new()
                    .on_open_change({
                        let restart = restart.clone();
                        let step = step.clone();
                        move |next: bool| {
                            let is_new = step() == Step::Sent;
                            if next && is_new {
                                restart();
                            }
                        }
                    })
                    .child(
                        DrawerTrigger::new()
                            .look(
                                button_variants(ButtonVariant::Outline, ButtonSize::Default),
                            )
                            .child("Report a problem"),
                    )
                    .child(
                        DrawerContent::new()
                            .look(Look::new().max_w(rems(28.0)))
                            .child(
                                AnimatedSize::new()
                                    .child(
                                        match step() {
                                            Step::Reason => {
                                                Roots::new()
                                                    .child(
                                                        DrawerHeader::new()
                                                            .child(DrawerTitle::new().child("What went wrong?"))
                                                            .child(
                                                                DrawerDescription::new()
                                                                    .child(
                                                                        "Pick the closest answer, the next step asks for the details.",
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        DrawerBody::new()
                                                            .look(Look::new().flex().flex_col().gap_2().pb_6())
                                                            .children(
                                                                REASONS
                                                                    .into_iter()
                                                                    .map(|choice| {
                                                                        html::button()
                                                                            .key(choice.title)
                                                                            .look(choice_look())
                                                                            .on_click({
                                                                                let choice = choice.clone();
                                                                                let reason = reason.clone();
                                                                                let step = step.clone();
                                                                                move |_| {
                                                                                    reason.set(choice);
                                                                                    step.set(Step::Details);
                                                                                }
                                                                            })
                                                                            .child(
                                                                                div()
                                                                                    .look(Look::new().min_w_0().flex_1())
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .block()
                                                                                                    .text_size(px(13.0))
                                                                                                    .font_weight(FontWeight::MEDIUM),
                                                                                            )
                                                                                            .child(choice.title),
                                                                                    )
                                                                                    .child(
                                                                                        div()
                                                                                            .look(
                                                                                                Look::new()
                                                                                                    .text_color(theme().muted_foreground)
                                                                                                    .block()
                                                                                                    .text_xs()
                                                                                                    .line_height(rems(1.0)),
                                                                                            )
                                                                                            .child(choice.hint),
                                                                                    ),
                                                                            )
                                                                            .child(
                                                                                ChevronRightIcon::new()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .size_4()
                                                                                            .flex_shrink_0(),
                                                                                    ),
                                                                            )
                                                                    }),
                                                            ),
                                                    )
                                                    .into_any_element()
                                            }
                                            Step::Details | Step::Sending => {
                                                Roots::new()
                                                    .child(
                                                        DrawerHeader::new()
                                                            .child(
                                                                Button::new()
                                                                    .look(Look::new().ml_neg_2().w_fit())
                                                                    .variant(ButtonVariant::Ghost)
                                                                    .size(ButtonSize::Sm)
                                                                    .disabled(is_sending)
                                                                    .on_click({
                                                                        let step = step.clone();
                                                                        move |_| step.set(Step::Reason)
                                                                    })
                                                                    .child(ArrowLeftIcon::new())
                                                                    .child("Another reason"),
                                                            )
                                                            .child(DrawerTitle::new().child(current.title))
                                                            .child(DrawerDescription::new().child(current.question)),
                                                    )
                                                    .child(
                                                        DrawerBody::new()
                                                            .look(Look::new().flex().flex_col().gap_2())
                                                            .child(
                                                                Textarea::new()
                                                                    .look(Look::new().min_h_24())
                                                                    .aria_label(current.question)
                                                                    .disabled(is_sending)
                                                                    .value(text())
                                                                    .on_value_change({
                                                                        let text = text.clone();
                                                                        move |next: String| text.set(next)
                                                                    }),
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
                                                                    .child(missing_text_of(&text.read())),
                                                            ),
                                                    )
                                                    .child(
                                                        DrawerFooter::new()
                                                            .child(
                                                                Button::new()
                                                                    .size(ButtonSize::Lg)
                                                                    .disabled(is_sending || !is_enough(&text.read()))
                                                                    .on_click(move |_| step.set(Step::Sending))
                                                                    .child(send_label_of(is_sending)),
                                                            ),
                                                    )
                                                    .into_any_element()
                                            }
                                            Step::Sent => {
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_col()
                                                            .items_center()
                                                            .gap_3()
                                                            .px_5()
                                                            .pt_4()
                                                            .pb_6()
                                                            .text_center(),
                                                    )
                                                    .child(
                                                        DrawnCheck::new()
                                                            .look(Look::new().size_10())
                                                            .tone(DrawnCheckTone::Success),
                                                    )
                                                    .child(DrawerTitle::new().child("The report is in"))
                                                    .child(
                                                        DrawerDescription::new()
                                                            .child(
                                                                "The shop answers within two working days, by email.",
                                                            ),
                                                    )
                                                    .child(
                                                        DrawerClose::new()
                                                            .look(
                                                                button_variants(ButtonVariant::Outline, ButtonSize::Default),
                                                            )
                                                            .child("Back to the parcel"),
                                                    )
                                                    .into_any_element()
                                            }
                                        },
                                    ),
                            ),
                    ),
            )
            .when(
                is_reported(),
                |parent| {
                    parent
                        .child(
                            Button::new()
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| {
                                    is_reported.set(false);
                                    restart();
                                })
                                .child("Withdraw the report"),
                        )
                },
            )
    }
}
