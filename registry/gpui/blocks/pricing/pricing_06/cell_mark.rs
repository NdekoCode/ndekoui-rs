use ndekoui_gpui::icons::{CheckIcon, MinusIcon};
use ndekoui_gpui::prelude::*;

use super::data::Cell;

pub struct CellMark {
    key: Key,
    cell: Cell,
}

component!(CellMark);

#[allow(dead_code)]
impl CellMark {
    #[track_caller]
    pub fn new(cell: Cell) -> Self {
        Self {
            key: Key::here(),
            cell,
        }
    }
}

impl RenderOnce for CellMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { cell, .. } = self;

        match cell {
            Cell::Check => div()
                .look(Look::new().flex())
                .child(CheckIcon::new().look(Look::new().size_4()))
                .child(div().look(Look::new().sr_only()).child("Included"))
                .into_any_element(),
            Cell::Dash => div()
                .look(Look::new().text_color(theme().muted_foreground).flex())
                .child(MinusIcon::new().look(Look::new().size_4()))
                .child(div().look(Look::new().sr_only()).child("Not included"))
                .into_any_element(),
            Cell::Value(text) => div()
                .look(Look::new().tabular())
                .child(text)
                .into_any_element(),
        }
    }
}
