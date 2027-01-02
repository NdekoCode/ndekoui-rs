use ndekoui_gpui::html;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::input::Input;

use super::model::Status;

fn variant_of_status(status: Status) -> BadgeVariant {
    match status {
        Status::Working => BadgeVariant::Success,
        Status::Idle | Status::Returning | Status::Charging => BadgeVariant::Secondary,
        Status::Held => BadgeVariant::Warning,
        Status::Blocked => BadgeVariant::Destructive,
    }
}

fn level_look_of(battery: u32) -> Look {
    match battery {
        0..=19 => Look::new().bg(theme().destructive),
        20..=39 => Look::new().bg(theme().warning),
        _ => Look::new().bg(theme().foreground.opacity(0.5)),
    }
}

fn level_style_of(battery: u32) -> Look {
    Look::new().w(relative(battery as f32 / 100.0))
}

pub struct StatusBadge {
    key: Key,
    status: Status,
}

component!(StatusBadge);

#[allow(dead_code)]
impl StatusBadge {
    #[track_caller]
    pub fn new(status: Status) -> Self {
        Self {
            key: Key::here(),
            status,
        }
    }
}

impl RenderOnce for StatusBadge {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { status, .. } = self;

        Badge::new()
            .variant(variant_of_status(status))
            .child(status.label())
    }
}

pub struct BatteryMeter {
    key: Key,
    battery: u32,
}

component!(BatteryMeter);
ndekoui_gpui::default_new!(BatteryMeter);

#[allow(dead_code)]
impl BatteryMeter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            battery: 0,
        }
    }

    pub fn battery(mut self, battery: u32) -> Self {
        self.battery = battery;
        self
    }
}

impl RenderOnce for BatteryMeter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { battery, .. } = self;

        div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.1))
                            .h_1p5()
                            .w_8()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .data("aria-hidden", true)
                    .child(div().look(cn([
                        cn([
                            Look::new().block().h_full().rounded_full(),
                            level_look_of(battery),
                        ]),
                        level_style_of(battery),
                    ]))),
            )
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_8()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(div().look(Look::new().sr_only()).child("Battery "))
                    .child(format!("{battery}%")),
            )
    }
}

pub struct SearchField {
    key: Key,
    label: &'static str,
    value: String,
    on_change: EventHandler<String>,
}

component!(SearchField);
ndekoui_gpui::default_new!(SearchField);

#[allow(dead_code)]
impl SearchField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: String::new(),
            on_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(String) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            on_change,
            ..
        } = self;

        div()
            .look(Look::new().relative().w_full().min_w_0())
            .child(
                SearchIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .pointer_events_none()
                        .absolute()
                        .left_2p5()
                        .top_1_2()
                        .z(10)
                        .size_3p5()
                        .translate_y(relative(-0.5)),
                ),
            )
            .child(
                Input::new()
                    .look(Look::new().pl_8())
                    .r#type("search")
                    .aria_label(label)
                    .placeholder(label)
                    .value(value)
                    .on_value_change(move |text: String| on_change.call(text)),
            )
    }
}

pub struct EmptyList {
    key: Key,
    title: &'static str,
    line: &'static str,
    action: &'static str,
    on_action: EventHandler<()>,
}

component!(EmptyList);
ndekoui_gpui::default_new!(EmptyList);

#[allow(dead_code)]
impl EmptyList {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            action: "",
            on_action: Callback::new(|_| {}),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn action(mut self, action: &'static str) -> Self {
        self.action = action;
        self
    }

    pub fn on_action(mut self, on_action: impl Fn(()) + 'static) -> Self {
        self.on_action = Callback::new(on_action);
        self
    }
}

impl RenderOnce for EmptyList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title,
            line,
            action,
            on_action,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap_1()
                    .px_6()
                    .py_12()
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w_72()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(line),
            )
            .child(
                Button::new()
                    .look(Look::new().mt_3())
                    .variant(ButtonVariant::Outline)
                    .on_click(move |_| on_action.call(()))
                    .child(action),
            )
    }
}
