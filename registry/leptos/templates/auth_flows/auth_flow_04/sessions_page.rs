use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{LaptopIcon, SmartphoneIcon};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};

use super::console::Console;
use super::data::{Ask, Device};
use super::panel::{PanelRow, RowMark, RowPanel};

fn glyph_of(is_phone: bool) -> AnyView {
    if is_phone {
        return view! { <SmartphoneIcon class="size-4" /> }.into_any();
    }
    view! { <LaptopIcon class="size-4" /> }.into_any()
}

fn help_line_of(is_alone: bool) -> &'static str {
    if is_alone {
        return "Only this device is signed in.";
    }
    "Do you see a device you do not know? Sign it out, then change your password."
}

#[component]
fn DeviceRow(console: Console, device: Device) -> impl IntoView {
    let id = device.id;
    let name = device.name;
    let is_phone = device.is_phone;
    let action = match device.is_current {
        true => view! { <Badge variant=BadgeVariant::Success>"This device"</Badge> }.into_any(),
        false => view! {
            <Button
                variant=ButtonVariant::Outline
                attr:aria-label=format!("Sign out {name}")
                on_click=move |_: ev::MouseEvent| console.sign_out_device(id, name)
            >
                "Sign out"
            </Button>
        }
        .into_any(),
    };
    view! {
        <PanelRow
            lead=move || view! { <RowMark>{glyph_of(is_phone)}</RowMark> }
            title=name
            line=format!("{}, {}", device.place, device.seen)
        >
            {action}
        </PanelRow>
    }
}

#[component]
pub fn SessionsPage(console: Console) -> impl IntoView {
    let is_alone = Signal::derive(move || console.devices.with(Vec::len) == 1);
    view! {
        <RowPanel label="Signed-in devices">
            <For
                each=move || console.devices.get()
                key=|device| device.id
                children=move |device| view! { <DeviceRow console=console device=device /> }
            />
        </RowPanel>
        <div class="flex flex-wrap items-center justify-between gap-3">
            <p aria-live="polite" class="text-muted-foreground text-[13px]">
                {move || help_line_of(is_alone.get())}
            </p>
            <Button
                variant=ButtonVariant::Outline
                disabled=is_alone
                on_click=move |_: ev::MouseEvent| console.ask_about(Ask::SignOutOthers)
            >
                "Sign out the others"
            </Button>
        </div>
    }
}
