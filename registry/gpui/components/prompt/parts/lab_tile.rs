use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::labs::{LabId, lab_of};

pub struct LabTile {
    key: Key,
    lab: LabId,
    size: BrandTileSize,
    look: Option<Look>,
}

component!(LabTile);

#[allow(dead_code)]
impl LabTile {
    #[track_caller]
    pub fn new(lab: LabId) -> Self {
        Self {
            key: Key::here(),
            lab,
            size: Default::default(),
            look: None,
        }
    }

    pub fn size(mut self, size: BrandTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for LabTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            lab, size, look, ..
        } = self;

        let entry = lab_of(lab);
        BrandTile::new()
            .look(look.unwrap_or_default())
            .brand(entry.brand)
            .size(size)
    }
}
