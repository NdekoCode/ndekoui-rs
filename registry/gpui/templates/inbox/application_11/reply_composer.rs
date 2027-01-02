use gpui::{Empty, KeyDownEvent};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CircleCheckIcon, SendIcon, UndoIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::EMPTY_SEND_HINT;
use super::draft_card::DraftCard;
use super::session::{DraftStatus, SendStatus, TicketLive};

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .flex()
        .flex_col()
        .rounded(theme().radius_2xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn field_look() -> Look {
    Look::new()
        .using(|look, vars| look.max_h(vars.lh(9.0)).min_h(vars.lh(2.0)))
        .bg(transparent_black())
        .px_1p5()
        .py_1()
        .text_base()
        .line_height(relative(1.5))
        .placeholder(|look| look.text_color(theme().muted_foreground.opacity(0.75)))
        .md(|look| look.text_size(px(13.0)))
}

fn trace_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .mb_2()
        .flex()
        .min_h_7()
        .items_center()
        .gap_1p5()
        .px_1()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY, 300, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

const fn morph_state_of(send: SendStatus) -> MorphState {
    match send {
        SendStatus::Idle => MorphState::Idle,
        SendStatus::Sending => MorphState::Busy,
        SendStatus::Sent => MorphState::Done,
    }
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Send", "Sending", "Sent")
}

fn placeholder_of(draft: DraftStatus) -> &'static str {
    if draft == DraftStatus::Streaming {
        return "The copilot is drafting a reply";
    }
    "Write a reply"
}

#[track_caller]
fn use_nudge_on_refusal(
    window: &mut Window,
    cx: &mut App,
    empty_sends: u32,
    shows_hint: bool,
    hint_id: String,
) {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    use_reactive_effect(
        window,
        cx,
        (empty_sends, shows_hint),
        move |(count, shows_hint)| {
            let is_still = should_reduce_motion();
            let is_refusal = count > 0;
            let can_nudge = is_refusal && shows_hint;
            if !can_nudge || is_still {
                return;
            }
            nudge_script(&hint_id);
        },
    );
}

struct DraftArea {
    key: Key,
    draft: DraftStatus,
    is_active: bool,
    is_insert_pressed: bool,
    on_insert: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_discard: EventHandler<()>,
    on_restore: EventHandler<()>,
}

component!(DraftArea);

impl DraftArea {
    #[track_caller]
    pub fn new(draft: DraftStatus) -> Self {
        Self {
            key: Key::here(),
            draft,
            is_active: false,
            is_insert_pressed: false,
            on_insert: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_discard: Callback::new(|_| {}),
            on_restore: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_insert_pressed(mut self, is_insert_pressed: bool) -> Self {
        self.is_insert_pressed = is_insert_pressed;
        self
    }

    pub fn on_insert(mut self, on_insert: impl Fn(()) + 'static) -> Self {
        self.on_insert = Callback::new(on_insert);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_discard(mut self, on_discard: impl Fn(()) + 'static) -> Self {
        self.on_discard = Callback::new(on_discard);
        self
    }

    pub fn on_restore(mut self, on_restore: impl Fn(()) + 'static) -> Self {
        self.on_restore = Callback::new(on_restore);
        self
    }
}

impl RenderOnce for DraftArea {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            draft,
            is_active,
            is_insert_pressed,
            on_insert,
            on_edit,
            on_discard,
            on_restore,
            ..
        } = self;

        let is_streaming = draft == DraftStatus::Streaming;
        let shows_card = is_streaming || draft == DraftStatus::Ready;
        if shows_card {
            return div()
                .look(Look::new().pb_2())
                .child(
                    DraftCard::new()
                        .is_streaming(is_streaming)
                        .is_active(is_active)
                        .is_insert_pressed(is_insert_pressed)
                        .on_insert(move |event| on_insert.call(event))
                        .on_edit(move |event| on_edit.call(event))
                        .on_discard(move |event| on_discard.call(event)),
                )
                .into_any_element();
        }
        if draft == DraftStatus::Inserted {
            return div()
                .look(trace_look())
                .child(
                    CircleCheckIcon::new().look(
                        Look::new()
                            .text_color(theme().success_foreground)
                            .size_3p5()
                            .flex_shrink_0(),
                    ),
                )
                .child("Draft inserted. Read it through before you send")
                .into_any_element();
        }
        if draft == DraftStatus::Discarded {
            return div()
                .look(trace_look())
                .child("Draft discarded")
                .child(
                    Button::new()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .h_6()
                                .px_1p5(),
                        )
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .data("draft-restore", true)
                        .on_click(move |_| on_restore.call(()))
                        .child(UndoIcon::new().look(Look::new().size_3p5()))
                        .child("Restore"),
                )
                .into_any_element();
        }
        Empty.into_any_element()
    }
}

pub struct ReplyComposer {
    key: Key,
    live: TicketLive,
    draft: DraftStatus,
    shows_send_hint: bool,
    empty_sends: u32,
    is_active: bool,
    is_insert_pressed: bool,
    is_send_pressed: bool,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
    on_insert: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_discard: EventHandler<()>,
    on_restore: EventHandler<()>,
}

