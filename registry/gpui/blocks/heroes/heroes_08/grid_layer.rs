use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, paint};

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{CELLS, GridCell, LIT_COUNT, ORDER};

const CELL_REM: f32 = 4.5;

fn board_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .bottom_0()
        .left_1_2()
        .w(rems(CELL_REM * 21.0))
        .translate_x(relative(-0.5))
}

/// A line on the left and on top of each cell. They fade out around the middle of the board.
fn grid_lines(cell: Pixels, line: Pixels, color: Hsla) -> paint::Picture {
    let cell = f32::from(cell);
    let line = f32::from(line);
    let ink = paint::hex(color);
    let opacity = color.a;
    paint::picture(move |size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let center_x = width * 0.5;
        let center_y = height * 0.45;
        let radius_x = width * 0.7;
        let radius_y = height * 0.8;
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">
<defs>
<pattern id="lines" width="{cell}" height="{cell}" patternUnits="userSpaceOnUse">
<rect width="{line}" height="{cell}" fill="{ink}" fill-opacity="{opacity}"/>
<rect x="{line}" width="{cell}" height="{line}" fill="{ink}" fill-opacity="{opacity}"/>
</pattern>
<radialGradient id="fade" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1"
 gradientTransform="translate({center_x} {center_y}) scale({radius_x} {radius_y})">
<stop offset="0.4" stop-color="#fff"/>
<stop offset="1" stop-color="#fff" stop-opacity="0"/>
</radialGradient>
<mask id="seen" maskUnits="userSpaceOnUse" width="{width}" height="{height}">
<rect width="{width}" height="{height}" fill="url(#fade)"/>
</mask>
</defs>
<rect width="{width}" height="{height}" fill="url(#lines)" mask="url(#seen)"/>
</svg>"##
        )
    })
}

fn cell_look(cell: &'static GridCell) -> Look {
    let row = cell.row as f32;
    let column = cell.column as f32;
    Look::new()
        .absolute()
        .top(rems(CELL_REM * row))
        .left(rems(CELL_REM * column))
        .flex()
        .size(rems(CELL_REM))
        .scale(0.9)
        .items_center()
        .justify_center()
        .opacity(0.0)
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .when_data("lit", |look| {
            look.scale(1.0).opacity(1.0).transition_duration(500)
        })
        .motion_reduce(|look| look.no_transition())
}

fn is_lit_at(step: i32, cell_index: i32) -> bool {
    let rank = ORDER
        .iter()
        .position(|&candidate| candidate as i32 == cell_index)
        .map_or(-1, |index| index as i32);
    let count = ORDER.len();
    let shifted = rank - step + count as i32;
    let distance = shifted % count as i32;
    distance < LIT_COUNT
}

pub struct GridLayer {
    key: Key,
    step: i32,
}

component!(GridLayer);
ndekoui_gpui::default_new!(GridLayer);

#[allow(dead_code)]
impl GridLayer {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            step: 0,
        }
    }

    pub fn step(mut self, step: i32) -> Self {
        self.step = step;
        self
    }
}

impl RenderOnce for GridLayer {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { step, .. } = self;

        let cell_size = rems(CELL_REM).to_pixels(window.rem_size());
        let lines = grid_lines(cell_size, theme().hairline, theme().border);
        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .absolute()
                    .inset_0()
                    .overflow_hidden(),
            )
            .data("aria-hidden", true)
            .child(
                div()
                    .look(board_look())
                    .child(lines.absolute().inset_0())
                    .children((0..).zip(CELLS.iter()).map(|(index, cell)| {
                        html::tag()
                            .key(cell.name)
                            .look(cell_look(cell))
                            .data("lit", is_lit_at(step, index))
                            .child(BrandTile::new().brand(cell.brand).size(BrandTileSize::Xxl))
                    })),
            )
    }
}
