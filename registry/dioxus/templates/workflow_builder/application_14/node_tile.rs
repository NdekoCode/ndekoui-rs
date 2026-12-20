use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{GitBranchIcon, HourglassIcon, RepeatIcon, ShieldCheckIcon};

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
fn glyph_of(logic: LogicKind, size: TileSize) -> Element {
    let class = glyph_class_of(size);
    match logic {
        LogicKind::Branch => rsx! {
            GitBranchIcon { class }
        },
        LogicKind::Approval => rsx! {
            ShieldCheckIcon { class }
        },
        LogicKind::Wait => rsx! {
            HourglassIcon { class }
        },
        LogicKind::Loop => rsx! {
            RepeatIcon { class }
        },
    }
}

/// A step of logic belongs to no product, so it wears a key cap with the icon of what it does.
#[component]
pub fn LogicTile(logic: LogicKind, #[props(default)] size: TileSize) -> Element {
    let keycap = keycap_class_of(size);
    let class = cn(&[
        "keycap-3d text-muted-foreground inline-flex shrink-0 items-center justify-center",
        keycap,
    ]);
    let glyph = glyph_of(logic, size);
    rsx! {
        span { "aria-hidden": "true", class, {glyph} }
    }
}

#[component]
pub fn MarkTile(mark: ToolMark, #[props(default)] size: TileSize) -> Element {
    match mark {
        ToolMark::Brand(brand) => rsx! {
            BrandTile { brand, size: brand_size_of(size) }
        },
        ToolMark::Company(seed) => rsx! {
            CompanyMark { seed, size: company_size_of(size) }
        },
    }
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

/// An agent wears a picture in its series colour, a step of a product the mark of the product.
#[component]
pub fn StepTile(step: Step, #[props(default)] size: TileSize) -> Element {
    if let Step::Agent(agent) = &step {
        let color = series_color_of(agent.series);
        return rsx! {
            MeshTile {
                seed: agent.seed.clone(),
                color,
                size: mesh_size_of(size),
            }
        };
    }
    if let Some(setup) = tool_setup_of(&step) {
        let tool = tool_of(setup.tool_id);
        return rsx! {
            MarkTile { mark: tool.mark, size }
        };
    }
    let logic = logic_of(step.kind());
    rsx! {
        LogicTile { logic, size }
    }
}
