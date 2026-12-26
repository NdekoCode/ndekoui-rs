use super::playlist::Playlist;
use super::tracks::Track;
use crate::components::lib::media_clock::format_clock;
use crate::components::ui::level_bars::LevelBars;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;

const ROW: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.04] flex w-full items-center gap-3 rounded-lg px-2 py-2 text-start transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const CURRENT_ROW: &str = "bg-primary/10 hover:bg-primary/10";

const NUMBER: &str =
    "text-muted-foreground flex w-5 shrink-0 items-center justify-center text-xs tabular-nums";

const FIGURE: &str = "text-muted-foreground ms-auto ps-2 text-xs tabular-nums";

fn row_class_of(is_current: bool) -> &'static str {
    if is_current {
        return CURRENT_ROW;
    }
    ""
}

fn row_label_of(track: Track, is_playing: bool) -> String {
    if is_playing {
        return format!("Pause {}", track.title);
    }
    format!("Play {}", track.title)
}

#[component]
pub fn TrackRow(playlist: Playlist, track: Track, number: usize) -> Element {
    let is_current = playlist.is_current(track);
    let is_playing = is_current && playlist.player.is_playing();
    rsx! {
        button {
            r#type: "button",
            class: cn(&[ROW, row_class_of(is_current)]),
            "aria-label": row_label_of(track, is_playing),
            "aria-current": is_current.then_some("true"),
            onclick: move |_| playlist.pick(track),
            span { class: NUMBER,
                if is_current {
                    LevelBars { is_active: is_playing, count: 3, class: "h-3 gap-0.5" }
                } else {
                    "{number}"
                }
            }
            span { class: "min-w-0 flex-1",
                span { class: "block truncate text-[13px] font-medium", "{track.title}" }
                span { class: "text-muted-foreground block truncate text-xs", "{track.artist}" }
            }
            span { class: FIGURE, {format_clock(track.duration)} }
        }
    }
}
