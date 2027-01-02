use ndekoui_gpui::icons::{GitBranchIcon, PlugIcon, ZapIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{FieldId, Step, StepKind, choice_of, fields_of};

fn kind_plate_look() -> Look {
    Look::new()
        .gem_plate(theme().primary)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

fn empty_tile_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .svg_look(|look| look.size_4())
}

fn app_brand_of(step: &Step) -> Option<BrandSlug> {
    let tool_fields = fields_of(StepKind::Tool);
    let app_field = tool_fields.iter().find(|spec| spec.id == FieldId::App)?;
    let value = step.value_of(FieldId::App);
    let choice = choice_of(&app_field.look, value)?;
    choice.brand
}

pub struct StepTile {
    key: Key,
    step: Step,
}

component!(StepTile);

#[allow(dead_code)]
impl StepTile {
    #[track_caller]
    pub fn new(step: Step) -> Self {
        Self {
            key: Key::here(),
            step,
        }
    }
}

impl RenderOnce for StepTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        if step.kind == StepKind::Trigger {
            return div()
                .look(kind_plate_look())
                .child(ZapIcon::new())
                .into_any_element();
        }
        if step.kind == StepKind::Condition {
            return div()
                .look(kind_plate_look())
                .child(GitBranchIcon::new())
                .into_any_element();
        }
        if step.kind == StepKind::Agent {
            let slot = step.series.unwrap_or(SeriesSlot::One);
            let color = series_color_of(slot);
            return MeshTile::new()
                .seed(step.id)
                .color(color)
                .size(MeshTileSize::Lg)
                .into_any_element();
        }
        if let Some(brand) = app_brand_of(&step) {
            return BrandTile::new()
                .brand(brand)
                .size(BrandTileSize::Lg)
                .into_any_element();
        }
        div()
            .look(empty_tile_look())
            .child(PlugIcon::new())
            .into_any_element()
    }
}
