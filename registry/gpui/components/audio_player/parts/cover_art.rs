use ndekoui_gpui::photos::photo_of;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

/// The part that shows a song as a picture, when the app gives one.
const PART: &str = "cover-art";

fn frame_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .block()
        .aspect_square()
        .flex_shrink_0()
        .overflow_hidden()
        .rounded(theme().radius_md)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    #[default]
    Horizon,
    Dunes,
    Rings,
    Harbour,
    Columns,
    Orchard,
}

#[derive(Clone)]
struct Layer {
    d: &'static str,
    fill: fn() -> Look,
}

const HORIZON: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: || Look::new().fill(mix(theme().series_1, white(), 0.3)),
    },
    Layer {
        d: "M28 58A22 22 0 0 1 72 58Z",
        fill: || Look::new().fill(theme().series_4),
    },
    Layer {
        d: "M0 58H100V100H0Z",
        fill: || Look::new().fill(theme().series_1),
    },
    Layer {
        d: "M30 66H70V69H30ZM36 75H64V78H36ZM43 84H57V87H43Z",
        fill: || Look::new().fill(mix(theme().series_4, white(), 0.7)),
    },
];

const DUNES: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: || Look::new().fill(mix(theme().series_4, white(), 0.35)),
    },
    Layer {
        d: "M0 52Q26 30 54 50T100 44V100H0Z",
        fill: || Look::new().fill(mix(theme().series_4, white(), 0.75)),
    },
    Layer {
        d: "M0 70Q34 48 62 68T100 62V100H0Z",
        fill: || Look::new().fill(theme().series_4),
    },
    Layer {
        d: "M0 88Q30 70 60 84T100 82V100H0Z",
        fill: || Look::new().fill(mix(theme().series_4, black(), 0.7)),
    },
];

const RINGS: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: || Look::new().fill(mix(theme().series_3, black(), 0.7)),
    },
    Layer {
        d: "M64 38m-46 0a46 46 0 1 0 92 0a46 46 0 1 0 -92 0Z",
        fill: || Look::new().fill(theme().series_3),
    },
    Layer {
        d: "M64 38m-30 0a30 30 0 1 0 60 0a30 30 0 1 0 -60 0Z",
        fill: || Look::new().fill(mix(theme().series_3, white(), 0.65)),
    },
    Layer {
        d: "M64 38m-14 0a14 14 0 1 0 28 0a14 14 0 1 0 -28 0Z",
        fill: || Look::new().fill(mix(theme().series_3, white(), 0.25)),
    },
];

const HARBOUR: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: || Look::new().fill(mix(theme().series_2, white(), 0.3)),
    },
    Layer {
        d: "M48 18V62H22ZM54 28L78 62H54Z",
        fill: || Look::new().fill(mix(theme().series_2, white(), 0.12)),
    },
    Layer {
        d: "M18 66H82L72 80H28Z",
        fill: || Look::new().fill(theme().series_5),
    },
    Layer {
        d: "M0 78Q12 72 25 78T50 78T75 78T100 78V100H0Z",
        fill: || Look::new().fill(theme().series_2),
    },
];

const COLUMNS: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: || Look::new().fill(mix(theme().series_5, white(), 0.25)),
    },
    Layer {
        d: "M10 40H26V100H10ZM74 24H90V100H74Z",
        fill: || Look::new().fill(theme().series_5),
    },
    Layer {
        d: "M32 58H48V100H32Z",
        fill: || Look::new().fill(mix(theme().series_5, black(), 0.7)),
    },
    Layer {
        d: "M53 12H69V100H53Z",
        fill: || Look::new().fill(mix(theme().series_5, white(), 0.6)),
    },
];

const ORCHARD: [Layer; 4] = [
    Layer {
        d: "M0 0H100V100H0Z",
        fill: || Look::new().fill(mix(theme().series_2, black(), 0.7)),
    },
    Layer {
        d: "M50 100V50A50 50 0 0 1 100 100Z",
        fill: || Look::new().fill(theme().series_2),
    },
    Layer {
        d: "M50 50A50 50 0 0 1 0 0H50Z",
        fill: || Look::new().fill(mix(theme().series_2, white(), 0.6)),
    },
    Layer {
        d: "M75 25m-15 0a15 15 0 1 0 30 0a15 15 0 1 0 -30 0Z",
        fill: || Look::new().fill(theme().series_4),
    },
];

impl Cover {
    fn name(self) -> &'static str {
        match self {
            Self::Horizon => "horizon",
            Self::Dunes => "dunes",
            Self::Rings => "rings",
            Self::Harbour => "harbour",
            Self::Columns => "columns",
            Self::Orchard => "orchard",
        }
    }

    fn layers(self) -> &'static [Layer] {
        match self {
            Self::Horizon => &HORIZON,
            Self::Dunes => &DUNES,
            Self::Rings => &RINGS,
            Self::Harbour => &HARBOUR,
            Self::Columns => &COLUMNS,
            Self::Orchard => &ORCHARD,
        }
    }
}

pub struct CoverArt {
    key: Key,
    cover: Cover,
    look: Option<Look>,
}

component!(CoverArt);

#[allow(dead_code)]
impl CoverArt {
    #[track_caller]
    pub fn new(cover: Cover) -> Self {
        Self {
            key: Key::here(),
            cover,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for CoverArt {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cover, look, .. } = self;

        let extra = look.unwrap_or_default();
        if let Some(photo) = photo_of(PART, cover.name()) {
            let pictured = frame_look().picture(photo);
            return html::tag()
                .look(cn([pictured, extra]))
                .data("aria-hidden", true);
        }
        html::tag()
            .look(cn([frame_look(), extra]))
            .data("aria-hidden", true)
            .child(
                paint::vector(100.0, 100.0)
                    .look(Look::new().size_full())
                    .shapes(
                        cover
                            .layers()
                            .iter()
                            .enumerate()
                            .map(|(_, layer)| paint::path(layer.d).look((layer.fill)())),
                    ),
            )
    }
}
