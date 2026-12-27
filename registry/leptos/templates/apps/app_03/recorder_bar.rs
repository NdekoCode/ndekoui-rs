use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BookmarkIcon, MicIcon, PauseIcon, StopIcon, TrashIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::spinner::Spinner;

use super::model::{Phase, clock_of};
use super::store::{Store, act};

const BAR: &str = "bg-popover ring-border hairline-ring pointer-events-auto flex h-14 max-w-full items-center gap-1 rounded-full px-2.5 shadow-[0_12px_32px_-12px_rgb(0_0_0/0.28)] transition-[opacity,translate] duration-200 starting:translate-y-2 starting:opacity-0 motion-reduce:transition-opacity";

fn toggle_label_of(phase: Phase) -> &'static str {
    if phase == Phase::Recording {
        return "Pause recording";
    }
    "Resume recording"
}

fn dot_tone_of(phase: Phase) -> &'static str {
    if phase == Phase::Recording {
        return "bg-destructive";
    }
    "bg-muted-foreground/50"
}

#[component]
fn Clock(store: Store, phase: Memo<Phase>) -> impl IntoView {
    let time = move || clock_of(store.with(|recorder| recorder.live_seconds()));
    let is_recording = Signal::derive(move || phase.get() == Phase::Recording);
    view! {
        <div class="flex items-center gap-2.5 ps-2 pe-1">
            <span
                aria-hidden="true"
                class=move || {
                    cn(&[
                        "size-2 shrink-0 rounded-full transition-colors duration-150",
                        dot_tone_of(phase.get()),
                    ])
                }
            ></span>
            <span role="timer" class="w-11 text-sm font-medium tabular-nums">
                {time}
            </span>
            <LevelBars is_active=is_recording count=14 class="h-6 @max-md:hidden" />
        </div>
    }
}

#[component]
fn Controls(store: Store, phase: Memo<Phase>) -> impl IntoView {
    let is_live_open = Memo::new(move |_| store.with(|recorder| recorder.is_live_open()));
    let is_recording = move || phase.get() == Phase::Recording;
    let show_live = move |_: ev::MouseEvent| {
        let live = store.with_untracked(|recorder| recorder.live);
        if let Some(id) = live {
            act(store, |recorder| recorder.show(id));
        }
    };
    view! {
        <div role="group" aria-label="Recorder" class=BAR>
            <Clock store=store phase=phase />
            <Show when=move || !is_live_open.get()>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="@max-md:hidden"
                    on_click=show_live
                >
                    "Show transcript"
                </Button>
            </Show>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Mark this moment"
                on_click=move |_: ev::MouseEvent| act(store, |recorder| recorder.mark())
            >
                <BookmarkIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Discard this recording"
                on_click=move |_: ev::MouseEvent| {
                    act(store, |recorder| recorder.is_discarding = true);
                }
            >
                <TrashIcon />
            </Button>
            <Button
                variant=ButtonVariant::Secondary
                size=ButtonSize::IconSm
                attr:aria-label=move || toggle_label_of(phase.get())
                on_click=move |_: ev::MouseEvent| act(store, |recorder| recorder.toggle())
            >
                <Show when=is_recording fallback=|| view! { <MicIcon /> }>
                    <PauseIcon />
                </Show>
            </Button>
            <Button
                size=ButtonSize::Sm
                on_click=move |_: ev::MouseEvent| act(store, |recorder| recorder.stop())
            >
                <StopIcon />
                "Finish"
            </Button>
        </div>
    }
}

fn writing_bar() -> AnyView {
    view! {
        <div role="status" class=cn(&[BAR, "gap-2.5 px-5 text-[13px]"])>
            <Spinner class="size-4" />
            "Writing the summary"
        </div>
    }
    .into_any()
}

#[component]
pub fn RecorderBar(store: Store) -> impl IntoView {
    let phase = Memo::new(move |_| store.with(|recorder| recorder.phase));
    let is_idle = move || phase.get() == Phase::Idle;
    let is_writing = move || phase.get() == Phase::Writing;
    view! {
        <Show when=move || !is_idle()>
            <Show
                when=is_writing
                fallback=move || view! { <Controls store=store phase=phase /> }
            >
                {writing_bar()}
            </Show>
        </Show>
    }
}
