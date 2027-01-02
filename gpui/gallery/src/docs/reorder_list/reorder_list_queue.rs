use ndekoui_gpui::prelude::*;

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

fn render_track(track: Track) -> AnyElement {
    div()
        .look(Look::new().flex().items_center().gap_3())
        .child(
            div()
                .look(Look::new().flex().min_w_0().flex_1().flex_col())
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground)
                                .truncate()
                                .text_size(px(13.0))
                                .font_weight(FontWeight::MEDIUM),
                        )
                        .child(track.title),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .truncate()
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(track.artist),
                ),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(track.length),
        )
        .into_any_element()
}

pub struct ReorderListQueue {
    key: Key,
}

component!(ReorderListQueue);
ndekoui_gpui::default_new!(ReorderListQueue);

#[allow(dead_code)]
impl ReorderListQueue {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ReorderListQueue {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let queue = use_signal(window, cx, || QUEUE.to_vec());
        ReorderList::new()
            .look(Look::new().w_full().max_w_96())
            .aria_label("Up next")
            .items(queue())
            .on_reorder(move |next: Vec<Track>| queue.set(next))
            .get_key(key_of)
            .get_label(label_of)
            .render_item(render_track)
    }
}
