use gpui::Role;
use ndekoui_gpui::control;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{SendIcon, UserRoundIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;

use crate::components::ui::avatar::{Avatar, AvatarFallback};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{PanelCard, enter_look, hint_look, use_delay, use_steps, well_look};

const QUEUE_MS: u64 = 1_300;

const REPLY_MS: u64 = 1_600;

const AHEAD: usize = 3;

const SUMMARY: [(&str, &str); 3] = [
    ("Order", "2042, one lamp"),
    ("Problem", "The base arrived cracked"),
    ("Already tried", "Photo sent, refund refused by the form"),
];

const REPLIES: [&str; 2] = [
    "I have your photo here, no need to send it again. A new base leaves today.",
    "Keep the cracked one, you do not have to send it back.",
];

const BOT_REPLY: &str = "I am back. Your order 2042 now shows a new base on its way.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Bot,
    Waiting,
    Person,
    Returned,
}

#[derive(Clone, PartialEq)]
struct Message {
    is_mine: bool,
    text: String,
}

fn message(is_mine: bool, text: &str) -> Message {
    Message {
        is_mine,
        text: text.to_string(),
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        message(
            true,
            "The lamp came with a cracked base and the form refuses a refund.",
        ),
        message(
            false,
            "The form only takes parcels that were not opened, so I cannot approve this one. A person can.",
        ),
    ]
}

fn queue_line_of(ahead: usize) -> String {
    match ahead {
        0 => "You are next".to_string(),
        1 => "One person before you".to_string(),
        _ => format!("{ahead} people before you"),
    }
}

fn header_of(phase: Phase) -> (&'static str, &'static str) {
    match phase {
        Phase::Person => ("Ida Holm", "Support, a person"),
        Phase::Waiting => ("Assistant", "Looking for a person"),
        _ => ("Assistant", "Automatic replies"),
    }
}

fn reply_for(phase: Phase, answered: usize) -> &'static str {
    if phase == Phase::Person {
        return REPLIES[answered % REPLIES.len()];
    }
    "I can look up orders and answer simple questions. For the refund, ask for a person."
}

pub struct Assistant12 {
    key: Key,
}

component!(Assistant12);
ndekoui_gpui::default_new!(Assistant12);

