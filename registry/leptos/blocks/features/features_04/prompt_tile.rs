use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowUpIcon, CircleDashedIcon, LoaderIcon};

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

#[component]
fn TrayGlyph(tray: Signal<TrayStatus>) -> impl IntoView {
    move || {
        if tray.get() == TrayStatus::Planned {
            return view! { <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw /> }.into_any();
        }
        if tray.get() == TrayStatus::Reading {
            return view! { <LoaderIcon class="text-info-foreground size-4 animate-spin" /> }
                .into_any();
        }
        view! { <CircleDashedIcon class="size-4" /> }.into_any()
    }
}

#[component]
pub fn PromptTile(
    prompt: Signal<String>,
    tray: Signal<TrayStatus>,
    is_send_pressed: Signal<bool>,
    #[prop(into)] on_type: Callback<String>,
    #[prop(into)] on_send: Callback<()>,
) -> impl IntoView {
    let is_empty = move || prompt.get().trim().to_string().is_empty();
    let line = move || tray_line_entry_of(tray.get());
    let copy = &TILES.prompt;
    let value = Signal::derive(move || prompt.get());
    let placeholder = PROMPT.placeholder;
    let aria_label = PROMPT.label;
    let disabled = Signal::derive(is_empty);
    let class = Signal::derive(move || {
        cn(&[
            "absolute end-2 bottom-2",
            pressed_solid_of(is_send_pressed.get()),
        ])
    });
    let swap_key = Signal::derive(move || tray_status_text(tray.get()).to_string());
    let tray = Signal::derive(move || tray.get());
    let send_on_enter = move |event: leptos::ev::KeyboardEvent| {
        let is_enter = event.key() == "Enter";
        let is_plain = !event.shift_key();
        let has_text = !is_empty();
        if is_enter && is_plain && has_text {
            event.prevent_default();
            on_send.run(());
        }
    };
    view! {
        <Tile copy=copy>
            <div class="flex flex-col gap-2">
                <div class="relative">
                    <Textarea
                        attr:rows=3
                        value=value
                        attr:placeholder=placeholder
                        attr:aria-label=aria_label
                        on_value_change=move |event: String| on_type.run(event.clone())
                        on:keydown=send_on_enter
                        class="min-h-24 pe-12 text-[13px]"
                    />
                    <Button
                        r#type="button"
                        size=ButtonSize::IconSm
                        attr:aria-label="Send the prompt"
                        disabled=disabled
                        on_click=move |_| on_send.run(())
                        class=class
                    >
                        <ArrowUpIcon />
                    </Button>
                </div>
                <p
                    aria-label="Status"
                    class="text-muted-foreground flex h-6 items-center px-1 text-xs"
                >
                    <Swap swap_key=swap_key>
                        <span class="flex items-center gap-1.5">
                            <TrayGlyph tray=tray />
                            <span>{line}</span>
                        </span>
                    </Swap>
                </p>
            </div>
        </Tile>
    }
}
