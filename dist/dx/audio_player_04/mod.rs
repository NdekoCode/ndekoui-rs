use self::parts::cover_art::CoverArt;
use self::parts::playlist::{Transport, use_playlist};
use self::parts::track_row::TrackRow;
use self::parts::tracks::{CARD, TRACKS, TrackLabel};
use crate::components::audio_player::{
    AudioPlayer, ClockReading, MediaClock, MediaControls, MediaSeekBar, PlayButton, VolumeControl,
};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::media_scrubber::share_of;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, ChevronUpIcon};
use std::rc::Rc;

const ROOT: &str = "relative h-[27rem] w-full max-w-sm overflow-hidden";

const LIST: &str = "h-full overflow-y-auto p-2 pb-20";

const DOCK: &str = "surface-raised absolute inset-x-2 bottom-2 overflow-hidden rounded-lg transition-[opacity,translate] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const DOCK_AWAY: &str = "translate-y-2 opacity-0";

const DOCK_BUTTON: &str = "focus-visible:ring-ring/25 flex min-w-0 flex-1 items-center gap-2.5 rounded-md outline-none focus-visible:ring-[3px]";

const PROGRESS: &str = "bg-primary absolute inset-x-0 bottom-0 h-0.5 origin-left";

const SHEET: &str = "bg-card outline-none absolute inset-0 flex flex-col gap-4 p-4 transition-[translate,opacity] duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const SHEET_AWAY: &str = "translate-y-full opacity-0";

fn class_when(is_away: bool, away: &'static str) -> &'static str {
    if is_away {
        return away;
    }
    ""
}

fn progress_style_of(position: f64, duration: f64) -> String {
    let share = share_of(position, duration);
    format!("transform:scaleX({share})")
}

#[component]
pub fn AudioPlayer04() -> Element {
    let playlist = use_playlist(&TRACKS, TRACKS[1]);
    let player = playlist.player;
    let track = playlist.track();
    let mut is_open = use_signal(|| false);
    let mut was_open = use_signal(|| false);
    let mut opener = use_signal(|| None::<Rc<MountedData>>);
    let mut sheet = use_signal(|| None::<Rc<MountedData>>);
    use_effect(move || {
        let is_open = is_open();
        let has_changed = is_open != *was_open.peek();
        if !has_changed {
            return;
        }
        was_open.set(is_open);
        let target = match is_open {
            true => sheet.peek().clone(),
            false => opener.peek().clone(),
        };
        let Some(target) = target else {
            return;
        };
        spawn(async move {
            let _ = target.set_focus(true).await;
        });
    });
    let close_on_escape = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            is_open.set(false);
        }
    };
    let progress = progress_style_of(player.position(), player.duration());
    rsx! {
        AudioPlayer { player, label: "Evening list", class: cn(&[CARD, ROOT]),
            MediaControls { class: "h-full",
                div { class: LIST, inert: is_open().then_some(true),
                    h3 { class: "px-2 py-2 text-sm font-medium", "Evening list" }
                    ol { class: "flex flex-col gap-0.5",
                        for (index , track) in TRACKS.into_iter().enumerate() {
                            li { key: "{track.id}",
                                TrackRow { playlist, track, number: index + 1 }
                            }
                        }
                    }
                }
                div {
                    class: cn(&[DOCK, class_when(is_open(), DOCK_AWAY)]),
                    inert: is_open().then_some(true),
                    div { class: "flex items-center gap-2 p-2",
                        button {
                            r#type: "button",
                            class: DOCK_BUTTON,
                            "aria-label": "Open the player, {track.title}",
                            "aria-expanded": "{is_open}",
                            onmounted: move |event: MountedEvent| opener.set(Some(event.data())),
                            onclick: move |_| is_open.set(true),
                            CoverArt { cover: track.cover, class: "size-9" }
                            TrackLabel { track, class: "flex-1" }
                            ChevronUpIcon { class: "text-muted-foreground size-4 shrink-0" }
                        }
                        PlayButton { player, variant: ButtonVariant::Ghost }
                    }
                    span { class: PROGRESS, style: progress }
                }
                div {
                    class: cn(&[SHEET, class_when(!is_open(), SHEET_AWAY)]),
                    inert: (!is_open()).then_some(true),
                    tabindex: "-1",
                    onmounted: move |event: MountedEvent| sheet.set(Some(event.data())),
                    onkeydown: close_on_escape,
                    div { class: "flex items-center justify-between",
                        p { class: "text-muted-foreground text-xs", "Evening list" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Icon,
                            "aria-label": "Close the player",
                            title: "Close the player",
                            onclick: move |_| is_open.set(false),
                            ChevronDownIcon {}
                        }
                    }
                    CoverArt { cover: track.cover, class: "mx-auto w-44 rounded-lg" }
                    TrackLabel { track, class: "text-center" }
                    div {
                        MediaSeekBar { player, label: "Seek in {track.title}" }
                        div { class: "flex justify-between",
                            MediaClock { player, reading: ClockReading::Elapsed }
                            MediaClock { player, reading: ClockReading::Remaining }
                        }
                    }
                    div { class: "flex items-center justify-between",
                        Transport { playlist }
                        VolumeControl { player }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
