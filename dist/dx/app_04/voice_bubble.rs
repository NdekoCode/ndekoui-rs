use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon};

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
pub fn VoiceBubble(store: Store, id: u32) -> Element {
    let seconds = store.read().voice_seconds(id);
    let heard = store.read().heard(id);
    let is_sounding = store.read().is_sounding(id);
    let part = heard / seconds.max(1.0);
    let reached = part * VOICE_BARS as f64;
    let mut shown = seconds;
    if heard > 0.0 {
        shown = seconds - heard;
    }
    let seek = move |event: FormEvent| {
        let part = event.value().parse::<f64>().unwrap_or(0.0);
        act(store, |chat| chat.seek_voice(id, part / 100.0));
    };
    rsx! {
        div { class: "bg-foreground/[0.05] flex w-full max-w-72 items-center gap-2.5 rounded-2xl p-2 pe-3.5",
            button {
                r#type: "button",
                aria_label: play_label_of(is_sounding),
                class: PLAY,
                onclick: move |_| act(store, |chat| chat.toggle_voice(id)),
                if is_sounding {
                    PauseIcon { class: "size-3.5" }
                } else {
                    PlayIcon { class: "size-3.5" }
                }
            }
            div { class: "has-focus-visible:ring-ring/25 relative flex h-7 min-w-0 flex-1 items-center gap-[2px] rounded-sm has-focus-visible:ring-[3px]",
                for bar in 0..VOICE_BARS {
                    span {
                        key: "{bar}",
                        "aria-hidden": "true",
                        class: cn(&[BAR, bar_tone_of((bar as f64) < reached)]),
                        style: "transform:scaleY({voice_height_of(id, bar):.2})",
                    }
                }
                input {
                    r#type: "range",
                    min: "0",
                    max: "100",
                    value: "{part * 100.0:.0}",
                    aria_label: "Position in the voice message",
                    aria_valuetext: "{clock_of(heard)} of {clock_of(seconds)}",
                    class: "absolute inset-0 h-full w-full cursor-pointer opacity-0",
                    oninput: seek,
                }
            }
            span { class: "text-muted-foreground w-8 text-end text-xs tabular-nums", {clock_of(shown)} }
        }
    }
}
