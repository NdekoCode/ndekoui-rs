use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CaptionsIcon, ChevronDownIcon, ChevronUpIcon, PlaylistIcon, XIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::segments::{Segment, Segments};

use super::data::{Track, album_of, track_of};
use super::model::{Panel, QueueEntry};
use super::parts::EmptyNote;
use super::store::{Store, act};

const LINE: &str = "w-full cursor-pointer rounded-md px-2 py-1 text-start text-base leading-snug font-medium text-balance outline-none transition-[color,opacity] duration-200 focus-visible:ring-[3px] focus-visible:ring-ring/25";

const FOLLOW: &str = r#"
const behavior = await dioxus.recv();
requestAnimationFrame(() => {
  for (const line of document.querySelectorAll('[data-lyric="current"]')) {
    const list = line.closest(".overflow-y-auto");
    if (!list) {
      continue;
    }
    const text = line.getBoundingClientRect();
    const frame = list.getBoundingClientRect();
    const middle = text.top + text.height / 2;
    const center = frame.top + frame.height / 2;
    list.scrollBy({ top: middle - center, behavior });
  }
});
"#;

fn line_tone_of(index: usize, current: Option<usize>) -> &'static str {
    let Some(current) = current else {
        return "text-muted-foreground";
    };
    if index == current {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn panel_value_of(panel: Panel) -> &'static str {
    match panel {
        Panel::Queue => "queue",
        Panel::Lyrics => "lyrics",
    }
}

fn panel_from(value: &str) -> Panel {
    if value == "lyrics" {
        return Panel::Lyrics;
    }
    Panel::Queue
}

#[component]
fn QueueRow(store: Store, entry: QueueEntry, is_first: bool, is_last: bool) -> Element {
    let track = track_of(entry.track);
    let album = album_of(track.album);
    let key = entry.key;
    rsx! {
        li { class: "group/entry hover:bg-foreground/[0.04] focus-within:bg-foreground/[0.04] flex items-center rounded-lg pe-1 transition-[background-color,opacity] duration-150 starting:opacity-0",
            button {
                r#type: "button",
                aria_label: "Play {track.title}",
                class: "focus-visible:ring-ring/25 flex min-w-0 flex-1 cursor-pointer items-center gap-2.5 rounded-lg p-1.5 text-start outline-none focus-visible:ring-[3px]",
                onclick: move |_| act(store, |player| player.play_entry(key)),
                MeshTile { seed: album.title, class: "size-8 rounded-md" }
                span { class: "flex min-w-0 flex-col",
                    span { class: "truncate text-[13px] font-medium", "{track.title}" }
                    span { class: "text-muted-foreground truncate text-xs", "{album.artist}" }
                }
            }
            div { class: "flex opacity-0 transition-opacity duration-150 group-focus-within/entry:opacity-100 group-hover/entry:opacity-100 pointer-coarse:opacity-100",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "text-muted-foreground size-6 rounded-full",
                    disabled: is_first,
                    aria_label: "Move {track.title} up",
                    onclick: move |_| act(store, |player| player.move_entry(key, true)),
                    ChevronUpIcon { class: "size-3.5" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "text-muted-foreground size-6 rounded-full",
                    disabled: is_last,
                    aria_label: "Move {track.title} down",
                    onclick: move |_| act(store, |player| player.move_entry(key, false)),
                    ChevronDownIcon { class: "size-3.5" }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "text-muted-foreground size-6 rounded-full",
                    aria_label: "Remove {track.title} from the queue",
                    onclick: move |_| act(store, |player| player.remove_entry(key)),
                    XIcon { class: "size-3.5" }
                }
            }
        }
    }
}

#[component]
fn Queue(store: Store) -> Element {
    let upcoming = store.read().upcoming();
    let count = upcoming.len();
    rsx! {
        div { class: "flex h-7 shrink-0 items-center justify-between ps-1.5",
            h2 { class: "text-muted-foreground text-xs font-medium tabular-nums",
                "Next up, "
                {count_of(count, "song", None)}
            }
            if count > 0 {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "text-muted-foreground",
                    onclick: move |_| act(store, |player| player.clear_upcoming()),
                    "Clear queue"
                }
            }
        }
        if count == 0 {
            EmptyNote {
                title: "Nothing is queued",
                line: "Choose Add to queue in the menu of a song.",
                icon: rsx! {
                    PlaylistIcon { class: "size-4" }
                },
            }
        }
        ol { class: "flex min-h-0 flex-1 flex-col gap-px overflow-y-auto pb-2",
            for (index, entry) in upcoming.iter().copied().enumerate() {
                QueueRow {
                    key: "{entry.key}",
                    store,
                    entry,
                    is_first: index == 0,
                    is_last: index + 1 == count,
                }
            }
        }
    }
}

fn mark_of(index: usize, current: Option<usize>) -> Option<&'static str> {
    let is_current = Some(index) == current;
    is_current.then_some("current")
}

#[component]
fn Lyrics(store: Store, track: &'static Track) -> Element {
    let current = use_memo(move || store.read().lyric_index());
    let should_reduce_motion = use_prefers_reduced_motion();
    use_effect(move || {
        let has_line = current().is_some();
        if !has_line {
            return;
        }
        let mut behavior = "smooth";
        if *should_reduce_motion.peek() {
            behavior = "auto";
        }
        let script = document::eval(FOLLOW);
        let _ = script.send(behavior);
    });
    if track.lyrics.is_empty() {
        return rsx! {
            EmptyNote {
                title: "No lyrics for this song",
                line: "Breakwater and Windfall have theirs.",
                icon: rsx! {
                    CaptionsIcon { class: "size-4" }
                },
            }
        };
    }
    rsx! {
        ol { class: "flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto py-10",
            for (index, line) in track.lyrics.iter().enumerate() {
                li { key: "{line.at}",
                    button {
                        r#type: "button",
                        "data-lyric": mark_of(index, current()),
                        class: cn(&[LINE, line_tone_of(index, current())]),
                        onclick: move |_| act(store, |player| player.seek(f64::from(line.at))),
                        "{line.text}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn SidePanel(store: Store, panel: Panel) -> Element {
    let playing = store.read().playing();
    let segments = vec![
        Segment::new("queue", "Queue"),
        Segment::new("lyrics", "Lyrics"),
    ];
    let change = move |value: String| {
        let next = panel_from(&value);
        act(store, |player| player.panel = Some(next));
    };
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col gap-3",
            Segments {
                label: "Panel",
                value: panel_value_of(panel),
                segments,
                on_value_change: change,
                class: "shrink-0",
            }
            if panel == Panel::Queue {
                Queue { store }
            }
            if panel == Panel::Lyrics {
                if let Some(track) = playing {
                    Lyrics { store, track }
                }
            }
        }
    }
}
