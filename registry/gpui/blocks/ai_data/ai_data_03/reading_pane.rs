use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ArrowLeftIcon, ArrowRightIcon, BookOpenIcon, CheckIcon, RefreshCwIcon, SendIcon, UndoIcon,
};
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::streamed_text::StreamedInk;
use crate::components::ui::textarea::Textarea;

use super::data::{Conversation, ME, TopicId, WRITER, articles_of, topic_label_of};
use super::session::{ConversationLive, SendStatus, draft_of};

const WORD_MS: u32 = 40;

fn source_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .h_6()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .pl_2()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

fn back_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .ml_neg_1p5()
        .flex_shrink_0()
        .at_container(px(768.0), |look| look.hidden())
}

fn heading_look() -> Look {
    Look::new()
        .rounded(theme().radius_sm)
        .text_sm()
        .line_height(rems(1.75))
        .font_weight(FontWeight::MEDIUM)
        .balance()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn message_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .rounded(theme().radius_2xl)
        .rounded_bl(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_size(px(13.0))
        .line_height(relative(1.625))
}

fn sent_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .max_w(relative(0.85))
        .rounded(theme().radius_2xl)
        .rounded_br(theme().radius_md)
        .px_3p5()
        .py_2()
        .text_size(px(13.0))
        .line_height(relative(1.625))
        .whitespace_normal()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn send_state_of(status: SendStatus) -> MorphState {
    match status {
        SendStatus::Open => MorphState::Idle,
        SendStatus::Sending => MorphState::Busy,
        SendStatus::Handled => MorphState::Done,
    }
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Sent")
}

fn topic_variant_of(topic: TopicId) -> BadgeVariant {
    if topic == TopicId::Urgent {
        return BadgeVariant::Destructive;
    }
    BadgeVariant::Secondary
}

fn version_line_of(conversation: &Conversation, live: &ConversationLive) -> String {
    if live.edited.is_some() {
        return String::from("Edited by you");
    }
    let number = live.variant + 1;
    let count = conversation.drafts.len();
    format!("Draft {number} of {count}")
}

fn editing_text_of(live: &ConversationLive) -> String {
    let editing = live.editing.clone();
    editing.unwrap_or_default()
}

struct DraftCard {
    key: Key,
    conversation: &'static Conversation,
    live: ConversationLive,
    is_streaming: bool,
    pressed: Option<&'static str>,
    on_send: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_type: EventHandler<String>,
    on_save: EventHandler<()>,
    on_cancel: EventHandler<()>,
    on_regenerate: EventHandler<()>,
}

component!(DraftCard);

impl DraftCard {
    #[track_caller]
    pub fn new(conversation: &'static Conversation, live: ConversationLive) -> Self {
        Self {
            key: Key::here(),
            conversation,
            live,
            is_streaming: false,
            pressed: None,
            on_send: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_type: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
            on_regenerate: Callback::new(|_| {}),
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(()) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }
}

impl RenderOnce for DraftCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            conversation,
            live,
            is_streaming,
            pressed,
            on_send,
            on_edit,
            on_type,
            on_save,
            on_cancel,
            on_regenerate,
            ..
        } = self;

        let field_id = use_id(window, cx);
        let label_for = field_id.clone();
        let is_editing = live.editing.is_some();
        let is_sending = live.status == SendStatus::Sending;
        let editing_text = editing_text_of(&live);
        let is_empty = editing_text.trim().is_empty();
        let version_line = version_line_of(conversation, &live);
        let draft = draft_of(conversation, &live);
        let send_state = send_state_of(live.status);
        let sources = articles_of(conversation);
        let is_send_pressed = pressed == Some("send");
        let send_look = pressed_solid_of(is_send_pressed);
        let is_edit_pressed = pressed == Some("edit");
        let edit_look = pressed_quiet_of(is_edit_pressed);
        let is_regenerate_pressed = pressed == Some("regenerate");
        let regenerate_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_regenerate_pressed),
        ]);
        let is_save_pressed = pressed == Some("save");
        let save_look = pressed_solid_of(is_save_pressed);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3p5(),
            )
            .role(Role::Region)
            .aria_label("Draft reply")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        MeshTile::new()
                            .seed(WRITER.name)
                            .color(series_color_of(WRITER.series)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("Draft by {}", WRITER.name)),
                    )
                    .child(
                        Swap::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .swap_key(version_line.clone())
                            .content(move || version_line.clone()),
                    ),
            )
            .when(!is_editing, |parent| {
                parent.children([live.rewrites].into_iter().map(|rewrites| {
                    div()
                        .id(rewrites.to_string())
                        .look(
                            Look::new()
                                .text_size(px(13.0))
                                .line_height(relative(1.625))
                                .whitespace_normal(),
                        )
                        .child(
                            StreamedInk::new()
                                .text(draft.clone())
                                .is_streaming(is_streaming)
                                .word_ms(WORD_MS),
                        )
                }))
            })
            .when(is_editing, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_col().gap_1p5())
                        .child(
                            html::label()
                                .look(Look::new().sr_only())
                                .r#for(label_for)
                                .child(format!("Reply to {}", conversation.customer)),
                        )
                        .child(
                            Textarea::new()
                                .id(field_id)
                                .data("draft-field", true)
                                .value(editing_text)
                                .on_value_change(move |text: String| on_type.call(text)),
                        ),
                )
            })
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .aria_label("Sources")
                    .children(sources.into_iter().map(|article| {
                        div()
                            .id(article.id.to_string())
                            .look(source_look())
                            .child(
                                BookOpenIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .size_3p5()
                                        .flex_shrink_0(),
                                ),
                            )
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate())
                                    .child(article.title),
                            )
                    })),
            )
            .when(!is_editing, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            MorphButton::new()
                                .look(send_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .data("send", true)
                                .state(send_state)
                                .labels(send_labels())
                                .idle_icon(move || SendIcon::new().into_any_element())
                                .on_click(move |_| on_send.call(())),
                        )
                        .child(
                            Button::new()
                                .look(edit_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .data("edit", true)
                                .disabled(is_sending)
                                .on_click(move |_| on_edit.call(()))
                                .child("Edit"),
                        )
                        .child(
                            Button::new()
                                .look(regenerate_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .disabled(is_sending)
                                .on_click(move |_| on_regenerate.call(()))
                                .child(RefreshCwIcon::new())
                                .child("Regenerate"),
                        ),
                )
            })
            .when(is_editing, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_2())
                        .child(
                            Button::new()
                                .look(save_look)
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .disabled(is_empty)
                                .focusable_when_disabled(true)
                                .on_click(move |_| on_save.call(()))
                                .child("Save draft"),
                        )
                        .child(
                            Button::new()
                                .r#type("button")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .on_click(move |_| on_cancel.call(()))
                                .child("Cancel"),
                        ),
                )
            })
    }
}

