use dioxus::prelude::*;
use ndekoui_dioxus::icons::{GitBranchIcon, PlugIcon, ZapIcon};

use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{FieldId, Step, StepKind, choice_of, fields_of};

const KIND_PLATE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-md [--gem:var(--primary)] [&_svg]:size-4";

const EMPTY_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-4";

fn app_brand_of(step: &Step) -> Option<BrandSlug> {
    let tool_fields = fields_of(StepKind::Tool);
    let app_field = tool_fields.iter().find(|spec| spec.id == FieldId::App)?;
    let value = step.value_of(FieldId::App);
    let choice = choice_of(&app_field.look, value)?;
    choice.brand
}

/// What a step wears: a trigger and a condition the plate of their kind, an agent its own
/// picture, a tool the mark of the app it acts in.
#[component]
pub fn StepTile(step: Step) -> Element {
    if step.kind == StepKind::Trigger {
        return rsx! {
            span { "aria-hidden": "true", class: KIND_PLATE, ZapIcon {} }
        };
    }
    if step.kind == StepKind::Condition {
        return rsx! {
            span { "aria-hidden": "true", class: KIND_PLATE, GitBranchIcon {} }
        };
    }
    if step.kind == StepKind::Agent {
        let slot = step.series.unwrap_or(SeriesSlot::One);
        let color = series_color_of(slot);
        return rsx! {
            MeshTile { seed: step.id, color, size: MeshTileSize::Lg }
        };
    }
    if let Some(brand) = app_brand_of(&step) {
        return rsx! {
            BrandTile { brand, size: BrandTileSize::Lg }
        };
    }
    rsx! {
        span { "aria-hidden": "true", class: EMPTY_TILE, PlugIcon {} }
    }
}