component!(ReplyComposer);

#[allow(dead_code)]
impl ReplyComposer {
    #[track_caller]
    pub fn new(live: TicketLive, draft: DraftStatus) -> Self {
        Self {
            key: Key::here(),
            live,
            draft,
            shows_send_hint: false,
            empty_sends: 0,
            is_active: false,
            is_insert_pressed: false,
            is_send_pressed: false,
            on_type: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
            on_insert: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_discard: Callback::new(|_| {}),
            on_restore: Callback::new(|_| {}),
        }
    }

    pub fn shows_send_hint(mut self, shows_send_hint: bool) -> Self {
        self.shows_send_hint = shows_send_hint;
        self
    }

    pub fn empty_sends(mut self, empty_sends: u32) -> Self {
        self.empty_sends = empty_sends;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_insert_pressed(mut self, is_insert_pressed: bool) -> Self {
        self.is_insert_pressed = is_insert_pressed;
        self
    }

    pub fn is_send_pressed(mut self, is_send_pressed: bool) -> Self {
        self.is_send_pressed = is_send_pressed;
        self
    }

    pub fn on_type(mut self, on_type: impl Fn(String) + 'static) -> Self {
        self.on_type = Callback::new(on_type);
        self
    }

    pub fn on_send(mut self, on_send: impl Fn(()) + 'static) -> Self {
        self.on_send = Callback::new(on_send);
        self
    }

    pub fn on_insert(mut self, on_insert: impl Fn(()) + 'static) -> Self {
        self.on_insert = Callback::new(on_insert);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_discard(mut self, on_discard: impl Fn(()) + 'static) -> Self {
        self.on_discard = Callback::new(on_discard);
        self
    }

    pub fn on_restore(mut self, on_restore: impl Fn(()) + 'static) -> Self {
        self.on_restore = Callback::new(on_restore);
        self
    }
}

impl RenderOnce for ReplyComposer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            live,
            draft,
            shows_send_hint,
            empty_sends,
            is_active,
            is_insert_pressed,
            is_send_pressed,
            on_type,
            on_send,
            on_insert,
            on_edit,
            on_discard,
            on_restore,
            ..
        } = self;

        let hint_id = use_id(window, cx);
        use_nudge_on_refusal(window, cx, empty_sends, shows_send_hint, hint_id.clone());
        let send_state = morph_state_of(live.send);
        let send_look = pressed_solid_of(is_send_pressed);
        let is_invalid = shows_send_hint.to_string();
        let placeholder = placeholder_of(draft);
        let send_from_keys = {
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                let has_modifier = modifiers.platform || modifiers.control;
                let is_send_key = html::key_of(&event) == WebKey::Enter && has_modifier;
                if !is_send_key {
                    return;
                }
                prevent_default();
                on_send.call(());
            }
        };

        div()
            .look(shell_look())
            .child(
                AnimatedSize::new().child(
                    DraftArea::new(draft)
                        .is_active(is_active)
                        .is_insert_pressed(is_insert_pressed)
                        .on_insert(move |event| on_insert.call(event))
                        .on_edit(move |event| on_edit.call(event))
                        .on_discard(move |event| on_discard.call(event))
                        .on_restore(move |event| on_restore.call(event)),
                ),
            )
            .child(
                html::textarea()
                    .look(field_look())
                    .data("reply-field", true)
                    .value(live.reply.clone())
                    .rows(2)
                    .aria_label("Reply to the customer")
                    .aria_invalid(is_invalid == "true")
                    .placeholder(placeholder)
                    .on_input(move |event| on_type.call(event.value()))
                    .on_key_down(send_from_keys),
            )
            .child(
                div()
                    .look(Look::new().flex().min_h_7().items_center().gap_2().pt_2())
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().px_1p5())
                            .when(shows_send_hint, |parent| {
                                parent.child(
                                    html::tag()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(EMPTY_SEND_HINT)
                                        .carried(page::shaken(&hint_id)),
                                )
                            })
                            .when(!shows_send_hint, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .hidden()
                                                .items_center()
                                                .gap_1p5()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .at_container(px(448.0), |look| look.flex()),
                                        )
                                        .child(
                                            KbdGroup::new()
                                                .data("aria-hidden", true)
                                                .child(Kbd::new().child("Ctrl"))
                                                .child(Kbd::new().child("Enter")),
                                        )
                                        .child(
                                            div()
                                                .look(Look::new().sr_only())
                                                .child("Control or Command with Enter"),
                                        )
                                        .child("sends"),
                                )
                            }),
                    )
                    .child(
                        MorphButton::new()
                            .look(send_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .data("reply-send", true)
                            .state(send_state)
                            .labels(send_labels())
                            .idle_icon(move || SendIcon::new().into_any_element())
                            .on_click(move |_| on_send.call(())),
                    ),
            )
    }
}

fn nudge_script(id: &str) {
    page::shake(id);
}
