use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ShuffleIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{ArtOptions, ArtStyle, AvatarArt, FaceFeature, PALETTES};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};

use super::model::Editor;

fn swatch_look() -> Look {
    Look::new()
        .cursor_pointer()
        .rounded_full()
        .p_0p5()
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.95))
        .motion_reduce(|look| look.no_transition())
}

fn part_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .flex()
        .min_w_0()
        .cursor_pointer()
        .flex_col()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn ring_of(is_chosen: bool) -> Look {
    if is_chosen {
        return Look::new().ring(px(2.0), theme().primary);
    }
    Look::new().ring_width(px(0.0))
}

fn style_segments() -> Vec<Segment> {
    let styles = ArtStyle::ALL.into_iter();
    let segments = styles.map(|style| Segment::new(style.label(), style.label()));
    segments.collect()
}

struct PaletteChoice {
    key: Key,
    index: usize,
    editor: Signal<Editor>,
}

component!(PaletteChoice);

impl PaletteChoice {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            editor,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for PaletteChoice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, editor, .. } = self;

        let editor = editor;
        let is_chosen = editor.read().draft.palette == index;
        let options: ArtOptions = editor.read().draft.art().with_palette(index);
        let name = PALETTES[index].name;
        html::button()
            .look(cn([swatch_look(), ring_of(is_chosen)]))
            .aria_label(format!("{name} colors"))
            .aria_pressed(is_chosen)
            .on_click(move |_| editor.write().change_palette(index))
            .child(AvatarArt::new().look(Look::new().size_9()).options(options))
    }
}

pub struct Picture {
    key: Key,
    editor: Signal<Editor>,
}

component!(Picture);

#[allow(dead_code)]
impl Picture {
    #[track_caller]
    pub fn new(editor: Signal<Editor>) -> Self {
        Self {
            key: Key::here(),
            editor,
        }
    }
}

impl RenderOnce for Picture {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { editor, .. } = self;

        let editor = editor;
        let draft = editor.read().draft.clone();
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_4())
                    .child(
                        AvatarArt::new()
                            .look(Look::new().size_20().flex_shrink_0())
                            .options(draft.art())
                            .label("Your picture"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_col()
                                    .items_start()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Picture"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child("Shown next to everything you write."),
                                    ),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .on_click({
                                        let editor = editor.clone();
                                        move |_| editor.write().shuffle()
                                    })
                                    .child(ShuffleIcon::new())
                                    .child("Try another"),
                            ),
                    ),
            )
            .child(
                Segments::new()
                    .look(Look::new().max_w_full().overflow_x_scroll())
                    .label("Picture style")
                    .value(draft.style.label())
                    .segments(style_segments())
                    .on_value_change({
                        let editor = editor.clone();
                        move |label: String| editor.write().change_style(&label)
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::Group)
                    .aria_label("Picture colors")
                    .children(
                        (0..PALETTES.len())
                            .map(|index| PaletteChoice::new(editor).key(index).index(index)),
                    ),
            )
            .when(draft.has_face(), |parent| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .grid()
                                .grid_cols(2)
                                .gap_2()
                                .at_container(px(512.0), |look| look.grid_cols(3)),
                        )
                        .children(FaceFeature::ALL.into_iter().map(|feature| {
                            html::button()
                                .key(feature.label())
                                .look(part_look())
                                .on_click({
                                    let editor = editor.clone();
                                    let feature = feature.clone();
                                    move |_| editor.write().next_choice(feature)
                                })
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(feature.label()),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .truncate()
                                                .text_size(px(13.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(editor.read().choice_label(feature)),
                                )
                        })),
                )
            })
    }
}
