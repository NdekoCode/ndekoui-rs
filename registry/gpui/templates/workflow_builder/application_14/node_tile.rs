use ndekoui_gpui::icons::{GitBranchIcon, HourglassIcon, RepeatIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;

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

fn keycap_look_of(size: TileSize) -> Look {
    match size {
        TileSize::Md => Look::new().size_5().rounded(px(5.0)),
        TileSize::Lg => Look::new().size_7().rounded(theme().radius_md),
    }
}

fn glyph_look_of(size: TileSize) -> Look {
    match size {
        TileSize::Md => Look::new().size_3(),
        TileSize::Lg => Look::new().size_4(),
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

fn glyph_of(logic: LogicKind, size: TileSize) -> AnyElement {
    let look = glyph_look_of(size);
    match logic {
        LogicKind::Branch => GitBranchIcon::new().look(look).into_any_element(),
        LogicKind::Approval => ShieldCheckIcon::new().look(look).into_any_element(),
        LogicKind::Wait => HourglassIcon::new().look(look).into_any_element(),
        LogicKind::Loop => RepeatIcon::new().look(look).into_any_element(),
    }
}

pub struct LogicTile {
    key: Key,
    logic: LogicKind,
    size: TileSize,
}

component!(LogicTile);

#[allow(dead_code)]
impl LogicTile {
    #[track_caller]
    pub fn new(logic: LogicKind) -> Self {
        Self {
            key: Key::here(),
            logic,
            size: Default::default(),
        }
    }

    pub fn size(mut self, size: TileSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for LogicTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { logic, size, .. } = self;

        let keycap = keycap_look_of(size);
        let look = cn([
            Look::new()
                .keycap_3d()
                .text_color(theme().muted_foreground)
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center(),
            keycap,
        ]);
        let glyph = glyph_of(logic, size);
        div().look(look).child(glyph)
    }
}

pub struct MarkTile {
    key: Key,
    mark: ToolMark,
    size: TileSize,
}

component!(MarkTile);

#[allow(dead_code)]
impl MarkTile {
    #[track_caller]
    pub fn new(mark: ToolMark) -> Self {
        Self {
            key: Key::here(),
            mark,
            size: Default::default(),
        }
    }

    pub fn size(mut self, size: TileSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for MarkTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mark, size, .. } = self;

        match mark {
            ToolMark::Brand(brand) => BrandTile::new()
                .brand(brand)
                .size(brand_size_of(size))
                .into_any_element(),
            ToolMark::Company(seed) => CompanyMark::new()
                .seed(seed)
                .size(company_size_of(size))
                .into_any_element(),
        }
    }
}

fn logic_of(kind: StepKind) -> LogicKind {
    match kind {
        StepKind::Branch => LogicKind::Branch,
        StepKind::Approval => LogicKind::Approval,
        StepKind::Wait => LogicKind::Wait,
        _ => LogicKind::Loop,
    }
}

pub struct StepTile {
    key: Key,
    step: Step,
    size: TileSize,
}

component!(StepTile);

#[allow(dead_code)]
impl StepTile {
    #[track_caller]
    pub fn new(step: Step) -> Self {
        Self {
            key: Key::here(),
            step,
            size: Default::default(),
        }
    }

    pub fn size(mut self, size: TileSize) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for StepTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, size, .. } = self;

        if let Step::Agent(agent) = &step {
            let color = series_color_of(agent.series);
            return MeshTile::new()
                .seed(agent.seed.clone())
                .color(color)
                .size(mesh_size_of(size))
                .into_any_element();
        }
        if let Some(setup) = tool_setup_of(&step) {
            let tool = tool_of(setup.tool_id);
            return MarkTile::new(tool.mark).size(size).into_any_element();
        }
        let logic = logic_of(step.kind());
        LogicTile::new(logic).size(size).into_any_element()
    }
}
