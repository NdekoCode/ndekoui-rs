use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{DiceIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{
    ArtOptions, ArtPalette, ArtShape, ArtStyle, AvatarArt, FaceChoices, FaceFeature, PALETTES,
};
use crate::components::ui::button::{Button, ButtonVariant};

use super::parts::art_option::{ArtOption, card_look};

const SEED: &str = "builder";

fn tab_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .h_7()
        .flex_shrink_0()
        .cursor_pointer()
        .rounded(theme().radius_md)
        .px_2p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .when_data("aria-selected", |look| {
            look.bg(theme().card)
                .text_color(theme().foreground)
                .ring(theme().hairline, theme().border)
        })
}

fn ground_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .size_6()
        .cursor_pointer()
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .active(|look| look.scale(0.9))
        .when_data("aria-pressed", |look| {
            look.ring(px(2.0), theme().foreground.opacity(0.6))
        })
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Appearance {
    face: FaceChoices,
    palette: usize,
}

fn first_look() -> Appearance {
    let face = FaceChoices::default()
        .with(FaceFeature::Skin, 2)
        .with(FaceFeature::Hair, 1)
        .with(FaceFeature::HairColor, 1)
        .with(FaceFeature::Eyes, 0)
        .with(FaceFeature::Mouth, 0)
        .with(FaceFeature::Extra, 1);
    Appearance { face, palette: 0 }
}

fn drawn_look(number: usize) -> Appearance {
    let mut face = FaceChoices::default();
    for (index, feature) in FaceFeature::ALL.into_iter().enumerate() {
        let count = feature.choices().len();
        let choice = (number * (index * 2 + 3) + index) % count;
        face = face.with(feature, choice);
    }
    Appearance {
        face,
        palette: number % PALETTES.len(),
    }
}

fn art_of(look: Appearance) -> ArtOptions {
    let options = ArtOptions::new(SEED, ArtStyle::Face).with_face(look.face);
    options.with_palette(look.palette)
}

fn with_choice(look: Appearance, feature: FaceFeature, choice: usize) -> Appearance {
    Appearance {
        face: look.face.with(feature, choice),
        ..look
    }
}

fn ground_style_of(palette: &ArtPalette) -> Look {
    let ground = palette.ground;
    Look::new().bg(css_color(ground))
}

pub struct AvatarGenerator02 {
    key: Key,
}

component!(AvatarGenerator02);
ndekoui_gpui::default_new!(AvatarGenerator02);

#[allow(dead_code)]
impl AvatarGenerator02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarGenerator02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = use_signal(window, cx, first_look);
        let history = use_signal(window, cx, Vec::<Appearance>::new);
        let feature = use_signal(window, cx, || FaceFeature::Hair);
        let number = use_signal(window, cx, || 1_usize);
        let current = look();
        let change = {
            let history = history.clone();
            let look = look.clone();
            move |next: Appearance| {
                let before = *look.peek();
                if before == next {
                    return;
                }
                history.write().push(before);
                look.set(next);
            }
        };
        let undo = {
            let history = history.clone();
            move |_| {
                let before = history.write().pop();
                if let Some(before) = before {
                    look.set(before);
                }
            }
        };
        let draw = {
            let change = change.clone();
            move |_| {
                let next = *number.peek() + 1;
                number.set(next);
                change(drawn_look(next));
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(42.0))
                    .gap_1p5()
                    .p_1p5()
                    .sm(|look| look.grid_columns(&[Track::Rem(15.0), Track::Fr(1.0)])),
            ]))
            .role(Role::Region)
            .aria_label("Avatar builder")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_5()
                            .rounded(theme().radius_lg)
                            .px_4()
                            .py_6(),
                    )
                    .child(
                        AvatarArt::new()
                            .look(Look::new().size(rems(9.0)))
                            .options(art_of(current))
                            .label("Your avatar"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_2())
                            .role(Role::Group)
                            .aria_label("Background")
                            .children(PALETTES.iter().enumerate().map(|(index, palette)| {
                                html::button()
                                    .key(palette.name)
                                    .look(cn([ground_look(), ground_style_of(palette)]))
                                    .aria_pressed(index == current.palette)
                                    .aria_label(palette.name)
                                    .on_click({
                                        let change = change.clone();
                                        let current = current.clone();
                                        move |_| {
                                            change(Appearance {
                                                palette: index,
                                                ..current
                                            })
                                        }
                                    })
                            })),
                    )
                    .child(
                        div()
                            .look(Look::new().mt_auto().flex().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(draw)
                                    .child(DiceIcon::new())
                                    .child("Surprise me"),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .disabled(history.read().is_empty())
                                    .on_click(undo)
                                    .child(UndoIcon::new())
                                    .child("Undo"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_3().p_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .gap_0p5()
                                    .overflow_x_scroll()
                                    .rounded(theme().radius_lg)
                                    .p_0p5(),
                            )
                            .role(Role::TabList)
                            .aria_label("Part of the face")
                            .children(FaceFeature::ALL.into_iter().map(|choice| {
                                html::button()
                                    .key(choice.label())
                                    .look(tab_look())
                                    .role(Role::Tab)
                                    .aria_selected(feature() == choice)
                                    .on_click({
                                        let choice = choice.clone();
                                        let feature = feature.clone();
                                        move |_| feature.set(choice)
                                    })
                                    .child(choice.label())
                            })),
                    )
                    .child(
                        div()
                            .id(feature().label())
                            .look(
                                Look::new()
                                    .grid()
                                    .min_h_56()
                                    .grid_cols(3)
                                    .content_start()
                                    .gap_1()
                                    .transition(Moves::OPACITY, 150, Curve::Default)
                                    .starting(|look| look.opacity(0.0)),
                            )
                            .role(Role::Group)
                            .aria_label(feature().label())
                            .children(feature().choices().iter().enumerate().map(
                                |(index, label)| {
                                    ArtOption::new(
                                        art_of(with_choice(current, feature(), index))
                                            .with_shape(ArtShape::Rounded),
                                    )
                                    .key(*label)
                                    .look(Look::new().size_16())
                                    .label((*label).to_string())
                                    .is_selected(current.face.of(feature(), SEED) == index)
                                    .on_pick({
                                        let change = change.clone();
                                        let current = current.clone();
                                        let feature = feature.clone();
                                        move |_| change(with_choice(current, feature(), index))
                                    })
                                },
                            )),
                    ),
            )
    }
}
