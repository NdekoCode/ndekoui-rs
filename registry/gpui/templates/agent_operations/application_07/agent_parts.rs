use ndekoui_gpui::html;
use ndekoui_gpui::icons::BookIcon;
use ndekoui_gpui::number_format::{Currency, NumberFormatOptions, NumberStyle};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{AgentStatus, SeriesSlot, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::ToolMeta;

const STATUS_ORDER: [AgentStatus; 5] = [
    AgentStatus::Idle,
    AgentStatus::Running,
    AgentStatus::Waiting,
    AgentStatus::Failed,
    AgentStatus::Done,
];

fn dot_look() -> Look {
    Look::new()
        .size_1p5()
        .flex_shrink_0()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

const SMALL_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(3),
    maximum_fraction_digits: Some(3),
    ..NumberFormatOptions::new()
};

const LARGE_COST: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    minimum_fraction_digits: Some(2),
    maximum_fraction_digits: Some(2),
    ..NumberFormatOptions::new()
};

pub fn agent_status_word_of(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Idle => "Idle",
        AgentStatus::Running => "Running",
        AgentStatus::Waiting => "Waiting on you",
        AgentStatus::Failed => "Failed",
        AgentStatus::Done => "Done",
    }
}

pub fn agent_status_words() -> Vec<String> {
    let words = STATUS_ORDER.iter();
    let words = words.map(|status| agent_status_word_of(*status).to_string());
    words.collect()
}

fn dot_tone_of(status: AgentStatus) -> Look {
    match status {
        AgentStatus::Idle => Look::new().bg(theme().muted_foreground.opacity(0.45)),
        AgentStatus::Running => Look::new().bg(theme().info),
        AgentStatus::Waiting => Look::new().bg(theme().warning),
        AgentStatus::Failed => Look::new().bg(theme().destructive),
        AgentStatus::Done => Look::new().bg(theme().success),
    }
}

fn pulse_of(is_live: bool) -> Look {
    if is_live {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

fn cost_format_of(usd: f64) -> NumberFormatOptions {
    if usd < 1.0 {
        return SMALL_COST;
    }
    LARGE_COST
}

pub struct StatusDot {
    key: Key,
    status: AgentStatus,
    is_pulsing: bool,
}

component!(StatusDot);

#[allow(dead_code)]
impl StatusDot {
    #[track_caller]
    pub fn new(status: AgentStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            is_pulsing: false,
        }
    }

    pub fn is_pulsing(mut self, is_pulsing: bool) -> Self {
        self.is_pulsing = is_pulsing;
        self
    }
}

impl RenderOnce for StatusDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            status, is_pulsing, ..
        } = self;

        let is_running = status == AgentStatus::Running;
        let is_live = is_running && is_pulsing;
        let look = cn([dot_look(), dot_tone_of(status), pulse_of(is_live)]);
        div().look(look).data("aria-hidden", true)
    }
}

pub struct AgentTile {
    key: Key,
    name: String,
    series: SeriesSlot,
    size: MeshTileSize,
    look: Option<Look>,
}

component!(AgentTile);

#[allow(dead_code)]
impl AgentTile {
    #[track_caller]
    pub fn new(series: SeriesSlot) -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            series,
            size: MeshTileSize::Lg,
            look: None,
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn size(mut self, size: MeshTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for AgentTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            series,
            size,
            look,
            ..
        } = self;

        let color = series_color_of(series);
        MeshTile::new()
            .look(look.unwrap_or_default())
            .seed(name)
            .color(color)
            .size(size)
    }
}

pub struct ToolTile {
    key: Key,
    tool: &'static ToolMeta,
}

component!(ToolTile);

#[allow(dead_code)]
impl ToolTile {
    #[track_caller]
    pub fn new(tool: &'static ToolMeta) -> Self {
        Self {
            key: Key::here(),
            tool,
        }
    }
}

impl RenderOnce for ToolTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tool, .. } = self;

        if let Some(brand) = tool.brand {
            return BrandTile::new()
                .brand(brand)
                .size(BrandTileSize::Lg)
                .title(tool.name)
                .into_any_element();
        }
        html::tag()
            .look(keycap_look())
            .title(tool.name)
            .child(BookIcon::new().look(Look::new().size_3p5()))
            .child(div().look(Look::new().sr_only()).child(tool.name))
            .into_any_element()
    }
}

pub struct CostFigure {
    key: Key,
    usd: f64,
    look: Look,
}

component!(CostFigure);
ndekoui_gpui::default_new!(CostFigure);

#[allow(dead_code)]
impl CostFigure {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            usd: 0.0,
            look: Look::new(),
        }
    }

    pub fn usd(mut self, usd: f64) -> Self {
        self.usd = usd;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CostFigure {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { usd, look, .. } = self;

        let format = cost_format_of(usd);
        let figure_look = cn([Look::new().tabular(), look]);
        MotionNumber::new()
            .look(figure_look)
            .value(usd)
            .format(format)
    }
}