struct Handled {
    key: Key,
    has_next: bool,
    on_reopen: EventHandler<()>,
    on_next: EventHandler<()>,
}

component!(Handled);

impl Handled {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            has_next: false,
            on_reopen: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn has_next(mut self, has_next: bool) -> Self {
        self.has_next = has_next;
        self
    }

    pub fn on_reopen(mut self, on_reopen: impl Fn(()) + 'static) -> Self {
        self.on_reopen = Callback::new(on_reopen);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderOnce for Handled {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            has_next,
            on_reopen,
            on_next,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_wrap().items_center().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .items_center()
                            .gap_1p5()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        CheckIcon::new().look(
                            Look::new()
                                .text_color(theme().success_foreground)
                                .size_3p5()
                                .flex_shrink_0(),
                        ),
                    )
                    .child("Handled. Your reply is in the thread"),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .r#type("button")
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .data("reopen", true)
                    .on_click(move |_| on_reopen.call(()))
                    .child(UndoIcon::new())
                    .child("Reopen"),
            )
            .when(has_next, |parent| {
                parent.child(
                    Button::new()
                        .r#type("button")
                        .size(ButtonSize::Sm)
                        .data("next", true)
                        .on_click(move |_| on_next.call(()))
                        .child("Next conversation")
                        .child(ArrowRightIcon::new()),
                )
            })
    }
}

pub struct ReadingPane {
    key: Key,
    conversation: &'static Conversation,
    live: ConversationLive,
    is_streaming: bool,
    has_next: bool,
    pressed: Option<&'static str>,
    on_back: EventHandler<()>,
    on_send: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_type: EventHandler<String>,
    on_save: EventHandler<()>,
    on_cancel: EventHandler<()>,
    on_regenerate: EventHandler<()>,
    on_reopen: EventHandler<()>,
    on_next: EventHandler<()>,
}

component!(ReadingPane);

