use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{ArrowUpIcon, MicIcon, TrashIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{control, html};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;

use super::dom::{focus_later, hold_typing};
use super::model::{Place, clock_of};
use super::store::{Store, act};

fn box_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .items_end()
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1p5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .has_focus_visible(|look| look.ring_color(theme().ring))
}

fn field_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .max_h_40()
        .min_w_0()
        .px_2()
        .py_1()
        .text_size(px(15.0))
        .line_height(rems(1.5))
        .whitespace_normal()
}

pub const ROOM_FIELD: &str = "[data-composer=\"room\"]";

pub const THREAD_FIELD: &str = "[data-composer=\"thread\"]";

fn field_label_of(place: Place) -> &'static str {
    match place {
        Place::Room => "Message",
        Place::Thread => "Reply in this thread",
    }
}

pub fn close_thread(store: Store) {
    act(store, |chat| chat.thread = None);
    focus_later(ROOM_FIELD);
}

fn start_voice(store: Store) {
    act(store, |chat| chat.start_voice());
    focus_later("[aria-label=\"Send this voice message\"]");
}

fn drop_voice(store: Store) {
    act(store, |chat| chat.recording = None);
    focus_later(ROOM_FIELD);
}

fn send_voice(store: Store) {
    act(store, |chat| chat.send_voice());
    focus_later(ROOM_FIELD);
}

fn mark_of(place: Place) -> &'static str {
    match place {
        Place::Room => "room",
        Place::Thread => "thread",
    }
}

struct VoiceRecorder {
    key: Key,
    store: Store,
    seconds: f64,
}

component!(VoiceRecorder);

impl VoiceRecorder {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            seconds: 0.0,
        }
    }

    pub fn seconds(mut self, seconds: f64) -> Self {
        self.seconds = seconds;
        self
    }
}

impl RenderOnce for VoiceRecorder {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { store, seconds, .. } = self;

        div()
            .look(box_look())
            .role(Role::Group)
            .aria_label("Voice message")
            .child(
                Button::new()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Delete this voice message")
                    .on_click({
                        let store = store.clone();
                        move |_| drop_voice(store)
                    })
                    .child(TrashIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .min_w_0()
                            .flex_1()
                            .items_center()
                            .gap_3()
                            .px_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().destructive)
                                    .size_2()
                                    .flex_shrink_0()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true),
                    )
                    .child(
                        div()
                            .look(Look::new().w_9().text_size(px(13.0)).tabular())
                            .role(Role::Timer)
                            .child(clock_of(seconds)),
                    )
                    .child(
                        LevelBars::new()
                            .look(Look::new().h_5().min_w_0().flex_1().overflow_hidden())
                            .is_active(true)
                            .count(24),
                    ),
            )
            .child(
                Button::new()
                    .size(ButtonSize::IconSm)
                    .aria_label("Send this voice message")
                    .on_click(move |_| send_voice(store))
                    .child(ArrowUpIcon::new()),
            )
    }
}

pub struct Composer {
    key: Key,
    store: Store,
    place: Place,
    placeholder: String,
}

component!(Composer);

#[allow(dead_code)]
impl Composer {
    #[track_caller]
    pub fn new(store: Store, place: Place) -> Self {
        Self {
            key: Key::here(),
            store,
            place,
            placeholder: String::new(),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }
}

impl RenderOnce for Composer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            place,
            placeholder,
            ..
        } = self;

        let draft = store.read().draft(place);
        let recording = store.read().recording;
        let is_empty = draft.trim().is_empty();
        let is_room = place == Place::Room;
        let send = {
            let place = place.clone();
            let store = store.clone();
            move || {
                act(store, |chat| {
                    chat.send(place);
                });
            }
        };
        let press = {
            let place = place.clone();
            let send = send.clone();
            let store = store.clone();
            move |event: KeyDownEvent| {
                let modifiers = event.keystroke.modifiers;
                if !modifiers.alt {
                    hold_typing(&event);
                }
                let is_writing = modifiers.shift || html::is_composing(&event);
                let sends = html::key_of(&event) == WebKey::Enter && !is_writing;
                let closes = html::key_of(&event) == WebKey::Escape && place == Place::Thread;
                if closes {
                    close_thread(store);
                }
                if sends {
                    prevent_default();
                    send();
                }
            }
        };
        if let Some(seconds) = recording.filter(|_| is_room) {
            return VoiceRecorder::new(store)
                .seconds(seconds)
                .into_any_element();
        }
        control::form(
            move |_| {
                prevent_default();
                send();
            },
            div()
                .look(box_look())
                .child(
                    div()
                        .look(Look::new().grid().min_w_0().flex_1().overflow_y_scroll())
                        .child(
                            div()
                                .look(cn([field_look(), Look::new().invisible()]))
                                .data("aria-hidden", true)
                                .child(format!("{draft} ")),
                        )
                        .child(
                            html::textarea()
                                .look(cn([
                                    field_look(),
                                    Look::new()
                                        .h_full()
                                        .w_full()
                                        .bg(transparent_black())
                                        .placeholder(|look| {
                                            look.text_color(theme().muted_foreground)
                                        }),
                                ]))
                                .data(format!("composer={}", mark_of(place)), true)
                                .rows(1)
                                .aria_label(field_label_of(place))
                                .placeholder(placeholder)
                                .value(draft)
                                .on_input({
                                    let store = store.clone();
                                    move |event| act(store, |chat| chat.write(place, event.value()))
                                })
                                .on_key_down(press),
                        ),
                )
                .when(is_room, |parent| {
                    parent.child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Record a voice message")
                            .on_click(move |_| start_voice(store))
                            .child(MicIcon::new()),
                    )
                })
                .child(
                    Button::new()
                        .r#type("submit")
                        .size(ButtonSize::IconSm)
                        .disabled(is_empty)
                        .aria_label("Send")
                        .child(ArrowUpIcon::new()),
                ),
        )
        .into_any_element()
    }
}
