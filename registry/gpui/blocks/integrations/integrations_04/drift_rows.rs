use gpui::{Role, hsla, rgb};
use ndekoui_gpui::frames::use_running_time;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{TOOLS, Tool, ToolId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DriftLayer {
    Grey,
    Colour,
}

#[derive(Clone, Copy)]
struct RowSpec {
    seconds: u32,
    is_reversed: bool,
    offset: usize,
}

const ROWS: [RowSpec; 3] = [
    RowSpec {
        seconds: 46,
        is_reversed: false,
        offset: 0,
    },
    RowSpec {
        seconds: 58,
        is_reversed: true,
        offset: 4,
    },
    RowSpec {
        seconds: 38,
        is_reversed: false,
        offset: 8,
    },
];

const COPIES: usize = 4;

/// Two copies pass, then the row starts over.
const LOOP_COPIES: usize = 2;

/// A tile and the gap after it, in rem.
const TILE_STEP: f32 = 3.25;

/// How far the row stands from its start, in rem.
fn offset_of(row: &RowSpec, time: f64) -> f32 {
    let duration = f64::from(row.seconds) * 1000.0;
    let turn = (time / duration).fract() as f32;
    let length = (LOOP_COPIES * TOOLS.len()) as f32 * TILE_STEP;
    if row.is_reversed {
        return -length * (1.0 - turn);
    }
    -length * turn
}

/// The colour of a brand without its hue.
fn grey_of(brand: BrandSlug) -> Hsla {
    let brand = brand.brand();
    let is_lost_in_the_dark = brand.too_dark_on_dark && theme().is_dark;
    if is_lost_in_the_dark {
        return theme().foreground;
    }
    let color = rgb(brand.hex);
    let light = color.r * 0.2126 + color.g * 0.7152 + color.b * 0.0722;
    hsla(0.0, 0.0, light, 1.0)
}

fn grey_mark(brand: BrandSlug) -> impl IntoElement {
    let ink = Look::new().size_5().text_color(grey_of(brand));
    div()
        .look(
            Look::new()
                .keycap_3d()
                .flex()
                .size_10()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .rounded(px(10.0)),
        )
        .child(BrandLogo::new().brand(brand).look(ink))
}

fn mark_of(brand: BrandSlug, is_connected: bool) -> AnyElement {
    if is_connected {
        let tile = BrandTile::new().brand(brand).size(BrandTileSize::Xxl);
        return tile.into_any_element();
    }
    grey_mark(brand).into_any_element()
}

fn grey_tile_look() -> Look {
    Look::new()
        .block()
        .cursor_pointer()
        .rounded(px(10.0))
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .hover(|look| look.opacity(1.0))
}

fn rotated_tools(offset: usize) -> Vec<&'static Tool> {
    let head = &TOOLS[offset..];
    let tail = &TOOLS[..offset];
    let mut tools: Vec<&'static Tool> = head.iter().collect();
    tools.extend(tail.iter());
    tools
}

fn quiet_of(is_connected: bool) -> Look {
    if is_connected {
        return Look::new();
    }
    Look::new().opacity(0.7)
}

struct GreyTile {
    key: Key,
    tool: &'static Tool,
    is_connected: bool,
    on_pick: EventHandler<ToolId>,
}

component!(GreyTile);

impl GreyTile {
    #[track_caller]
    pub fn new(tool: &'static Tool) -> Self {
        Self {
            key: Key::here(),
            tool,
            is_connected: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_connected(mut self, is_connected: bool) -> Self {
        self.is_connected = is_connected;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ToolId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for GreyTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool,
            is_connected,
            on_pick,
            ..
        } = self;

        let look = cn([grey_tile_look(), quiet_of(is_connected)]);
        let id = tool.id;
        html::button()
            .look(look)
            .tabindex(-1)
            .on_click({
                let id = id.clone();
                move |_| on_pick.call(id)
            })
            .child(mark_of(id, is_connected))
    }
}

struct Tile {
    key: Key,
    tool: &'static Tool,
    layer: DriftLayer,
    connected: Vec<ToolId>,
    on_pick: Option<EventHandler<ToolId>>,
}

component!(Tile);

impl Tile {
    #[track_caller]
    pub fn new(tool: &'static Tool, layer: DriftLayer, connected: Vec<ToolId>) -> Self {
        Self {
            key: Key::here(),
            tool,
            layer,
            connected,
            on_pick: None,
        }
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ToolId) + 'static) -> Self {
        self.on_pick = Some(Callback::new(on_pick));
        self
    }
}

