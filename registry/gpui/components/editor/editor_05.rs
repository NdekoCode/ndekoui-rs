use std::rc::Rc;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CheckIcon, MessageSquareIcon, RotateCcwIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::parts::surface::{card_look, enter_look};

fn passage_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded(px(3.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("active", |look| {
            look.bg(theme().warning.opacity(0.35))
                .hover(|look| look.bg(theme().warning.opacity(0.35)))
        })
        .when_data("noted", |look| {
            look.bg(theme().warning.opacity(0.15))
                .hover(|look| look.bg(theme().warning.opacity(0.25)))
        })
}

fn thread_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .flex_col()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_3()
        .transition(Moves::SHADOW, 150, Curve::Default)
        .when_data("active", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(4.0), black().opacity(0.05))
                    .blur_radius(px(6.0))
                    .spread_radius(px(-1.0)),
                BoxShadow::new(px(0.0), px(2.0), black().opacity(0.05))
                    .blur_radius(px(4.0))
                    .spread_radius(px(-2.0)),
            ])
            .ring_color(theme().foreground.opacity(0.2))
        })
}

const PASSAGES: [&str; 7] = [
    "The reading room opens in March, after the floor has dried.",
    "Forty seats, two long tables, and one quiet corner without power outlets.",
    "Visitors register once and keep the same card for the year.",
    "Phones stay in the lockers.",
    "Groups of more than eight ask for a slot a week before.",
    "We close at nine on weekdays and at five on Sundays.",
    "Late returns cost nothing, but we write to you every week until the book is back.",
];

const PARAGRAPHS: [std::ops::Range<usize>; 3] = [0..2, 2..5, 5..7];

const ME: &str = "Mira Solberg";

#[derive(Clone, Debug, PartialEq)]
struct Message {
    author: &'static str,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Thread {
    passage: usize,
    messages: Vec<Message>,
    is_resolved: bool,
}

fn message_of(author: &'static str, text: &str) -> Message {
    Message {
        author,
        text: text.trim().to_string(),
    }
}

fn first_threads() -> Vec<Thread> {
    vec![
        Thread {
            passage: 1,
            messages: vec![
                message_of("Ilan Brandt", "Is it forty with the chairs along the wall?"),
                message_of(
                    "Noor Haddad",
                    "Thirty six without them. I would write thirty six.",
                ),
            ],
            is_resolved: false,
        },
        Thread {
            passage: 3,
            messages: vec![message_of(
                "Noor Haddad",
                "Can we say where the lockers are?",
            )],
            is_resolved: false,
        },
    ]
}

fn add_message(threads: &mut Vec<Thread>, passage: usize, text: &str) {
    let message = message_of(ME, text);
    let found = threads.iter_mut().find(|thread| thread.passage == passage);
    if let Some(thread) = found {
        thread.messages.push(message);
        thread.is_resolved = false;
        return;
    }
    threads.push(Thread {
        passage,
        messages: vec![message],
        is_resolved: false,
    });
    threads.sort_by_key(|thread| thread.passage);
}

fn resolve(threads: &mut [Thread], passage: usize, is_resolved: bool) {
    let found = threads.iter_mut().find(|thread| thread.passage == passage);
    if let Some(thread) = found {
        thread.is_resolved = is_resolved;
    }
}

fn passages_with(threads: &[Thread], is_resolved: bool) -> Vec<usize> {
    let kept = threads
        .iter()
        .filter(|thread| thread.is_resolved == is_resolved);
    kept.map(|thread| thread.passage).collect()
}

fn thread_segments(open: usize, resolved: usize) -> Vec<Segment> {
    vec![
        Segment::new("open", format!("Open {open}")),
        Segment::new("resolved", format!("Resolved {resolved}")),
    ]
}

fn empty_text_of(is_resolved: bool) -> &'static str {
    match is_resolved {
        true => "No resolved comment yet.",
        false => "Every comment is resolved. Press a sentence to start a new one.",
    }
}

fn is_enter(key: &str, has_shift: bool) -> bool {
    key == "Enter" && !has_shift
}

struct ReplyForm {
    key: Key,
    label: &'static str,
    action: &'static str,
    on_send: EventHandler<String>,
}

component!(ReplyForm);

impl ReplyForm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            action: "",
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn action(mut self, action: &'static str) -> Self {
        self.action = action;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(String) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }
}

