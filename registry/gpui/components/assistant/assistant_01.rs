use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{MessageCircleIcon, MinusIcon, SendIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::page_moves::focus_on;

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{focus_on_mount, use_delay};

const REPLY_MS: u64 = 1_500;

fn stage_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .relative()
        .h(rems(30.0))
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .overflow_hidden()
        .rounded(theme().radius_xl)
}

fn panel_look() -> Look {
    Look::new()
        .surface_raised()
        .absolute()
        .right_3()
        .bottom_3()
        .left_3()
        .flex()
        .h_96()
        .origin(1.0, 1.0)
        .flex_col()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
        .sm(|look| look.left_auto().w_80())
}

fn launcher_look() -> Look {
    Look::new()
        .absolute()
        .right_4()
        .bottom_4()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
}

const REPLIES: [&str; 3] = [
    "The invoice for June went out on the third. It is still open.",
    "I can write a reminder. You read it before it leaves.",
    "Two other invoices are due this week. Both are under the usual amount.",
];

#[derive(Clone, PartialEq)]
struct Message {
    is_mine: bool,
    text: String,
}

fn first_messages() -> Vec<Message> {
    vec![Message {
        is_mine: false,
        text: "Ask me about anything on this page. You can fold me away while I work.".to_string(),
    }]
}

fn next_reply(messages: &[Message]) -> &'static str {
    let asked = messages.iter().filter(|message| message.is_mine).count();
    let position = asked.saturating_sub(1);
    REPLIES[position % REPLIES.len()]
}

fn panel_look_of(is_open: bool) -> Look {
    if is_open {
        return panel_look();
    }
    cn([
        panel_look(),
        Look::new()
            .pointer_events_none()
            .translate_y(rems(0.5))
            .scale(0.95)
            .opacity(0.0)
            .motion_reduce(|look| look.translate_y(px(0.0)).scale(1.0)),
    ])
}

fn launcher_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([
            launcher_look(),
            Look::new().pointer_events_none().scale(0.9).opacity(0.0),
        ]);
    }
    launcher_look()
}

fn launcher_label_of(unread: usize, is_thinking: bool) -> String {
    if unread > 0 {
        return count_of(unread, "new reply", Some("new replies"));
    }
    if is_thinking {
        return "Writing a reply".to_string();
    }
    "Ask about this page".to_string()
}

const ROWS: [(&str, &str, &str); 5] = [
    ("Halden Prints", "Due 3 July", "$420"),
    ("Oak and Pine", "Due 5 July", "$96"),
    ("Studio Fjord", "Paid", "$310"),
    ("Nordlys Paper", "Due 9 July", "$184"),
    ("Mill Street Cafe", "Paid", "$75"),
];

pub struct Assistant01 {
    key: Key,
}

component!(Assistant01);
ndekoui_gpui::default_new!(Assistant01);

#[allow(dead_code)]
impl Assistant01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || true);
        let messages = use_signal(window, cx, first_messages);
        let draft = use_signal(window, cx, String::new);
        let is_thinking = use_signal(window, cx, || false);
        let unread = use_signal(window, cx, || 0_usize);
        let id = use_id(window, cx);
        let launcher = use_signal(window, cx, || id);
        let open = is_open();
        let thinking = is_thinking();
        let has_draft = !draft.read().trim().is_empty();

        use_delay(window, cx, is_thinking, REPLY_MS, {
            let is_open = is_open.clone();
            let is_thinking = is_thinking.clone();
            let messages = messages.clone();
            let unread = unread.clone();
            move || {
                let text = next_reply(&messages.peek()).to_string();
                messages.write().push(Message {
                    is_mine: false,
                    text,
                });
                is_thinking.set(false);
                if !*is_open.peek() {
                    *unread.write() += 1;
                }
            }
        });

        let send = {
            let draft = draft.clone();
            let messages = messages.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = draft.peek().trim().to_string();
                let is_busy = *is_thinking.peek();
                if text.is_empty() || is_busy {
                    return;
                }
                messages.write().push(Message {
                    is_mine: true,
                    text,
                });
                draft.set(String::new());
                is_thinking.set(true);
            }
        };
        let hide = {
            let is_open = is_open.clone();
            let launcher = launcher.clone();
            move || {
                is_open.set(false);
                focus_on(&launcher.peek());
            }
        };
        let show = {
            let unread = unread.clone();
            move |_| {
                unread.set(0);
                is_open.set(true);
            }
        };

        div()
            .look(stage_look())
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().p_5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Invoices"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .role(Role::List)
                            .children(ROWS.into_iter().map(|(name, state, amount)| {
                                div()
                                    .id(name)
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.03))
                                            .flex()
                                            .items_center()
                                            .gap_3()
                                            .rounded(theme().radius_lg)
                                            .px_3()
                                            .py_2p5()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(state),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().w_12().text_right().tabular())
                                            .child(amount),
                                    )
                            })),
                    ),
            )
            .child(
                html::tag().look(launcher_look_of(open)).inert(open).child(
                    Button::new()
                        .id(launcher.peek().clone())
                        .size(ButtonSize::Lg)
                        .on_click(show)
                        .aria_expanded(false)
                        .child(MessageCircleIcon::new())
                        .child(div().child(launcher_label_of(unread(), thinking))),
                ),
            )
            .child(
                html::tag()
                    .look(panel_look_of(open))
                    .role(Role::Region)
                    .aria_label("Assistant")
                    .inert(!open)
                    .on_key_down({
                        let hide = hide.clone();
                        move |event: KeyDownEvent| {
                            if html::key_of(&event) == WebKey::Escape {
                                hide();
                            }
                        }
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .px_3()
                                    .pt_3()
                                    .pb_2(),
                            )
                            .child(
                                MeshTile::new()
                                    .seed("page-assistant")
                                    .size(MeshTileSize::Sm),
                            )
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
                                            .child("Assistant"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Reading: Invoices"),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .size(ButtonSize::IconSm)
                                    .variant(ButtonVariant::Ghost)
                                    .aria_label("Fold the assistant away")
                                    .on_click(move |_| hide())
                                    .child(MinusIcon::new()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_0()
                                    .flex_1()
                                    .flex_col_reverse()
                                    .overflow_y_scroll()
                                    .px_3()
                                    .py_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .children(messages.read().iter().enumerate().map(
                                        |(index, message)| {
                                            Bubble::new()
                                                .key(index)
                                                .is_mine(message.is_mine)
                                                .child(message.text.clone())
                                        },
                                    ))
                                    .when(thinking, |parent| {
                                        parent.child(Thinking::new().label("Writing"))
                                    }),
                            ),
                    )
                    .child(control::form(
                        send,
                        div()
                            .look(Look::new().flex().gap_1p5().p_3())
                            .when(open, |parent| {
                                parent.child(
                                    Input::new()
                                        .value(draft())
                                        .aria_label("Message")
                                        .placeholder("Ask about these invoices")
                                        .on_mounted(focus_on_mount)
                                        .on_value_change(move |next: String| draft.set(next)),
                                )
                            })
                            .child(
                                Button::new()
                                    .look(Look::new().ml_auto())
                                    .r#type("submit")
                                    .size(ButtonSize::Icon)
                                    .aria_label("Send message")
                                    .disabled(!has_draft || thinking)
                                    .focusable_when_disabled(true)
                                    .child(SendIcon::new()),
                            ),
                    ))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .px_3()
                                    .pb_2p5()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Simulated replies."),
                    ),
            )
    }
}