impl RenderOnce for Tile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool,
            layer,
            connected,
            on_pick,
            ..
        } = self;

        let is_grey = layer == DriftLayer::Grey;
        let Some(pick) = on_pick else {
            return BrandTile::new()
                .brand(tool.id)
                .size(BrandTileSize::Xxl)
                .into_any_element();
        };
        if !is_grey {
            return BrandTile::new()
                .brand(tool.id)
                .size(BrandTileSize::Xxl)
                .into_any_element();
        }
        let is_connected = connected.contains(&tool.id);
        GreyTile::new(tool)
            .is_connected(is_connected)
            .on_pick(move |event| pick.call(event))
            .into_any_element()
    }
}

struct DriftRow {
    key: Key,
    row: RowSpec,
    time: f64,
    layer: DriftLayer,
    connected: Vec<ToolId>,
    on_pick: Option<EventHandler<ToolId>>,
}

component!(DriftRow);

impl DriftRow {
    #[track_caller]
    pub fn new(row: RowSpec, layer: DriftLayer, connected: Vec<ToolId>) -> Self {
        Self {
            key: Key::here(),
            row,
            time: 0.0,
            layer,
            connected,
            on_pick: None,
        }
    }

    pub fn time(mut self, time: f64) -> Self {
        self.time = time;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ToolId) + 'static) -> Self {
        self.on_pick = Some(Callback::new(on_pick));
        self
    }
}

impl RenderOnce for DriftRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            row,
            time,
            layer,
            connected,
            on_pick,
            ..
        } = self;

        let tools = rotated_tools(row.offset);
        let left = rems(offset_of(&row, time));
        div().look(Look::new().flex().overflow_hidden()).child(
            div()
                .look(
                    Look::new()
                        .relative()
                        .left(left)
                        .flex()
                        .w_fit()
                        .flex_shrink_0(),
                )
                .children((0..COPIES).map(|copy| {
                    div()
                        .id(copy)
                        .look(Look::new().flex().flex_shrink_0().gap_3().pr_3())
                        .role(Role::List)
                        .children(tools.iter().copied().map(|tool| {
                            div().id(tool.slug).child(
                                Tile::new(tool, layer, connected.clone()).when_some(
                                    on_pick.clone(),
                                    |parent, on_pick| {
                                        parent.on_pick(move |event| on_pick.call(event))
                                    },
                                ),
                            )
                        }))
                })),
        )
    }
}

pub struct DriftRows {
    key: Key,
    layer: DriftLayer,
    connected: Vec<ToolId>,
    is_held: bool,
    on_pick: Option<EventHandler<ToolId>>,
}

component!(DriftRows);

#[allow(dead_code)]
impl DriftRows {
    #[track_caller]
    pub fn new(layer: DriftLayer, connected: Vec<ToolId>) -> Self {
        Self {
            key: Key::here(),
            layer,
            connected,
            is_held: false,
            on_pick: None,
        }
    }

    /// The rows stop where they are.
    pub fn is_held(mut self, is_held: bool) -> Self {
        self.is_held = is_held;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(ToolId) + 'static) -> Self {
        self.on_pick = Some(Callback::new(on_pick));
        self
    }
}

impl RenderOnce for DriftRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            layer,
            connected,
            is_held,
            on_pick,
            ..
        } = self;

        let is_still = use_prefers_reduced_motion(window, cx)();
        let is_running = !is_held && !is_still;
        let time = use_running_time(window, cx, is_running);

        div()
            .look(
                Look::new()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_8()
                    .flex()
                    .flex_col()
                    .gap_3(),
            )
            .children(ROWS.iter().map(|row| {
                DriftRow::new(*row, layer, connected.clone())
                    .key(row.offset)
                    .time(time)
                    .when_some(on_pick.clone(), |parent, on_pick| {
                        parent.on_pick(move |event| on_pick.call(event))
                    })
            }))
    }
}
