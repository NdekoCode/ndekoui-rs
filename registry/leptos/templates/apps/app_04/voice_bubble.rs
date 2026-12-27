use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PauseIcon, PlayIcon};

use super::model::{VOICE_BARS, clock_of, voice_height_of};
use super::store::{Store, act};

const PLAY: &str = "bg-primary text-primary-foreground focus-visible:ring-ring/25 grid size-8 shrink-0 cursor-pointer place-items-center rounded-full outline-none transition-[scale] duration-150 active:scale-[0.97] focus-visible:ring-[3px]";

const BAR: &str = "h-full min-w-0 flex-1 origin-center rounded-full transition-colors duration-150";

fn bar_tone_of(is_heard: bool) -> &'static str {
    if is_heard {
        return "bg-primary";
    }
    "bg-foreground/20"
}

fn play_label_of(is_sounding: bool) -> &'static str {
    if is_sounding {
        return "Pause the voice message";
    }
    "Play the voice message"
}

#[component]
pub fn VoiceBubble(store: Store, id: u32) -> impl IntoView {
    let seconds = store.with_untracked(|chat| chat.voice_seconds(id));
    let heard = Memo::new(move |_| store.with(|chat| chat.heard(id)));
    let is_sounding = Memo::new(move |_| store.with(|chat| chat.is_sounding(id)));
    let part = move || heard.get() / seconds.max(1.0);
    let shown = move || {
        let heard = heard.get();
        let mut shown = seconds;
        if heard > 0.0 {
            shown = seconds - heard;
        }
        clock_of(shown)
    };
    let seek = move |event: ev::Event| {
        let part = event_target_value(&event).parse::<f64>().unwrap_or(0.0);
        act(store, |chat| chat.seek_voice(id, part / 100.0));
    };
    let position = move || {
        let heard = clock_of(heard.get());
        let length = clock_of(seconds);
        format!("{heard} of {length}")
    };
    let percent = move || {
        let percent = part() * 100.0;
        format!("{percent:.0}")
    };
    let bars = (0..VOICE_BARS).map(|bar| {
        let height = voice_height_of(id, bar);
        let is_heard = move || {
            let reached = part() * VOICE_BARS as f64;
            (bar as f64) < reached
        };
        view! {
            <span
                aria-hidden="true"
                class=move || cn(&[BAR, bar_tone_of(is_heard())])
                style=format!("transform:scaleY({height:.2})")
            ></span>
        }
    });
    let bars = bars.collect_view();
    view! {
        <div class="bg-foreground/[0.05] flex w-full max-w-72 items-center gap-2.5 rounded-2xl p-2 pe-3.5">
            <button
                type="button"
                aria-label=move || play_label_of(is_sounding.get())
                class=PLAY
                on:click=move |_| act(store, |chat| chat.toggle_voice(id))
            >
                <Show
                    when=move || is_sounding.get()
                    fallback=|| view! { <PlayIcon class="size-3.5" /> }
                >
                    <PauseIcon class="size-3.5" />
                </Show>
            </button>
            <div class="has-focus-visible:ring-ring/25 relative flex h-7 min-w-0 flex-1 items-center gap-[2px] rounded-sm has-focus-visible:ring-[3px]">
                {bars}
                <input
                    type="range"
                    min="0"
                    max="100"
                    prop:value=percent
                    aria-label="Position in the voice message"
                    aria-valuetext=position
                    class="absolute inset-0 h-full w-full cursor-pointer opacity-0"
                    on:input=seek
                />
            </div>
            <span class="text-muted-foreground w-8 text-end text-xs tabular-nums">{shown}</span>
        </div>
    }
}
