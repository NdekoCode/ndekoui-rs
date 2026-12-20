use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{GitBranchIcon, HourglassIcon, RepeatIcon, ShieldCheckIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::catalog::LogicKind;
use super::model::{Step, StepKind, tool_setup_of};
use super::tools::{ToolMark, tool_of};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TileSize {
    Md,
    #[default]
    Lg,
}

/// `KEYCAP_CLASS[size]`.
fn keycap_class_of(size: TileSize) -> &'static str {
    match size {
        TileSize::Md => "size-5 rounded-[5px]",
        TileSize::Lg => "size-7 rounded-md",
    }
}

/// `GLYPH_CLASS[size]`.
fn glyph_class_of(size: TileSize) -> &'static str {
    match size {
        TileSize::Md => "size-3",
        TileSize::Lg => "size-4",
    }
}

fn brand_size_of(size: TileSize) -> BrandTileSize {
    match size {
        TileSize::Md => BrandTileSize::Md,
        TileSize::Lg => BrandTileSize::Lg,
    }
}

fn company_size_of(size: TileSize) -> CompanyMarkSize {
    match size {
        TileSize::Md => CompanyMarkSize::Md,
        TileSize::Lg => CompanyMarkSize::Lg,
    }
}

fn mesh_size_of(size: TileSize) -> MeshTileSize {
    match size {
        TileSize::Md => MeshTileSize::Md,
        TileSize::Lg => MeshTileSize::Lg,
    }
}

/// `LOGIC_ICON[logic]`, drawn at the size of the tile.
fn glyph_view_of(logic: LogicKind, size: TileSize) -> AnyView {
    let class = glyph_class_of(size);
    match logic {
        LogicKind::Branch => view! { <GitBranchIcon class=class /> }.into_any(),
        LogicKind::Approval => view! { <ShieldCheckIcon class=class /> }.into_any(),
        LogicKind::Wait => view! { <HourglassIcon class=class /> }.into_any(),
        LogicKind::Loop => view! { <RepeatIcon class=class /> }.into_any(),
    }
}

/// A step of logic belongs to no product, so it wears a key cap with the icon of what it does.
#[component]
pub fn LogicTile(
    #[prop(into)] logic: Signal<LogicKind>,
    #[prop(optional)] size: TileSize,
) -> impl IntoView {
    let keycap = keycap_class_of(size);
    let class = cn(&[
        "keycap-3d text-muted-foreground inline-flex shrink-0 items-center justify-center",
        keycap,
    ]);
    view! {
        <span aria-hidden="true" class=class>
            {move || glyph_view_of(logic.get(), size)}
        </span>
    }
}

fn mark_view_of(mark: ToolMark, size: TileSize) -> AnyView {
    match mark {
        ToolMark::Brand(brand) => {
            let brand_size = brand_size_of(size);
            view! { <BrandTile brand=brand size=brand_size /> }.into_any()
        }
        ToolMark::Company(seed) => {
            let company_size = company_size_of(size);
            view! { <CompanyMark seed=seed.to_string() size=company_size /> }.into_any()
        }
    }
}

#[component]
pub fn MarkTile(
    #[prop(into)] mark: Signal<ToolMark>,
    #[prop(optional)] size: TileSize,
) -> impl IntoView {
    move || mark_view_of(mark.get(), size)
}

/// What a step wears, worked out once so the tile only draws again when it changes.
#[derive(Clone, Debug, PartialEq)]
enum Tile {
    Agent { seed: String, color: &'static str },
    Mark(ToolMark),
    Logic(LogicKind),
}

/// The logic a step of logic stands for. Only a branch, an approval, a wait or a loop reach it.
fn logic_of(kind: StepKind) -> LogicKind {
    match kind {
        StepKind::Branch => LogicKind::Branch,
        StepKind::Approval => LogicKind::Approval,
        StepKind::Wait => LogicKind::Wait,
        _ => LogicKind::Loop,
    }
}

fn tile_of(step: &Step) -> Tile {
    if let Step::Agent(agent) = step {
        let color = series_color_of(agent.series);
        let seed = agent.seed.clone();
        return Tile::Agent { seed, color };
    }
    if let Some(setup) = tool_setup_of(step) {
        let tool = tool_of(setup.tool_id);
        return Tile::Mark(tool.mark);
    }
    let logic = logic_of(step.kind());
    Tile::Logic(logic)
}

fn tile_view_of(tile: Tile, size: TileSize) -> AnyView {
    match tile {
        Tile::Agent { seed, color } => {
            let mesh_size = mesh_size_of(size);
            view! { <MeshTile seed=seed color=color.to_string() size=mesh_size /> }.into_any()
        }
        Tile::Mark(mark) => view! { <MarkTile mark=mark size=size /> }.into_any(),
        Tile::Logic(logic) => view! { <LogicTile logic=logic size=size /> }.into_any(),
    }
}

/// An agent wears a picture in its series colour, a step of a product the mark of the product.
#[component]
pub fn StepTile(
    #[prop(into)] step: Signal<Step>,
    #[prop(optional)] size: TileSize,
) -> impl IntoView {
    let tile = Memo::new(move |_| step.with(tile_of));
    move || tile_view_of(tile.get(), size)
}
