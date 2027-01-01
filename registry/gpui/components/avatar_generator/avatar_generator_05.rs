use gpui::Role;
use ndekoui_gpui::icons::DownloadIcon;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{
    ArtOptions, ArtShape, ArtStyle, AvatarArt, avatar_data_url, avatar_svg,
};
use crate::components::ui::button::Button;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;

use super::parts::art_option::card_look;

const SEED: &str = "Wen Zhao";

const FILE_NAME: &str = "avatar-wen-zhao.svg";

const SIZES: [u32; 5] = [32, 64, 128, 256, 512];

/// The small squares that say the background is empty.
fn checker() -> impl IntoElement {
    let squares = paint::picture(|size, _| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let ink = paint::hex(theme().foreground);
        let radius = f32::from(theme().radius_lg);
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><defs><pattern id="checker" width="16" height="16" patternUnits="userSpaceOnUse"><path d="M8 0h8v8h-8zM0 8h8v8h-8z" fill="{ink}" fill-opacity="0.05"/></pattern></defs><rect width="{width}" height="{height}" rx="{radius}" fill="url(#checker)"/></svg>"##
        )
    });
    div()
        .look(Look::new().absolute().inset_0().z(-1))
        .data("aria-hidden", true)
        .child(squares)
}

/// The same text, whose lines end after any letter.
fn broken_anywhere(text: &str) -> String {
    let mut broken = String::with_capacity(text.len() * 2);
    for letter in text.chars() {
        broken.push(letter);
        broken.push('\u{200b}');
    }
    broken
}

fn art_of(shape: ArtShape) -> ArtOptions {
    ArtOptions::new(SEED, ArtStyle::Face)
        .with_palette(3)
        .with_shape(shape)
}

fn shape_named(id: &str) -> ArtShape {
    match id {
        "rounded" => ArtShape::Rounded,
        "square" => ArtShape::Square,
        _ => ArtShape::Circle,
    }
}

fn shape_segments() -> Vec<Segment> {
    vec![
        Segment::new("circle", "Circle"),
        Segment::new("rounded", "Rounded"),
        Segment::new("square", "Square"),
    ]
}

fn size_at(step: usize) -> u32 {
    SIZES[step.min(SIZES.len() - 1)]
}

fn step_of(values: &[f64]) -> usize {
    let first = values.first().copied().unwrap_or_default();
    first.round() as usize
}

fn preview_style_of(size: u32) -> Look {
    let shown = size.min(192);
    Look::new().w(px(shown as f32)).h(px(shown as f32))
}

fn weight_of(svg: &str) -> String {
    let kilobytes = svg.len() as f64 / 1000.0;
    format!("{kilobytes:.1} kB")
}

pub struct AvatarGenerator05 {
    key: Key,
}

component!(AvatarGenerator05);
ndekoui_gpui::default_new!(AvatarGenerator05);

#[allow(dead_code)]
impl AvatarGenerator05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarGenerator05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let step = use_signal(window, cx, || 2_usize);
        let shape_id = use_signal(window, cx, || "circle".to_string());
        let size = size_at(step());
        let options = art_of(shape_named(&shape_id.read()));
        let svg = avatar_svg(&options, size);
        let is_reduced = size > 192;
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(28.0))
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Export the avatar")
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .h_56()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg)
                            .max_sm(|look| look.h_64()),
                    )
                    .child(checker())
                    .child(
                        div()
                            .look(cn([Look::new().flex(), preview_style_of(size)]))
                            .child(
                                AvatarArt::new()
                                    .look(Look::new().size_full())
                                    .options(options.clone())
                                    .label(format!("Avatar of {SEED}")),
                            ),
                    )
                    .when(is_reduced, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .absolute()
                                        .right_2p5()
                                        .bottom_2()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("Shown smaller"),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .text_size(px(13.0)),
                            )
                            .child(div().child("Size"))
                            .child(
                                div()
                                    .look(Look::new().tabular())
                                    .child(format!("{size} by {size} px")),
                            ),
                    )
                    .child(
                        Slider::new()
                            .value(vec![step() as f64])
                            .max((SIZES.len() - 1) as f64)
                            .large_step(1.0)
                            .thumb_labels(vec!["Size".to_string()])
                            .on_value_change(move |values: Vec<f64>| step.set(step_of(&values))),
                    )
                    .child(
                        Segments::new()
                            .label("Shape")
                            .value(shape_id())
                            .segments(shape_segments())
                            .on_value_change(move |id| shape_id.set(id)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .items_start()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_2p5(),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .line_clamp(3)
                                    .min_w_0()
                                    .flex_1()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .child(broken_anywhere(&svg)),
                    )
                    .child(CopyButton::new().text(svg.clone()).label("Copy the SVG")),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("SVG, {}", weight_of(&svg))),
                    )
                    .child(
                        Button::new()
                            .href(avatar_data_url(&options, size))
                            .download(FILE_NAME)
                            .child(DownloadIcon::new())
                            .child("Download SVG"),
                    ),
            )
    }
}
