use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{
    ArtOptions, ArtPalette, ArtShape, ArtStyle, AvatarArt, PALETTES,
};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::art_option::card_look;

const SEED: &str = "Tidal Paper Co";

fn palette_row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_md)
        .px_2p5()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("aria-pressed", |look| {
            look.bg(theme().foreground.opacity(0.06))
        })
}

const STYLES: [ArtStyle; 4] = [
    ArtStyle::Tiles,
    ArtStyle::Rings,
    ArtStyle::Pixel,
    ArtStyle::Critter,
];

fn art_of(style: ArtStyle, palette: Option<usize>, shape: ArtShape) -> ArtOptions {
    let options = ArtOptions::new(SEED, style).with_shape(shape);
    ArtOptions { palette, ..options }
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

fn dot_style_of(color: &str) -> Look {
    Look::new().bg(css_color(color))
}

fn colors_of(palette: &ArtPalette) -> Vec<&'static str> {
    let mut colors = vec![palette.ground];
    colors.extend(palette.colors);
    colors
}

fn drawn_name() -> &'static str {
    let options = ArtOptions::new(SEED, ArtStyle::Tiles);
    PALETTES[options.palette_index()].name
}

struct PaletteRow {
    key: Key,
    name: &'static str,
    hint: Option<String>,
    colors: Vec<&'static str>,
    is_chosen: bool,
    on_pick: EventHandler<()>,
}

component!(PaletteRow);

impl PaletteRow {
    #[track_caller]
    pub fn new(colors: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            name: "",
            hint: None,
            colors,
            is_chosen: false,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = name;
        self
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn is_chosen(mut self, is_chosen: bool) -> Self {
        self.is_chosen = is_chosen;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(()) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for PaletteRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            name,
            hint,
            colors,
            is_chosen,
            on_pick,
            ..
        } = self;

        html::button()
            .look(palette_row_look())
            .aria_pressed(is_chosen)
            .on_click(move |_| on_pick.call(()))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1().truncate())
                    .child(name),
            )
            .when_some(hint, |parent, hint| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(hint),
                )
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .children_look(|look| look.not_first(|look| look.ml_neg_1())),
                    )
                    .children(colors.into_iter().map(|color| {
                        div().id(color).look(cn([
                            Look::new()
                                .ring(px(2.0), theme().card)
                                .size_4()
                                .rounded_full(),
                            dot_style_of(color),
                        ]))
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().primary_ink)
                            .flex()
                            .size_3p5()
                            .svg_look(|look| look.size_3p5()),
                    )
                    .when(is_chosen, |parent| parent.child(CheckIcon::new())),
            )
    }
}

pub struct AvatarGenerator04 {
    key: Key,
}

component!(AvatarGenerator04);
ndekoui_gpui::default_new!(AvatarGenerator04);

#[allow(dead_code)]
impl AvatarGenerator04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarGenerator04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let palette = use_signal(window, cx, || Some(1_usize));
        let shape_id = use_signal(window, cx, || "rounded".to_string());
        let shape = shape_named(&shape_id.read());
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(42.0))
                    .gap_1p5()
                    .p_1p5()
                    .sm(|look| look.grid_cols(2)),
            ]))
            .role(Role::Region)
            .aria_label("Avatar palette")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .justify_between()
                            .gap_6()
                            .rounded(theme().radius_lg)
                            .p_5(),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().grid_cols(2).gap_5())
                            .children(STYLES.into_iter().map(|style| {
                                AvatarArt::new()
                                    .key(style.label())
                                    .look(Look::new().size_20())
                                    .options(art_of(style, palette(), shape))
                                    .label(format!("{} style", style.label()))
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .rounded(theme().radius_lg)
                                    .p_2p5(),
                            )
                            .child(AvatarArt::new().look(Look::new().size_8()).options(art_of(
                                ArtStyle::Tiles,
                                palette(),
                                shape,
                            )))
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_col())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(SEED),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Fictional workspace, 12 members"),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().p_2())
                    .child(
                        Segments::new()
                            .label("Shape")
                            .value(shape_id())
                            .segments(shape_segments())
                            .on_value_change(move |id| shape_id.set(id)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .role(Role::Group)
                            .aria_label("Palette")
                            .child(
                                PaletteRow::new(Vec::new())
                                    .name("From the name")
                                    .hint(drawn_name().to_string())
                                    .is_chosen(palette().is_none())
                                    .on_pick({
                                        let palette = palette.clone();
                                        move |_| palette.set(None)
                                    }),
                            )
                            .children(PALETTES.iter().enumerate().map(|(index, choice)| {
                                PaletteRow::new(colors_of(choice))
                                    .key(choice.name)
                                    .name(choice.name)
                                    .is_chosen(palette() == Some(index))
                                    .on_pick({
                                        let palette = palette.clone();
                                        move |_| palette.set(Some(index))
                                    })
                            })),
                    ),
            )
    }
}