#[allow(dead_code)]
impl Assistant12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = use_signal(window, cx, || Phase::Bot);
        let ahead = use_signal(window, cx, || AHEAD);
        let messages = use_signal(window, cx, first_messages);
        let answered = use_signal(window, cx, || 0_usize);
        let draft = use_signal(window, cx, String::new);
        let is_queued = use_signal(window, cx, || false);
        let is_typing = use_signal(window, cx, || false);
        let step = phase();
        let (name, role_line) = header_of(step);
        let is_person = step == Phase::Person;
        let has_draft = !draft.read().trim().is_empty();

        use_steps(window, cx, is_queued, QUEUE_MS, {
            let ahead = ahead.clone();
            let is_queued = is_queued.clone();
            let messages = messages.clone();
            let phase = phase.clone();
            move || {
                let left = *ahead.peek();
                if left > 0 {
                    ahead.set(left - 1);
                    return;
                }
                is_queued.set(false);
                phase.set(Phase::Person);
                messages.write().push(message(
                    false,
                    "Hello, Ida here. I read the summary, so you can skip the story.",
                ));
            }
        });
        use_delay(window, cx, is_typing, REPLY_MS, {
            let answered = answered.clone();
            let is_typing = is_typing.clone();
            let messages = messages.clone();
            let phase = phase.clone();
            move || {
                is_typing.set(false);
                let text = reply_for(*phase.peek(), *answered.peek());
                if *phase.peek() == Phase::Person {
                    *answered.write() += 1;
                }
                messages.write().push(message(false, text));
            }
        });
        let send = {
            let draft = draft.clone();
            let is_typing = is_typing.clone();
            let messages = messages.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = draft.peek().trim().to_string();
                let is_busy = *is_typing.peek();
                if text.is_empty() || is_busy {
                    return;
                }
                messages.write().push(message(true, &text));
                draft.set(String::new());
                is_typing.set(true);
            }
        };
        let ask_person = {
            let ahead = ahead.clone();
            let is_queued = is_queued.clone();
            let phase = phase.clone();
            move |_| {
                ahead.set(AHEAD);
                phase.set(Phase::Waiting);
                is_queued.set(true);
            }
        };
        let leave_queue = {
            let phase = phase.clone();
            move |_| {
                is_queued.set(false);
                phase.set(Phase::Bot);
            }
        };
        let end = {
            let is_typing = is_typing.clone();
            let messages = messages.clone();
            move |_| {
                is_typing.set(false);
                answered.set(0);
                phase.set(Phase::Returned);
                messages.write().push(message(false, BOT_REPLY));
            }
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(28.0)))
            .title("Help with an order")
            .note("Simulated queue and replies.")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .map(|parent| {
                        if is_person {
                            return parent.child(
                                Avatar::new()
                                    .look(Look::new().size_8())
                                    .seed("ida-holm")
                                    .child(AvatarFallback::new().child("IH")),
                            );
                        }
                        parent.child(
                            MeshTile::new()
                                .seed("order-assistant")
                                .size(MeshTileSize::Sm),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(name),
                            )
                            .child(div().look(hint_look()).child(role_line)),
                    )
                    .when(is_person, |parent| {
                        parent.child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(end)
                                .child("End this chat"),
                        )
                    })
                    .when(step == Phase::Bot || step == Phase::Returned, |parent| {
                        parent.child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(ask_person)
                                .child(UserRoundIcon::new())
                                .child("Talk to a person"),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .max_h_80()
                            .min_h_48()
                            .flex_col_reverse()
                            .overflow_y_scroll(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .children(messages.read().iter().enumerate().map(|(index, entry)| {
                                Bubble::new()
                                    .key(index)
                                    .is_mine(entry.is_mine)
                                    .child(entry.text.clone())
                            }))
                            .when(is_typing(), |parent| {
                                parent.child(Thinking::new().label(format!("{name} is writing")))
                            }),
                    ),
            )
            .when(step == Phase::Waiting, |parent| {
                parent.child(
                    div()
                        .look(cn([
                            well_look(),
                            enter_look(),
                            Look::new().flex().flex_col().gap_3().p_3(),
                        ]))
                        .child(
                            div()
                                .look(Look::new().flex().items_center().justify_between().gap_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .tabular(),
                                        )
                                        .role(Role::Status)
                                        .child(queue_line_of(ahead())),
                                )
                                .child(
                                    Button::new()
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Ghost)
                                        .on_click(leave_queue)
                                        .child(XIcon::new())
                                        .child("Leave the queue"),
                                ),
                        )
                        .child(
                            div()
                                .look(hint_look())
                                .child("The person will read this first:"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .grid()
                                        .grid_columns(&[Track::Rem(5.5), Track::Fr(1.0)])
                                        .gap_y_1()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .children(SUMMARY.into_iter().flat_map(|(label, value)| {
                                    Roots::new()
                                        .child(
                                            div()
                                                .id(label)
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground),
                                                )
                                                .child(label),
                                        )
                                        .child(div().child(value))
                                })),
                        ),
                )
            })
            .child(control::form(
                send,
                div()
                    .look(Look::new().flex().gap_1p5())
                    .child(
                        Input::new()
                            .value(draft())
                            .aria_label(format!("Message to {name}"))
                            .placeholder("Write a message")
                            .on_value_change(move |next: String| draft.set(next)),
                    )
                    .child(
                        Button::new()
                            .r#type("submit")
                            .size(ButtonSize::Icon)
                            .aria_label("Send message")
                            .disabled(!has_draft || is_typing())
                            .focusable_when_disabled(true)
                            .child(SendIcon::new()),
                    ),
            ))
    }
}
