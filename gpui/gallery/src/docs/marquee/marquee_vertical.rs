use ndekoui_gpui::prelude::*;

use crate::components::core::marquee::{Marquee, MarqueeDirection};

#[derive(Clone)]
struct ReleaseNote {
    version: &'static str,
    note: &'static str,
}

const NOTES: [ReleaseNote; 6] = [
    ReleaseNote {
        version: "2.4.0",
        note: "Boards remember the last filter you used",
    },
    ReleaseNote {
        version: "2.3.2",
        note: "Export a sprint as a CSV from its menu",
    },
    ReleaseNote {
        version: "2.3.0",
        note: "Press G then B to jump to your boards",
    },
    ReleaseNote {
        version: "2.2.1",
        note: "Due dates follow your time zone",
    },
    ReleaseNote {
        version: "2.2.0",
        note: "Archive a project without losing its history",
    },
    ReleaseNote {
        version: "2.1.0",
        note: "Mentions notify people who follow the task",
    },
];

fn note_card(release: ReleaseNote) -> AnyElement {
    div()
        .id(release.version)
        .look(
            Look::new()
                .bg(theme().foreground.opacity(0.04))
                .flex()
                .flex_col()
                .gap_1()
                .rounded(theme().radius_xl)
                .px_3p5()
                .py_3(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .font_family(MONO)
                        .text_xs()
                        .line_height(rems(1.0))
                        .tabular(),
                )
                .child(release.version),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_size(px(13.0)),
                )
                .child(release.note),
        )
        .into_any_element()
}

pub struct MarqueeVertical {
    key: Key,
}

component!(MarqueeVertical);
ndekoui_gpui::default_new!(MarqueeVertical);

#[allow(dead_code)]
impl MarqueeVertical {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MarqueeVertical {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Marquee::new()
            .look(Look::new().h(px(320.0)).w_full().max_w_80().px_1())
            .direction(MarqueeDirection::Vertical)
            .gap(12.0)
            .content(move || NOTES.into_iter().map(note_card).collect())
    }
}
