use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LaptopIcon, MonitorIcon, SmartphoneIcon, TabletIcon};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::Badge;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;

use super::data::{DeviceKind, SignedInDevice};
use super::session::devices_word_of;
use super::settings_frame::SURFACE;

fn device_icon_of(kind: DeviceKind) -> AnyView {
    match kind {
        DeviceKind::Laptop => view! { <LaptopIcon class="size-4" /> }.into_any(),
        DeviceKind::Phone => view! { <SmartphoneIcon class="size-4" /> }.into_any(),
        DeviceKind::Desktop => view! { <MonitorIcon class="size-4" /> }.into_any(),
        DeviceKind::Tablet => view! { <TabletIcon class="size-4" /> }.into_any(),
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
    pressed: Signal<Option<&'static str>>,
    on_sign_out: Callback<&'static str>,
) -> impl IntoView {
    let press_key = format!("sign-out-{}", device.id);
    let sign_out_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(press_key.as_str());
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let is_other = !device.is_this_device;
    let this_badge = device
        .is_this_device
        .then(|| view! { <Badge>"This device"</Badge> });
    let sign_out = is_other.then(|| {
        view! {
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:data-sign-out=device.id
                on_click=move |_| on_sign_out.run(device.id)
                class=sign_out_class
            >
                "Sign out"
            </Button>
        }
    });
    view! {
        <div class="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3">
            <span class="keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg">
                {device_icon_of(device.kind)}
            </span>
            <div class="flex min-w-0 flex-1 basis-44 flex-col gap-0.5">
                <p class="flex flex-wrap items-center gap-x-2 gap-y-1 text-[13px] font-medium">
                    <span class="min-w-0">{device.device}</span>
                    {this_badge}
                </p>
                <p class="text-muted-foreground text-xs">
                    {device.place}
                    " · "
                    {device.last_active}
                </p>
            </div>
            {sign_out}
        </div>
    }
}

/// Asks before every other device is signed out: Escape cancels.
#[component]
fn SignOutAllConfirm(
    count: Signal<usize>,
    on_cancel: Callback<()>,
    on_confirm: Callback<()>,
) -> impl IntoView {
    let question = move || format!("Sign out of {}?", devices_word_of(count.get()));
    let cancel_on_escape = move |event: ev::KeyboardEvent| {
        if event.key() != "Escape" {
            return;
        }
        event.prevent_default();
        on_cancel.run(());
    };
    view! {
        <div
            role="group"
            aria-label="Sign out of every other device"
            on:keydown=cancel_on_escape
            class="bg-foreground/[0.03] flex flex-wrap items-center gap-x-4 gap-y-2 px-4 py-3"
        >
            <p class="min-w-0 flex-1 basis-56 text-[13px] text-pretty">
                <span class="font-medium">{question}</span>
                " Each one asks for a new sign-in."
            </p>
            <div class="flex gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    attr:data-sign-out-cancel="true"
                    on_click=move |_| on_cancel.run(())
                >
                    "Cancel"
                </Button>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Destructive
                    size=ButtonSize::Sm
                    on_click=move |_| on_confirm.run(())
                >
                    "Sign out all"
                </Button>
            </div>
        </div>
    }
}

/// A device row that folds away once it is signed out.
#[component]
fn DeviceItem(
    device: SignedInDevice,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    pressed: Signal<Option<&'static str>>,
    on_sign_out: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <DeviceRow device=device pressed=pressed on_sign_out=on_sign_out />
        </li>
    }
}

/// A device signed out folds away; the confirm for all of them opens above the list, in place.
#[component]
pub fn DeviceList(
    devices: Signal<Vec<SignedInDevice>>,
    other_count: Signal<usize>,
    is_confirming_all: Signal<bool>,
    pressed: Signal<Option<&'static str>>,
    on_sign_out: Callback<&'static str>,
    on_cancel_all: Callback<()>,
    on_confirm_all: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let list = use_presence_list(devices, device_id_of, PresenceMode::Sync);
    let surface_class = cn(&[SURFACE, "overflow-hidden"]);
    view! {
        <div class=surface_class>
            <Fold open=is_confirming_all>
                <SignOutAllConfirm
                    count=other_count
                    on_cancel=on_cancel_all
                    on_confirm=on_confirm_all
                />
            </Fold>
            <ul
                data-devices="true"
                tabindex="-1"
                aria-label="Signed-in devices"
                class="hairline-divide-y divide-border flex flex-col outline-none"
            >
                <For each=move || list.rows() key=|row| row.key let:row>
                    <DeviceItem
                        device=row.item
                        presence=row.presence
                        motion=motion
                        pressed=pressed
                        on_sign_out=on_sign_out
                    />
                </For>
            </ul>
        </div>
    }
}
