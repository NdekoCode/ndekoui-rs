use ndekoui_gpui::paint::{self, Shape, Vector};
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::MediaPlayer;

use super::drawing::{HOLES, awl_of, board_of, has_hole, page_turn_of, pages_of, progress_of};
use super::model::SceneKind;

const VIEW_WIDTH: f32 = 320.0;

const VIEW_HEIGHT: f32 = 180.0;

/// Where the book is folded.
const FOLD_X: f32 = 160.0;

const PAGE_WIDTH: f32 = 90.0;

/// The pages are pressed down on this line.
const PRESS_Y: f32 = 150.0;

const THREAD: &str =
    "M160 90C140 70 120 70 100 90 130 116 190 116 220 90 200 70 180 70 160 90L172 60 148 62 160 90";

/// The greys of the drawing are the same in both themes: it shows a lit table.
fn paper_shade() -> Hsla {
    rgb(0xe5e5e5).into()
}

fn steel() -> Hsla {
    rgb(0xd4d4d4).into()
}

fn iron() -> Hsla {
    rgb(0xa3a3a3).into()
}

fn table() -> Hsla {
    paint::mix(theme().series_2, black(), 0.28)
}

fn filled(shape: Shape, color: Hsla) -> Shape {
    shape.look(Look::new().fill(color))
}

fn crease(shape: Shape) -> Shape {
    let look = Look::new()
        .fill_none()
        .stroke(black().opacity(0.3))
        .stroke_width(px(1.0));
    shape.look(look)
}

fn fold(table: Vector, progress: f64) -> Vector {
    let mut table = table.shape(filled(paint::rect(70.0, 40.0, 90.0, 100.0, 0.0), white()));
    for line in 0..5 {
        let top = 58.0 + line as f32 * 14.0;
        let words = paint::rect(80.0, top, 64.0, 2.0, 0.0);
        table = table.shape(filled(words, black().opacity(0.15)));
    }
    let turn = page_turn_of(progress) as f32;
    let width = PAGE_WIDTH * turn.abs();
    let left = match turn < 0.0 {
        true => FOLD_X - width,
        false => FOLD_X,
    };
    let page = paint::rect(left, 40.0, width, 100.0, 0.0);
    table
        .shape(filled(page, paper_shade()))
        .shape(crease(paint::line((FOLD_X, 40.0), (FOLD_X, 140.0))))
}

fn pierce(table: Vector, progress: f64) -> Vector {
    let sheet = paint::path("M60 118 160 104 260 118 260 132 160 118 60 132Z");
    let edge = paint::path("M60 132 160 118 260 132");
    let mut table = table.shape(filled(sheet, white())).shape(crease(edge));
    for (index, hole) in HOLES.into_iter().enumerate() {
        if has_hole(progress, index) {
            let pierced = paint::circle(hole as f32, 116.0, 3.0);
            table = table.shape(filled(pierced, black()));
        }
    }
    let (left, depth) = awl_of(progress);
    let place = format!("translate({left:.1} {depth:.1})");
    let handle = paint::rect(-6.0, 18.0, 12.0, 34.0, 5.0);
    let point = paint::path("M-2 52 2 52 0 82Z");
    table
        .shape(filled(handle, theme().series_3).attribute("transform", &place))
        .shape(filled(point, steel()).attribute("transform", &place))
}

fn stitch(table: Vector, progress: f64) -> Vector {
    let sheet = paint::rect(60.0, 50.0, 200.0, 80.0, 2.0);
    let mut table = table.shape(filled(sheet, white()));
    for hole in HOLES {
        let hole = paint::circle(hole as f32, 90.0, 3.5);
        table = table.shape(filled(hole, black()));
    }
    let look = Look::new()
        .fill_none()
        .stroke(theme().series_1)
        .stroke_width(px(3.0));
    let thread = paint::path(THREAD)
        .look(look)
        .attribute("pathLength", 1)
        .attribute("stroke-linecap", "round")
        .attribute("stroke-linejoin", "round")
        .attribute("stroke-dasharray", 1)
        .attribute("stroke-dashoffset", 1.0 - progress);
    table.shape(thread)
}

fn press(table: Vector, progress: f64) -> Vector {
    let wood = theme().series_3;
    let base = paint::rect(70.0, PRESS_Y, 180.0, 10.0, 2.0);
    let mut table = table.shape(filled(base, wood));
    let height = pages_of(progress) as f32;
    for page in 0..8 {
        let top = 94.0 + page as f32 * 7.0;
        let above_base = PRESS_Y - top;
        let pressed_top = PRESS_Y - above_base * height;
        let sheet = paint::rect(90.0, pressed_top, 140.0, 6.0 * height, 0.0);
        table = table.shape(filled(sheet, white()));
    }
    let drop = board_of(progress) as f32;
    let board = paint::rect(70.0, 38.0 + drop, 180.0, 10.0, 2.0);
    let weight = paint::rect(130.0, 12.0 + drop, 60.0, 26.0, 4.0);
    table
        .shape(filled(board, wood))
        .shape(filled(weight, iron()))
}

pub struct Scene {
    key: Key,
    player: MediaPlayer,
    kind: SceneKind,
}

component!(Scene);

#[allow(dead_code)]
impl Scene {
    #[track_caller]
    pub fn new(player: MediaPlayer, kind: SceneKind) -> Self {
        Self {
            key: Key::here(),
            player,
            kind,
        }
    }
}

impl RenderOnce for Scene {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { player, kind, .. } = self;

        let progress = progress_of(player.position(), player.duration());
        let table = paint::vector(VIEW_WIDTH, VIEW_HEIGHT)
            .look(Look::new().size_full().bg(table()))
            .data("aria-hidden", true);
        match kind {
            SceneKind::Fold => fold(table, progress),
            SceneKind::Pierce => pierce(table, progress),
            SceneKind::Stitch => stitch(table, progress),
            SceneKind::Press => press(table, progress),
        }
    }
}
