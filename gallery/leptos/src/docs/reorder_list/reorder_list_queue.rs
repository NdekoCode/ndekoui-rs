//! The music queue of ndekoui's Reorder List page, as
//! `app/docs/reorder-list/reorder-list-queue.tsx` draws it.

use leptos::prelude::*;

use crate::components::core::reorder_list::ReorderList;

#[derive(Clone, Copy, PartialEq)]
struct Track {
    id: &'static str,
    title: &'static str,
    artist: &'static str,
    length: &'static str,
}

const QUEUE: [Track; 5] = [
    Track {
        id: "tide",
        title: "Low Tide",
        artist: "The Marrow Lights",
        length: "3:42",
    },
    Track {
        id: "paper",
        title: "Paper Lanterns",
        artist: "Ines Valcourt",
        length: "4:05",
    },
    Track {
        id: "north",
        title: "North Window",
        artist: "Halvard Quartet",
        length: "5:18",
    },
    Track {
        id: "static",
        title: "Soft Static",
        artist: "June Arden",
        length: "2:57",
    },
    Track {
        id: "harbour",
        title: "Harbour Lights",
        artist: "Okoye & Lind",
        length: "3:30",
    },
];

fn key_of(track: Track) -> String {
    track.id.to_string()
}

fn label_of(track: Track) -> String {
    track.title.to_string()
}

fn render_track(track: Track) -> AnyView {
    view! {
        <span class="flex items-center gap-3">
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="text-foreground truncate text-[13px] font-medium">{track.title}</span>
                <span class="text-muted-foreground truncate text-xs">{track.artist}</span>
            </span>
            <span class="text-muted-foreground text-xs tabular-nums">{track.length}</span>
        </span>
    }
    .into_any()
}

#[component]
pub fn ReorderListQueue() -> impl IntoView {
    let queue = RwSignal::new(QUEUE.to_vec());
    let set_queue = Callback::new(move |next: Vec<Track>| queue.set(next));
    view! {
        <ReorderList
            aria_label="Up next"
            class="w-full max-w-sm"
            items=queue
            on_reorder=set_queue
            get_key=key_of
            get_label=label_of
            render_item=render_track
        />
    }
}
