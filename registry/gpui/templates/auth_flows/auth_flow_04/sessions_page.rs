use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{LaptopIcon, SmartphoneIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};

use super::console::Console;
use super::data::{Ask, Device};
use super::panel::{PanelRow, RowMark, RowPanel};

struct DeviceRow {
    key: Key,
    console: Console,
    device: Device,
}

component!(DeviceRow);

impl DeviceRow {
    #[track_caller]
    pub fn new(console: Console, device: Device) -> Self {
        Self {
            key: Key::here(),
            console,
            device,
        }
    }
}

impl RenderOnce for DeviceRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            console, device, ..
        } = self;

        let id = device.id;
        let name = device.name;
        PanelRow::new()
            .lead(
                RowMark::new()
                    .map(|parent| {
                        if device.is_phone {
                            return parent.child(SmartphoneIcon::new().look(Look::new().size_4()));
                        }
                        parent.child(LaptopIcon::new().look(Look::new().size_4()))
                    })
                    .into_any_element(),
            )
            .title(name)
            .line(format!("{}, {}", device.place, device.seen))
            .map(|parent| {
                if device.is_current {
                    return parent.child(
                        Badge::new()
                            .variant(BadgeVariant::Success)
                            .child("This device"),
                    );
                }
                parent.child(
                    Button::new()
                        .variant(ButtonVariant::Outline)
                        .aria_label(format!("Sign out {name}"))
                        .on_click(move |_| console.sign_out_device(id, name))
                        .child("Sign out"),
                )
            })
    }
}

pub struct SessionsPage {
    key: Key,
    console: Console,
}

roots!(SessionsPage);

#[allow(dead_code)]
impl SessionsPage {
    #[track_caller]
    pub fn new(console: Console) -> Self {
        Self {
            key: Key::here(),
            console,
        }
    }
}

impl RenderRoots for SessionsPage {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { console, .. } = self;

        let devices = console.devices.cloned();
        let is_alone = devices.len() == 1;
        Roots::new()
            .child(
                RowPanel::new()
                    .label("Signed-in devices")
                    .children(
                        devices
                            .into_iter()
                            .map(|device| {
                                DeviceRow::new(console, device.clone()).key(device.id)
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .map(|parent| {
                                if is_alone {
                                    return parent.child("Only this device is signed in.");
                                }
                                parent
                                    .child(
                                        "Do you see a device you do not know? Sign it out, then change your password.",
                                    )
                            }),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .disabled(is_alone)
                            .on_click(move |_| console.ask_about(Ask::SignOutOthers))
                            .child("Sign out the others"),
                    ),
            )
    }
}
