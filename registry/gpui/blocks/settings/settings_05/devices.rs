use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{LaptopIcon, MonitorIcon, SmartphoneIcon, TabletIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::data::{DeviceKind, SignedInDevice};
use super::session::devices_word_of;
use super::settings_frame::surface_look;

fn device_icon_of(kind: DeviceKind) -> AnyElement {
    match kind {
        DeviceKind::Laptop => LaptopIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        DeviceKind::Phone => SmartphoneIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        DeviceKind::Desktop => MonitorIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        DeviceKind::Tablet => TabletIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn device_id_of(device: &SignedInDevice) -> &'static str {
    device.id
}

struct DeviceRow {
    key: Key,
    device: SignedInDevice,
    pressed: Option<&'static str>,
    on_sign_out: EventHandler<&'static str>,
}

component!(DeviceRow);

impl DeviceRow {
    #[track_caller]
    pub fn new(device: SignedInDevice) -> Self {
        Self {
            key: Key::here(),
            device,
            pressed: None,
            on_sign_out: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_sign_out(mut self, on_sign_out: impl Fn(&'static str) + 'static) -> Self {
        self.on_sign_out = Callback::new(on_sign_out);
        self
    }
}

impl RenderOnce for DeviceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            device,
            pressed,
            on_sign_out,
            ..
        } = self;

        let press_key = format!("sign-out-{}", device.id);
        let is_pressed = pressed == Some(press_key.as_str());
        let sign_out_look = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_pressed),
        ]);
        let is_other = !device.is_this_device;
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_3()
                    .gap_y_2()
                    .px_4()
                    .py_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(device_icon_of(device.kind)),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .flex_basis(rems(11.0))
                            .flex_col()
                            .gap_0p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_x_2()
                                    .gap_y_1()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().min_w_0()).child(device.device))
                            .when(device.is_this_device, |parent| {
                                parent.child(Badge::new().child("This device"))
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(format!("{} · {}", device.place, device.last_active)),
                    ),
            )
            .when(is_other, |parent| {
                parent.child(
                    Button::new()
                        .look(sign_out_look)
                        .r#type("button")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .data(format!("sign-out={}", device.id), true)
                        .on_click(move |_| on_sign_out.call(device.id))
                        .child("Sign out"),
                )
            })
    }
}

struct SignOutAllConfirm {
    key: Key,
    count: usize,
    on_cancel: EventHandler<()>,
    on_confirm: EventHandler<()>,
}

component!(SignOutAllConfirm);

impl SignOutAllConfirm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            count: 0,
            on_cancel: Callback::new(|_| {}),
            on_confirm: Callback::new(|_| {}),
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_cancel(mut self, on_cancel: impl Fn(()) + 'static) -> Self {
        self.on_cancel = Callback::new(on_cancel);
        self
    }

    pub fn on_confirm(mut self, on_confirm: impl Fn(()) + 'static) -> Self {
        self.on_confirm = Callback::new(on_confirm);
        self
    }
}

impl RenderOnce for SignOutAllConfirm {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            count,
            on_cancel,
            on_confirm,
            ..
        } = self;

        let devices_word = devices_word_of(count);
        let cancel_on_escape = {
            let on_cancel = on_cancel.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event).to_string();
                if key != "Escape" {
                    return;
                }
                prevent_default();
                on_cancel.call(());
            }
        };
        html::tag()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.03))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_4()
                    .gap_y_2()
                    .px_4()
                    .py_3(),
            )
            .role(Role::Group)
            .aria_label("Sign out of every other device")
            .on_key_down(cancel_on_escape)
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .flex_basis(rems(14.0))
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                            .child(format!("Sign out of {devices_word}?")),
                    )
                    .child(" Each one asks for a new sign-in."),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .data("sign-out-cancel", true)
                            .on_click(move |_| on_cancel.call(()))
                            .child("Cancel"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .variant(ButtonVariant::Destructive)
                            .size(ButtonSize::Sm)
                            .on_click(move |_| on_confirm.call(()))
                            .child("Sign out all"),
                    ),
            )
    }
}

struct DeviceItem {
    key: Key,
    device: SignedInDevice,
    presence: PresenceRow,
    motion: PresenceMotion,
    pressed: Option<&'static str>,
    on_sign_out: EventHandler<&'static str>,
}

component!(DeviceItem);

impl DeviceItem {
    #[track_caller]
    pub fn new(device: SignedInDevice, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            device,
            presence,
            motion,
            pressed: None,
            on_sign_out: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_sign_out(mut self, on_sign_out: impl Fn(&'static str) + 'static) -> Self {
        self.on_sign_out = Callback::new(on_sign_out);
        self
    }
}

impl RenderOnce for DeviceItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            device,
            presence,
            motion,
            pressed,
            on_sign_out,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                DeviceRow::new(device)
                    .pressed(pressed)
                    .on_sign_out(move |event| on_sign_out.call(event)),
            )
            .carried(presence)
    }
}

pub struct DeviceList {
    key: Key,
    devices: Vec<SignedInDevice>,
    other_count: usize,
    is_confirming_all: bool,
    pressed: Option<&'static str>,
    on_sign_out: EventHandler<&'static str>,
    on_cancel_all: EventHandler<()>,
    on_confirm_all: EventHandler<()>,
}

component!(DeviceList);

#[allow(dead_code)]
impl DeviceList {
    #[track_caller]
    pub fn new(devices: Vec<SignedInDevice>) -> Self {
        Self {
            key: Key::here(),
            devices,
            other_count: 0,
            is_confirming_all: false,
            pressed: None,
            on_sign_out: Callback::new(|_| {}),
            on_cancel_all: Callback::new(|_| {}),
            on_confirm_all: Callback::new(|_| {}),
        }
    }

    pub fn other_count(mut self, other_count: usize) -> Self {
        self.other_count = other_count;
        self
    }

    pub fn is_confirming_all(mut self, is_confirming_all: bool) -> Self {
        self.is_confirming_all = is_confirming_all;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_sign_out(mut self, on_sign_out: impl Fn(&'static str) + 'static) -> Self {
        self.on_sign_out = Callback::new(on_sign_out);
        self
    }

    pub fn on_cancel_all(mut self, on_cancel_all: impl Fn(()) + 'static) -> Self {
        self.on_cancel_all = Callback::new(on_cancel_all);
        self
    }

    pub fn on_confirm_all(mut self, on_confirm_all: impl Fn(()) + 'static) -> Self {
        self.on_confirm_all = Callback::new(on_confirm_all);
        self
    }
}

impl RenderOnce for DeviceList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            devices,
            other_count,
            is_confirming_all,
            pressed,
            on_sign_out,
            on_cancel_all,
            on_confirm_all,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let list = use_presence_list(window, cx, &devices, device_id_of, PresenceMode::Sync);
        let rows = list.rows();
        let own_surface_look = cn([surface_look(), Look::new().overflow_hidden()]);
        div()
            .look(own_surface_look)
            .child(
                Fold::new().open(is_confirming_all).child(
                    SignOutAllConfirm::new()
                        .count(other_count)
                        .on_cancel(move |event| on_cancel_all.call(event))
                        .on_confirm(move |event| on_confirm_all.call(event)),
                ),
            )
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .data("devices", true)
                    .tabindex(-1)
                    .aria_label("Signed-in devices")
                    .children(rows.into_iter().map(|row| {
                        DeviceItem::new(row.item, row.presence, motion)
                            .key(row.key)
                            .pressed(pressed)
                            .on_sign_out({
                                let on_sign_out = on_sign_out.clone();
                                move |event| on_sign_out.call(event)
                            })
                    })),
            )
    }
}
