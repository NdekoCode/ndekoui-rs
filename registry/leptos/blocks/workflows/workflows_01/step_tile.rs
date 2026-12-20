use leptos::prelude::*;
use ndekoui_leptos::icons::{GitBranchIcon, PlugIcon, ZapIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{FieldId, Step, StepKind, choice_of, fields_of};

const KIND_PLATE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-md [--gem:var(--primary)] [&_svg]:size-4";

const EMPTY_TILE: &str = "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-4";

/// What a step wears, worked out once so the tile only draws again when it changes.
#[derive(Clone, Copy, PartialEq)]
enum Tile {
    Trigger,
    Condition,
    Agent {
        seed: &'static str,
        color: &'static str,
    },
    App(BrandSlug),
    NoApp,
}

fn app_brand_of(step: &Step) -> Option<BrandSlug> {
    let tool_fields = fields_of(StepKind::Tool);
    let app_field = tool_fields.iter().find(|spec| spec.id == FieldId::App)?;
    let value = step.value_of(FieldId::App);
    let choice = choice_of(&app_field.look, value)?;
    choice.brand
}

fn tile_of(step: &Step) -> Tile {
    if step.kind == StepKind::Trigger {
        return Tile::Trigger;
    }
    if step.kind == StepKind::Condition {
        return Tile::Condition;
    }
    if step.kind == StepKind::Agent {
        let slot = step.series.unwrap_or_default();
        let color = series_color_of(slot);
        return Tile::Agent {
            seed: step.id,
            color,
        };
    }
    let Some(brand) = app_brand_of(step) else {
        return Tile::NoApp;
    };
    Tile::App(brand)
}

fn tile_view_of(tile: Tile) -> AnyView {
    match tile {
        Tile::Trigger => view! {
            <span aria-hidden="true" class=KIND_PLATE>
                <ZapIcon />
            </span>
        }
        .into_any(),
        Tile::Condition => view! {
            <span aria-hidden="true" class=KIND_PLATE>
                <GitBranchIcon />
            </span>
        }
        .into_any(),
        Tile::Agent { seed, color } => view! {
            <MeshTile seed=seed.to_string() color=color.to_string() size=MeshTileSize::Lg />
        }
        .into_any(),
        Tile::App(brand) => view! { <BrandTile brand=brand size=BrandTileSize::Lg /> }.into_any(),
        Tile::NoApp => view! {
            <span aria-hidden="true" class=EMPTY_TILE>
                <PlugIcon />
            </span>
        }
        .into_any(),
    }
}

/// What a step wears: a trigger and a condition the plate of their kind, an agent its own picture,
/// a tool the mark of the app it acts in.
#[component]
pub fn StepTile(#[prop(into)] step: Signal<Step>) -> impl IntoView {
    let tile = Memo::new(move |_| step.with(tile_of));
    move || tile_view_of(tile.get())
}
