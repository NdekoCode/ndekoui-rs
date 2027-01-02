pub mod composer;
pub mod conversation;
pub mod data;
pub mod dom;
pub mod message_row;
pub mod model;
pub mod parts;
pub mod sidebar;
pub mod store;
pub mod thread_panel;
pub mod voice_bubble;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_interval, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::composer::close_thread;
use self::conversation::Conversation;
use self::dom::{focus_later, has_command};
use self::model::first_chat;
use self::sidebar::Sidebar;
use self::store::{Store, act};
use self::thread_panel::ThreadPanel;

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 250;

const TICK_SECONDS: f64 = 0.25;

const REPLY_MS: u64 = 2200;

fn root_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .container()
        .h(vh(100.0))
        .min_h(rems(40.0))
        .w_full()
}

fn shown_when(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().flex();
    }
    Look::new().hidden()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn press_shortcut(store: Store, key: &str, is_alt: bool) -> bool {
    match (key, is_alt) {
        ("ArrowUp", true) => act(store, |chat| chat.step_room(false)),
        ("ArrowDown", true) => act(store, |chat| chat.step_room(true)),
        ("/", false) => focus_later("[data-chat-search]"),
        _ => return false,
    }
    true
}

pub struct App04 {
    key: Key,
}

component!(App04);
ndekoui_gpui::default_new!(App04);

#[allow(dead_code)]
impl App04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_chat);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let is_ticking = use_memo(window, cx, {
            let store = store.clone();
            move || {
                let chat = store.read();
                chat.is_playing || chat.recording.is_some()
            }
        });
        let awaited = use_memo(window, cx, {
            let store = store.clone();
            move || store.read().awaited
        });
        let is_narrow = narrow.is_narrow();
        let is_chatting = store.read().is_chatting;
        let thread = store.read().thread;
        let is_sheet_shown = is_narrow && is_chatting && thread.is_some();
        let message = store.read().message.clone();

        use_cleanup_effect(window, cx, {
            let store = store.clone();
            move || {
                if !is_ticking() {
                    return;
                }
                let beat = {
                    let store = store.clone();
                    move || act(store, |chat| chat.tick(TICK_SECONDS))
                };
                let timer = start_interval(beat, TICK_MS);
                on_cleanup(move || timer.clear());
            }
        });
        use_cleanup_effect(window, cx, {
            let store = store.clone();
            move || {
                if awaited().is_none() {
                    return;
                }
                let receive = {
                    let store = store.clone();
                    move || act(store, |chat| chat.receive())
                };
                let timer = start_timeout(receive, REPLY_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                if has_command(&event) {
                    return;
                }
                let is_alt = event.keystroke.modifiers.alt;
                if press_shortcut(store, &html::key_of(&event).to_string(), is_alt) {
                    prevent_default();
                }
            }
        };

        html::tag()
            .look(root_look())
            .tabindex(-1)
            .on_key_down(press)
            .child(
                div()
                    .look(Look::new().relative().flex().h_full().overflow_hidden())
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_w_0().flex_1())
                            .inert(inert_of(is_sheet_shown).is_some())
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .bg(theme().sidebar)
                                            .w_full()
                                            .flex_shrink_0()
                                            .at_container(px(896.0), |look| {
                                                look.flex().w(rems(15.0))
                                            }),
                                        shown_when(!is_chatting),
                                    ]))
                                    .role(Role::Complementary)
                                    .aria_label("Channels and people")
                                    .child(Sidebar::new(store)),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .flex_col()
                                            .at_container(px(896.0), |look| look.flex()),
                                        shown_when(is_chatting),
                                    ]))
                                    .role(Role::Main)
                                    .children(Conversation::new(store).roots(window, cx)),
                            )
                            .when_some(thread.filter(|_| !is_narrow), |element, parent| {
                                element.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.015))
                                                .flex()
                                                .w_80()
                                                .flex_shrink_0()
                                                .flex_col()
                                                .transition(Moves::OPACITY, 200, Curve::Default)
                                                .below_container(px(896.0), |look| look.hidden())
                                                .starting(|look| look.opacity(0.0)),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Thread")
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .h(rems(3.5))
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .justify_between()
                                                        .px_4(),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_sm()
                                                                .line_height(rems(1.25))
                                                                .font_weight(FontWeight::SEMIBOLD),
                                                        )
                                                        .child("Thread"),
                                                )
                                                .child(
                                                    Button::new()
                                                        .variant(ButtonVariant::Ghost)
                                                        .size(ButtonSize::IconSm)
                                                        .aria_label("Close the thread")
                                                        .on_click({
                                                            let store = store.clone();
                                                            move |_| close_thread(store)
                                                        })
                                                        .child(XIcon::new()),
                                                ),
                                        )
                                        .children(
                                            ThreadPanel::new(store)
                                                .parent(parent)
                                                .roots(window, cx),
                                        ),
                                )
                            }),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("thread")
                            .label("Thread")
                            .close_label("Close the thread")
                            .side(InlineSheetSide::Bottom)
                            .is_open(is_sheet_shown)
                            .panel_look(Look::new().bg(theme().background).h(relative(0.85)).p_1())
                            .on_close({
                                let store = store.clone();
                                move |()| close_thread(store)
                            })
                            .when_some(thread.filter(|_| is_sheet_shown), |element, parent| {
                                element.children(
                                    ThreadPanel::new(store).parent(parent).roots(window, cx),
                                )
                            }),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(narrow.probe())
    }
}