#[allow(dead_code)]
impl ReadingPane {
    #[track_caller]
    pub fn new(conversation: &'static Conversation, live: ConversationLive) -> Self {
        Self {
            key: Key::here(),
            conversation,
            live,
            is_streaming: false,
            has_next: false,
            pressed: None,
            on_back: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_type: Callback::new(|_| {}),
            on_save: Callback::new(|_| {}),
            on_cancel: Callback::new(|_| {}),
            on_regenerate: Callback::new(|_| {}),
            on_reopen: Callback::new(|_| {}),
            on_next: Callback::new(|_| {}),
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn has_next(mut self, has_next: bool) -> Self {
        self.has_next = has_next;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_back(mut self, on_back: impl Fn(()) + 'static) -> Self {
        self.on_back = Callback::new(on_back);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_regenerate(mut self, on_regenerate: impl Fn(()) + 'static) -> Self {
        self.on_regenerate = Callback::new(on_regenerate);
        self
    }

    pub fn on_reopen(mut self, on_reopen: impl Fn(()) + 'static) -> Self {
        self.on_reopen = Callback::new(on_reopen);
        self
    }

    pub fn on_next(mut self, on_next: impl Fn(()) + 'static) -> Self {
        self.on_next = Callback::new(on_next);
        self
    }
}

impl RenderOnce for ReadingPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            conversation,
            live,
            is_streaming,
            has_next,
            pressed,
            on_back,
            on_send,
            on_edit,
            on_type,
            on_save,
            on_cancel,
            on_regenerate,
            on_reopen,
            on_next,
            ..
        } = self;

        let heading_id = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let row_presence = row_presence_of(should_reduce_motion());
        let is_handled = live.status == SendStatus::Handled;
        let has_sent = live.sent.is_some();
        let presence = use_presence(window, cx, has_sent, row_presence);
        let kept_sent = use_hook(window, cx, || CopyValue::new(String::new()));
        if let Some(text) = &live.sent {
            kept_sent.set(text.clone());
        }
        let shown_sent = kept_sent.cloned();
        let is_back_pressed = pressed == Some("back");
        let own_back_look = cn([back_look(), pressed_quiet_of(is_back_pressed)]);
        let byline = format!("{}, {}", conversation.customer, conversation.company);
        let received = format!("{} ago", conversation.received_ago);
        let topic_label = topic_label_of(conversation.topic);
        div()
            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_2())
                    .child(
                        Button::new()
                            .look(own_back_look)
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .data("back", true)
                            .aria_label("Back to the conversations")
                            .on_click(move |_| on_back.call(()))
                            .child(ArrowLeftIcon::new()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                            .child(
                                html::tag()
                                    .look(heading_look())
                                    .id(heading_id)
                                    .data("pane-heading", true)
                                    .tabindex(-1)
                                    .child(conversation.subject),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        CompanyMark::new()
                                            .seed(conversation.company)
                                            .size(CompanyMarkSize::Sm),
                                    )
                                    .child(div().look(Look::new().truncate()).child(byline)),
                            ),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().mt_1())
                            .variant(topic_variant_of(conversation.topic))
                            .child(topic_label),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(Look::new().flex().items_end().gap_2().pb_3())
                            .child(
                                Avatar::new()
                                    .look(Look::new().size_7())
                                    .seed(conversation.customer),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().max_w(relative(0.85)).flex_col().gap_1(),
                                    )
                                    .child(div().look(message_look()).child(conversation.message))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .pl_1()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(received),
                                    ),
                            ),
                    )
                    .when(presence.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().mx_neg_1().overflow_hidden().px_1(),
                                    presence.look(),
                                ]))
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .items_end()
                                                .justify_end()
                                                .gap_2()
                                                .pb_3(),
                                        )
                                        .child(div().look(sent_look()).child(shown_sent))
                                        .child(
                                            Avatar::new().look(Look::new().size_7()).seed(ME.name),
                                        ),
                                )
                                .carried(presence),
                        )
                    }),
            )
            .child(
                AnimatedSize::new()
                    .when(!is_handled, |parent| {
                        parent.child(
                            DraftCard::new(conversation, live.clone())
                                .is_streaming(is_streaming)
                                .pressed(pressed)
                                .on_send(move |event| on_send.call(event))
                                .on_edit(move |event| on_edit.call(event))
                                .on_type(move |event| on_type.call(event))
                                .on_save(move |event| on_save.call(event))
                                .on_cancel(move |event| on_cancel.call(event))
                                .on_regenerate(move |event| on_regenerate.call(event)),
                        )
                    })
                    .when(is_handled, |parent| {
                        parent.child(
                            Handled::new()
                                .has_next(has_next)
                                .on_reopen(move |event| on_reopen.call(event))
                                .on_next(move |event| on_next.call(event)),
                        )
                    }),
            )
    }
}