impl RenderOnce for ReplyForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            action,
            on_send,
            ..
        } = self;

        let draft = use_signal(window, cx, String::new);
        let is_blank = draft.read().trim().is_empty();
        let send = {
            let draft = draft.clone();
            move || {
                let text = std::mem::take(&mut *draft.write());
                if text.trim().is_empty() {
                    return;
                }
                on_send.call(text);
            }
        };
        control::form(
            {
                let send = send.clone();
                move |_| {
                    prevent_default();
                    send();
                }
            },
            div()
                .look(Look::new().flex().flex_col().gap_2())
                .child(
                    Textarea::new()
                        .look(Look::new().min_h_9().py_1p5().text_size(px(13.0)))
                        .rows(1)
                        .aria_label(label)
                        .placeholder(label)
                        .value(draft())
                        .on_value_change(move |next: String| draft.set(next))
                        .on_key_down(move |event: KeyDownEvent| {
                            let is_sent = is_enter(
                                &html::key_of(&event).to_string(),
                                event.keystroke.modifiers.shift,
                            );
                            if is_sent {
                                prevent_default();
                                send();
                            }
                        }),
                )
                .when(!is_blank, |parent| {
                    parent.child(
                        Button::new()
                            .look(cn([Look::new().self_end(), enter_look()]))
                            .r#type("submit")
                            .size(ButtonSize::Sm)
                            .child(action),
                    )
                }),
        )
    }
}

struct ThreadCard {
    key: Key,
    thread: Thread,
    is_active: bool,
    on_focus: EventHandler<usize>,
    on_reply: EventHandler<String>,
    on_resolve: EventHandler<bool>,
}

component!(ThreadCard);

impl ThreadCard {
    #[track_caller]
    pub fn new(thread: Thread) -> Self {
        Self {
            key: Key::here(),
            thread,
            is_active: false,
            on_focus: Callback::new(|_| {}),
            on_reply: Callback::new(|_| {}),
            on_resolve: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_focus(mut self, on_focus: impl Fn(usize) + 'static) -> Self {
        self.on_focus = Callback::new(on_focus);
        self
    }

    pub fn on_reply(mut self, on_reply: impl Fn(String) + 'static) -> Self {
        self.on_reply = Callback::new(on_reply);
        self
    }

    pub fn on_resolve(mut self, on_resolve: impl Fn(bool) + 'static) -> Self {
        self.on_resolve = Callback::new(on_resolve);
        self
    }
}

impl RenderOnce for ThreadCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            thread,
            is_active,
            on_focus,
            on_reply,
            on_resolve,
            ..
        } = self;

        let passage = thread.passage;
        let is_resolved = thread.is_resolved;
        html::tag()
            .look(cn([thread_look(), enter_look()]))
            .data("active", is_active)
            .data("active=false", !is_active)
            .data("active=true", is_active)
            .on_click({
                let on_focus = on_focus.clone();
                let passage = passage.clone();
                move |_| on_focus.call(passage)
            })
            .on_focus_in({
                let passage = passage.clone();
                move |_| on_focus.call(passage)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .border_color(theme().warning)
                            .line_clamp(1)
                            .border_l_2()
                            .pl_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(PASSAGES[passage]),
            )
            .children(thread.messages.iter().enumerate().map(|(index, message)| {
                div()
                    .id(index)
                    .look(Look::new().flex().gap_2())
                    .child(
                        Avatar::new()
                            .look(Look::new().size_5())
                            .seed(message.author),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(message.author),
                            )
                            .child(
                                div()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child(message.text.clone()),
                            ),
                    )
            }))
            .map(|parent| {
                if is_resolved {
                    return parent.child(
                        Button::new()
                            .look(Look::new().self_start())
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_resolve.call(false))
                            .child(RotateCcwIcon::new())
                            .child("Open again"),
                    );
                }
                parent
                    .child(
                        ReplyForm::new()
                            .label("Reply")
                            .action("Send reply")
                            .on_send(move |text| on_reply.call(text)),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .self_start(),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_resolve.call(true))
                            .child(CheckIcon::new())
                            .child("Resolve"),
                    )
            })
    }
}

#[derive(Clone, Copy)]
struct PassageState {
    is_noted: bool,
    is_active: bool,
}

/// The corners and the end of one word: together the words look like one marked text.
fn word_edges(is_first: bool, is_last: bool) -> Look {
    let look = Look::new().rounded_none();
    let look = if is_first {
        look.rounded_l(px(3.0))
    } else {
        look
    };
    if is_last {
        return look.rounded_r(px(3.0)).mr_1();
    }
    look
}

/// A passage word by word, so that its lines break as those of a text do. The first word is the
/// one the keyboard reaches.
fn passage_words(passage: usize, state: PassageState, pick: Rc<dyn Fn()>) -> Vec<AnyElement> {
    let PassageState {
        is_noted,
        is_active,
    } = state;
    let words: Vec<&'static str> = PASSAGES[passage].split_inclusive(' ').collect();
    let last = words.len().saturating_sub(1);
    let boxes = words.into_iter().enumerate().map(|(index, word)| {
        let is_first = index == 0;
        let is_last = index == last;
        let press = pick.clone();
        let enter = pick.clone();
        html::tag()
            .key(passage * 100 + index)
            .look(cn([passage_look(), word_edges(is_first, is_last)]))
            .data("noted", is_noted)
            .data("active", is_active)
            .on_click(move |_| press())
            .when(is_first, |word| {
                word.role(Role::Button)
                    .tabindex(0)
                    .aria_label(PASSAGES[passage])
                    .aria_pressed(is_active)
                    .on_key_down(move |event: KeyDownEvent| {
                        if html::key_of(&event) == WebKey::Enter {
                            enter();
                        }
                    })
            })
            .child(word)
            .into_any_element()
    });
    boxes.collect()
}

