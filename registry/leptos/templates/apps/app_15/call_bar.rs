use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChevronsUpDownIcon, MicIcon, MicOffIcon, PhoneIcon, PhoneOffIcon, VideoIcon,
};
use ndekoui_leptos::position::Side;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

use super::face::Face;
use super::model::{ME, Office, STATUSES, clock_of, room_of};

const BAR: &str = "bg-card hairline-ring ring-border mx-3 mb-3 flex shrink-0 items-center gap-2 rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ME_BUTTON: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring/25 flex min-w-0 cursor-pointer items-center gap-2.5 rounded-lg p-1 pr-2 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn mic_label_of(has_mic: bool) -> &'static str {
    if has_mic {
        return "Mute yourself";
    }
    "Turn the microphone on"
}

fn camera_label_of(has_camera: bool) -> &'static str {
    if has_camera {
        return "Turn the camera off";
    }
    "Turn the camera on"
}

fn tool_look_of(is_on: bool) -> ButtonVariant {
    if is_on {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Ghost
}

#[component]
fn MyStatus(office: RwSignal<Office>) -> impl IntoView {
    let status = Signal::derive(move || office.with(|office| office.status));
    let status_label = Signal::derive(move || status.get().label().to_string());
    let room = move || office.with(|office| room_of(office.my_room).name);
    let label = move || format!("Your status: {}", status_label.get());
    let change = move |label: String| office.update(|office| office.change_status(&label));
    let choices = move || {
        STATUSES
            .into_iter()
            .map(|choice| {
                view! {
                    <DropdownMenuRadioItem value=choice.label() close_on_click=true>
                        <span class=cn(&["size-2 rounded-full", choice.dot()])></span>
                        {choice.label()}
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=ME_BUTTON attr:aria-label=label>
                <Face name=ME status=status />
                <span class="min-w-0">
                    <span class="block truncate text-[13px] font-medium">"You are in " {room}</span>
                    <span class="text-muted-foreground block truncate text-xs">
                        {move || status_label.get()}
                    </span>
                </span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-52">
                <DropdownMenuRadioGroup value=status_label on_value_change=change>
                    {choices()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn CallTools(office: RwSignal<Office>) -> impl IntoView {
    let seconds = move || office.with(|office| office.call.unwrap_or_default());
    let has_mic = Memo::new(move |_| office.with(|office| office.has_mic));
    let has_camera = Memo::new(move |_| office.with(|office| office.has_camera));
    let mic_look = Signal::derive(move || tool_look_of(has_mic.get()));
    let camera_look = Signal::derive(move || tool_look_of(has_camera.get()));
    view! {
        <span class="text-muted-foreground hidden px-2 text-xs tabular-nums @lg:inline">
            {move || clock_of(seconds())}
        </span>
        <Button
            variant=mic_look
            size=ButtonSize::Icon
            attr:aria-label=move || mic_label_of(has_mic.get())
            attr:aria-pressed=move || has_mic.get().to_string()
            attr:aria-keyshortcuts="M"
            on_click=move |_| office.update(Office::toggle_mic)
        >
            <Show when=move || has_mic.get() fallback=|| view! { <MicOffIcon /> }>
                <MicIcon />
            </Show>
        </Button>
        <Button
            variant=camera_look
            size=ButtonSize::Icon
            attr:aria-label=move || camera_label_of(has_camera.get())
            attr:aria-pressed=move || has_camera.get().to_string()
            attr:aria-keyshortcuts="V"
            on_click=move |_| office.update(Office::toggle_camera)
        >
            <VideoIcon />
        </Button>
        <Button
            variant=ButtonVariant::Outline
            class="text-destructive-ink"
            on_click=move |_| office.update(Office::leave_call)
        >
            <PhoneOffIcon />
            <span class="sr-only @lg:not-sr-only">"Leave the call"</span>
        </Button>
    }
}

#[component]
pub fn CallBar(office: RwSignal<Office>) -> impl IntoView {
    let is_calling = Memo::new(move |_| office.with(|office| office.call.is_some()));
    let cannot_call = Signal::derive(move || !office.with(Office::can_call));
    let join = move || {
        view! {
            <Button
                variant=ButtonVariant::Outline
                disabled=cannot_call
                on_click=move |_| office.update(Office::join_call)
            >
                <PhoneIcon />
                <span class="sr-only @lg:not-sr-only">"Join the call"</span>
            </Button>
        }
    };
    view! {
        <div role="group" aria-label="You" class=BAR>
            <MyStatus office=office />
            <div class="ml-auto flex items-center gap-1">
                <Show when=move || is_calling.get() fallback=join>
                    <CallTools office=office />
                </Show>
            </div>
        </div>
    }
}
