use dioxus::prelude::*;
use ndekoui_dioxus::icons::{LaptopIcon, MonitorIcon, SmartphoneIcon, TabletIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::data::{DeviceKind, SignedInDevice};
use super::session::devices_word_of;
use super::settings_frame::SURFACE;

fn device_icon_of(kind: DeviceKind) -> Element {
    match kind {
        DeviceKind::Laptop => rsx! {
            LaptopIcon { class: "size-4" }
        },
        DeviceKind::Phone => rsx! {
            SmartphoneIcon { class: "size-4" }
        },
        DeviceKind::Desktop => rsx! {
            MonitorIcon { class: "size-4" }
        },
        DeviceKind::Tablet => rsx! {
            TabletIcon { class: "size-4" }
        },
    }
}

fn device_id_of(device: &SignedInDevice) -> &'static str {
    device.id
}

/// One signed-in device: what it is, where, when it was last active, and its Sign out unless it
/// is this one.
#[component]
fn DeviceRow(
    device: SignedInDevice,
    #[props(!optional)] pressed: Option<&'static str>,
    on_sign_out: EventHandler<&'static str>,
) -> Element {
    let press_key = format!("sign-out-{}", device.id);
    let is_pressed = pressed == Some(press_key.as_str());
    let sign_out_class = cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)]);
    let is_other = !device.is_this_device;
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3",
            span { class: "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg",
                {device_icon_of(device.kind)}
            }
            div { class: "flex min-w-0 flex-1 basis-44 flex-col gap-0.5",
                p { class: "flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px] font-medium",
                    span { class: "min-w-0", "{device.device}" }
                    if device.is_this_device {
                        Badge { "This device" }
                    }
                }
                p { class: "text-muted-foreground text-xs", "{device.place} · {device.last_active}" }
            }
            if is_other {
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-sign-out": device.id,
                    onclick: move |_| on_sign_out.call(device.id),
                    class: sign_out_class,
                    "Sign out"
                }
            }
        }
    }
}

/// Asks before every other device is signed out: Escape cancels.
#[component]
fn SignOutAllConfirm(
    count: usize,
    on_cancel: EventHandler<()>,
    on_confirm: EventHandler<()>,
) -> Element {
    let devices_word = devices_word_of(count);
    let cancel_on_escape = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        if key != "Escape" {
            return;
        }
        event.prevent_default();
        on_cancel.call(());
    };
    rsx! {
        div {
            role: "group",
            "aria-label": "Sign out of every other device",
            onkeydown: cancel_on_escape,
            class: "bg-foreground/[0.03] flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3",
            p { class: "min-w-0 flex-1 basis-56 text-[13px] text-pretty",
                span { class: "font-medium", "Sign out of {devices_word}?" }
                " Each one asks for a new sign-in."
            }
            div { class: "flex gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    "data-sign-out-cancel": "true",
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Destructive,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_confirm.call(()),
                    "Sign out all"
                }
            }
        }
    }
}

/// A device row that folds away once it is signed out.
#[component]
fn DeviceItem(
    device: SignedInDevice,
    presence: PresenceRow,
    motion: PresenceMotion,
    #[props(!optional)] pressed: Option<&'static str>,
    on_sign_out: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            DeviceRow { device, pressed, on_sign_out }
        }
    }
}

/// A device signed out folds away; the confirm for all of them opens above the list, in place.
#[component]
pub fn DeviceList(
    devices: Vec<SignedInDevice>,
    other_count: usize,
    is_confirming_all: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_sign_out: EventHandler<&'static str>,
    on_cancel_all: EventHandler<()>,
    on_confirm_all: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let list = use_presence_list(&devices, device_id_of, PresenceMode::Sync);
    let rows = list.rows();
    let surface_class = cn(&[SURFACE, "overflow-hidden"]);
    rsx! {
        div { class: surface_class,
            Fold { open: is_confirming_all,
                SignOutAllConfirm {
                    count: other_count,
                    on_cancel: on_cancel_all,
                    on_confirm: on_confirm_all,
                }
            }
            ul {
                "data-devices": "true",
                tabindex: "-1",
                "aria-label": "Signed-in devices",
                class: "hairline-divide-y divide-border flex flex-col outline-none",
                for row in rows {
                    DeviceItem {
                        key: "{row.key}",
                        device: row.item,
                        presence: row.presence,
                        motion,
                        pressed,
                        on_sign_out,
                    }
                }
            }
        }
    }
}
