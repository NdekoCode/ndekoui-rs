use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LetterTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl LetterTileSize {
    pub fn look(self) -> Look {
        let look = Look::new();
        match self {
            Self::Sm => look.size_4().rounded(px(4.0)).text_size(px(9.0)),
            Self::Md => look.size_5().rounded(px(5.0)).text_size(px(10.0)),
            Self::Lg => look
                .size_7()
                .rounded(theme().radius_md)
                .text_size(rems(0.75)),
        }
    }
}

fn letter_tile() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .line_height(relative(1.0))
        .font_weight(FontWeight::SEMIBOLD)
        .select_none()
}

fn material_of(series: Option<SeriesSlot>) -> Look {
    let Some(slot) = series else {
        return Look::new().keycap_3d().text_color(theme().foreground);
    };
    Look::new().gem_plate(series_color_of(slot))
}

pub struct LetterTile {
    key: Key,
    initial: SharedString,
    series: Option<SeriesSlot>,
    size: LetterTileSize,
    look: Look,
}

component!(LetterTile);
ndekoui_gpui::default_new!(LetterTile);

impl LetterTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            initial: SharedString::default(),
            series: None,
            size: LetterTileSize::default(),
            look: Look::new(),
        }
    }

    pub fn initial(mut self, initial: impl Into<SharedString>) -> Self {
        self.initial = initial.into();
        self
    }

    pub fn series(mut self, series: SeriesSlot) -> Self {
        self.series = Some(series);
        self
    }

    pub fn size(mut self, size: LetterTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for LetterTile {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let look = cn([
            letter_tile(),
            material_of(self.series),
            self.size.look(),
            self.look,
        ]);
        div().look(look).child(self.initial)
    }
}