pub struct Editor05 {
    key: Key,
}

component!(Editor05);
ndekoui_gpui::default_new!(Editor05);

#[allow(dead_code)]
impl Editor05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Editor05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let threads = use_signal(window, cx, first_threads);
        let active = use_signal(window, cx, || Some(1_usize));
        let tab = use_signal(window, cx, || "open".to_string());
        let open = passages_with(&threads.read(), false);
        let resolved = passages_with(&threads.read(), true);
        let shows_resolved = tab() == "resolved";
        let shown: Vec<Thread> = threads()
            .into_iter()
            .filter(|thread| thread.is_resolved == shows_resolved)
            .collect();
        let new_passage =
            active().filter(|passage| !open.contains(passage) && !resolved.contains(passage));
        let resolved_passages = resolved.clone();
        let pick = {
            let active = active.clone();
            let tab = tab.clone();
            move |passage: usize| {
                let is_resolved = resolved_passages.contains(&passage);
                let next_tab = match is_resolved {
                    true => "resolved",
                    false => "open",
                };
                active.set(Some(passage));
                tab.set(next_tab.to_string());
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(56.0))
                    .md(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(19.0)])),
            ]))
            .role(Role::Region)
            .aria_label("Commented text")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_4().p_6())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("House rules, second draft"),
                    )
                    .children(PARAGRAPHS.into_iter().enumerate().map(|(index, range)| {
                        html::sentence()
                            .id(index)
                            .look(Look::new().text_sm().line_height(rems(1.75)))
                            .children(range.flat_map(|passage| {
                                let state = PassageState {
                                    is_noted: open.contains(&passage),
                                    is_active: active() == Some(passage),
                                };
                                let pick = pick.clone();
                                passage_words(passage, state, Rc::new(move || pick(passage)))
                            }))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded_b(theme().radius_xl)
                            .p_3()
                            .md(|look| look.rounded_l_none().rounded_r(theme().radius_xl)),
                    )
                    .role(Role::Complementary)
                    .aria_label("Comments")
                    .child(
                        Segments::new()
                            .label("Comments shown")
                            .value(tab())
                            .segments(thread_segments(open.len(), resolved.len()))
                            .on_value_change({
                                let tab = tab.clone();
                                move |next| tab.set(next)
                            }),
                    )
                    .when_some(new_passage, |parent, passage| {
                        parent.child(
                            html::tag()
                                .key(format!("new-{passage}"))
                                .look(cn([thread_look(), enter_look()]))
                                .data("active", true)
                                .data("active=false", !true)
                                .data("active=true", true)
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .border_color(theme().warning)
                                                .line_clamp(1)
                                                .border_l_2()
                                                .pl_2()
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(PASSAGES[passage]),
                                )
                                .child(
                                    ReplyForm::new()
                                        .label("Comment on this sentence")
                                        .action("Add comment")
                                        .on_send({
                                            let threads = threads.clone();
                                            move |text: String| {
                                                add_message(&mut threads.write(), passage, &text);
                                                tab.set("open".to_string());
                                            }
                                        }),
                                ),
                        )
                    })
                    .when(shown.is_empty() && new_passage.is_none(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .gap_2()
                                        .px_4()
                                        .py_10()
                                        .text_center()
                                        .text_size(px(13.0)),
                                )
                                .child(MessageSquareIcon::new().look(Look::new().size_4()))
                                .child(empty_text_of(shows_resolved)),
                        )
                    })
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_2())
                            .role(Role::List)
                            .children(shown.into_iter().map(|thread| {
                                ThreadCard::new(thread.clone())
                                    .key(thread.passage)
                                    .is_active(active() == Some(thread.passage))
                                    .on_focus({
                                        let active = active.clone();
                                        move |passage| active.set(Some(passage))
                                    })
                                    .on_reply({
                                        let thread = thread.clone();
                                        let threads = threads.clone();
                                        move |text: String| {
                                            add_message(&mut threads.write(), thread.passage, &text)
                                        }
                                    })
                                    .on_resolve({
                                        let threads = threads.clone();
                                        move |is_resolved| {
                                            resolve(
                                                &mut threads.write(),
                                                thread.passage,
                                                is_resolved,
                                            )
                                        }
                                    })
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .mt_auto()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(count_of(open.len(), "open comment", None)),
                    ),
            )
    }
}
