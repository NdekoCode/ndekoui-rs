use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowUpIcon, CircleDashedIcon, LoaderIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::textarea::Textarea;

use super::data::{PROMPT, TILES};
use super::session::TrayStatus;
use super::tile::Tile;

fn tray_line_entry_of(tray_status: TrayStatus) -> &'static str {
    match tray_status {
        TrayStatus::Idle => "Ready for a prompt",
        TrayStatus::Reading => "Reading 3 files",
        TrayStatus::Planned => "Plan ready, 4 steps",
    }
}

fn tray_status_text(tray_status: TrayStatus) -> &'static str {
    match tray_status {
        TrayStatus::Idle => "idle",
        TrayStatus::Reading => "reading",
        TrayStatus::Planned => "planned",
    }
}

struct TrayGlyph {
    key: Key,
    tray: TrayStatus,
}

component!(TrayGlyph);

impl TrayGlyph {
    #[track_caller]
    pub fn new(tray: TrayStatus) -> Self {
        Self {
            key: Key::here(),
            tray,
        }
    }
}

impl RenderOnce for TrayGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tray, .. } = self;

        if tray == TrayStatus::Planned {
            return DrawnCheck::new()
                .tone(DrawnCheckTone::Success)
                .entrance(DrawnCheckEntrance::Draw)
                .into_any_element();
        }
        if tray == TrayStatus::Reading {
            return LoaderIcon::new()
                .look(
                    Look::new()
                        .text_color(theme().info_foreground)
                        .size_4()
                        .animate(Animation::Spin),
                )
                .into_any_element();
        }
        CircleDashedIcon::new()
            .look(Look::new().size_4())
            .into_any_element()
    }
}

pub struct PromptTile {
    key: Key,
    prompt: String,
    tray: TrayStatus,
    is_send_pressed: bool,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
}

component!(PromptTile);

#[allow(dead_code)]
impl PromptTile {
    #[track_caller]
    pub fn new(tray: TrayStatus) -> Self {
        Self {
            key: Key::here(),
            prompt: String::new(),
            tray,
            is_send_pressed: false,
            on_type: Callback::new(|_| {}),
            on_send: Callback::new(|_| {}),
        }
    }

    pub fn prompt(mut self, prompt: impl Into<String>) -> Self {
        self.prompt = prompt.into();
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
}

impl RenderOnce for PromptTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            prompt,
            tray,
            is_send_pressed,
            on_type,
            on_send,
            ..
        } = self;

        let is_empty = prompt.trim().to_string().is_empty();
        let line = tray_line_entry_of(tray);
        let copy = &TILES.prompt;
        let look = cn([
            Look::new().absolute().right_2().bottom_2(),
            pressed_solid_of(is_send_pressed),
        ]);
        let swap_key = tray_status_text(tray);
        let send_on_enter = {
            let is_empty = is_empty.clone();
            let on_send = on_send.clone();
            move |event: KeyDownEvent| {
                let is_enter = html::key_of(&event).to_string() == "Enter";
                let is_plain = !event.keystroke.modifiers.shift;
                let has_text = !is_empty;
                if is_enter && is_plain && has_text {
                    prevent_default();
                    on_send.call(());
                }
            }
        };
        Tile::new(copy).child(
            div()
                .look(Look::new().flex().flex_col().gap_2())
                .child(
                    div()
                        .look(Look::new().relative())
                        .child(
                            Textarea::new()
                                .look(Look::new().min_h_24().pr_12().text_size(px(13.0)))
                                .rows(3)
                                .value(prompt)
                                .placeholder(PROMPT.placeholder)
                                .aria_label(PROMPT.label)
                                .on_value_change(move |event: String| on_type.call(event.clone()))
                                .on_key_down(send_on_enter),
                        )
                        .child(
                            Button::new()
                                .look(look)
                                .r#type("button")
                                .size(ButtonSize::IconSm)
                                .aria_label("Send the prompt")
                                .disabled(is_empty)
                                .on_click(move |_| on_send.call(()))
                                .child(ArrowUpIcon::new()),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .flex()
                                .h_6()
                                .items_center()
                                .px_1()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .aria_label("Status")
                        .child(Swap::new().swap_key(swap_key).content(move || {
                            div()
                                .look(Look::new().flex().items_center().gap_1p5())
                                .child(TrayGlyph::new(tray))
                                .child(div().child(line))
                        })),
                ),
        )
    }
}
