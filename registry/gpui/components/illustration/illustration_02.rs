use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::parts::models::{
    CHATGPT, CLAUDE, COMMAND, DEEPSEEK, GEMINI, GROK, LLAMA, MISTRAL, QWEN, SONAR, SceneModel,
};
use super::parts::use_scene_play::use_scene_play;

const FIRST_ROW_SECONDS: u32 = 46;

const ROW_SLOWDOWN_SECONDS: u32 = 8;

const CHIP_GAP_PX: u32 = 10;

const COPY_COUNT: usize = 4;

fn held_look() -> Look {
    Look::new()
        .group_hover("reel", |look| {
            look.children_look(|look| look.animation_paused())
        })
        .group_focus_visible("reel", |look| {
            look.children_look(|look| look.animation_paused())
        })
        .group_data("reel", "held=true", |look| {
            look.children_look(|look| look.animation_paused())
        })
}

fn reel_look() -> Look {
    Look::new()
        .group("reel")
        .flex()
        .w_full()
        .max_w(rems(34.0))
        .flex_col()
        .gap_1()
        .rounded(theme().radius_xl)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn row_look() -> Look {
    Look::new()
        .group("marquee")
        .flex()
        .overflow_hidden()
        .mask_fade(Edge::Left, relative(0.0), relative(0.15))
        .mask_fade(Edge::Right, relative(0.0), relative(0.15))
        .motion_reduce(|look| look.no_mask())
}

fn track_look() -> Look {
    Look::new()
        .flex()
        .w_fit()
        .motion_safe(|look| look.animate(Animation::Marquee))
        .motion_reduce(|look| look.w_full())
}

fn reverse_look() -> Look {
    Look::new()
}

fn pause_look() -> Look {
    Look::new()
        .group_hover("marquee", |look| look.animation_paused())
        .group_focus_within("marquee", |look| look.animation_paused())
}

fn copy_look() -> Look {
    Look::new()
        .flex()
        .flex_shrink_0()
        .using(|look, vars| look.gap(vars.px("marquee-gap")))
        .items_center()
        .using(|look, vars| look.pr(vars.px("marquee-gap")))
}

fn repeated_copy_look() -> Look {
    Look::new().motion_reduce(|look| look.hidden())
}

fn first_copy_look() -> Look {
    Look::new().motion_reduce(|look| look.w_full().flex_wrap().justify_center().pr_0())
}

fn chip_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_9()
        .flex_shrink_0()
        .items_center()
        .gap_2()
        .rounded_full()
        .pl_1()
        .pr_3p5()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn duration_of(row_index: usize) -> u32 {
    let row = row_index as u32;
    let slowdown = row * ROW_SLOWDOWN_SECONDS;
    FIRST_ROW_SECONDS + slowdown
}

fn is_odd_row(row_index: usize) -> bool {
    row_index % 2 == 1
}

fn look_when(is_set: bool, look: Look) -> Look {
    if is_set {
        return look;
    }
    Look::new()
}

fn copy_look_of(is_repeated: bool) -> Look {
    let repeated = look_when(is_repeated, repeated_copy_look());
    let first = look_when(!is_repeated, first_copy_look());
    cn([copy_look(), repeated, first])
}

fn hidden_from_readers_of(is_repeated: bool) -> Option<&'static str> {
    if is_repeated {
        return Some("true");
    }
    None
}

struct ModelChip {
    key: Key,
    model: SceneModel,
}

component!(ModelChip);

impl ModelChip {
    #[track_caller]
    pub fn new(model: SceneModel) -> Self {
        Self {
            key: Key::here(),
            model,
        }
    }
}

impl RenderOnce for ModelChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { model, .. } = self;

        div()
            .look(chip_look())
            .child(
                BrandTile::new()
                    .look(Look::new().rounded_full())
                    .brand(model.brand)
                    .size(BrandTileSize::Lg),
            )
            .child(model.name)
    }
}

struct ModelRow {
    key: Key,
    row: &'static [SceneModel],
    row_index: usize,
}

component!(ModelRow);

impl ModelRow {
    #[track_caller]
    pub fn new(row: &'static [SceneModel]) -> Self {
        Self {
            key: Key::here(),
            row,
            row_index: 0,
        }
    }

    pub fn row_index(mut self, row_index: usize) -> Self {
        self.row_index = row_index;
        self
    }
}

impl RenderOnce for ModelRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { row, row_index, .. } = self;

        let duration = duration_of(row_index);
        let own_row_look = cn([row_look(), Look::new().py_1(), held_look()]);
        let is_reversed = is_odd_row(row_index);
        let reverse = look_when(is_reversed, reverse_look());
        let own_track_look = cn([track_look(), reverse, pause_look()]);
        div()
            .look(cn([
                Look::new()
                    .var("marquee-gap", px(CHIP_GAP_PX as f32))
                    .var("marquee-duration", duration as f32 * 1000.0),
                own_row_look,
            ]))
            .child(
                div()
                    .look(own_track_look)
                    .children((0..COPY_COUNT).map(|index| {
                        html::tag()
                            .key(index)
                            .look(copy_look_of(index > 0))
                            .data("aria-hidden", hidden_from_readers_of(index > 0).is_some())
                            .inert(index > 0)
                            .children(row.iter().map(|model| ModelChip::new(*model).key(model.id)))
                    })),
            )
    }
}

struct ModelReel {
    key: Key,
    rows: &'static [&'static [SceneModel]],
    label: &'static str,
    look: Option<Look>,
}

component!(ModelReel);

impl ModelReel {
    #[track_caller]
    pub fn new(rows: &'static [&'static [SceneModel]]) -> Self {
        Self {
            key: Key::here(),
            rows,
            label: "Models",
            look: None,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ModelReel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            rows, label, look, ..
        } = self;

        let play = use_scene_play(window, cx);
        let is_held = !play.is_playing;
        let caller_look = look.unwrap_or_default();
        let own_reel_look = cn([reel_look(), caller_look]);
        html::tag()
            .look(own_reel_look)
            .role(Role::Group)
            .aria_label(format!(
                "{label}, a moving list that holds still while it has the focus"
            ))
            .tabindex(0)
            .data("held", is_held)
            .children(
                rows.iter()
                    .enumerate()
                    .map(|(row_index, row)| ModelRow::new(row).key(row_index).row_index(row_index)),
            )
            .child(play.probe())
    }
}

const FIRST_ROW: [SceneModel; 5] = [CLAUDE, CHATGPT, GEMINI, MISTRAL, DEEPSEEK];

const SECOND_ROW: [SceneModel; 5] = [LLAMA, GROK, QWEN, COMMAND, SONAR];

const ROWS: [&[SceneModel]; 2] = [&FIRST_ROW, &SECOND_ROW];

pub struct Illustration02 {
    key: Key,
}

component!(Illustration02);
ndekoui_gpui::default_new!(Illustration02);

#[allow(dead_code)]
impl Illustration02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        ModelReel::new(&ROWS)
    }
}
