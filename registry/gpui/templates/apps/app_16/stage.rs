use gpui::Role;
use ndekoui_gpui::icons::{BookmarkIcon, DiceIcon, RedoIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar_art::{ArtOptions, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::model::{Studio, greeting_of, keep_label_of};

fn layer_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .size_full()
        .transition(Moves::OPACITY | Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
        .starting(|look| look.scale(0.95).opacity(0.0))
}

fn kept_ink_of(is_kept: bool) -> Look {
    if is_kept {
        return Look::new().text_color(theme().primary_ink);
    }
    Look::new()
}

struct InUse {
    key: Key,
    art: ArtOptions,
}

component!(InUse);

impl InUse {
    #[track_caller]
    pub fn new(art: ArtOptions) -> Self {
        Self {
            key: Key::here(),
            art,
        }
    }
}

impl RenderOnce for InUse {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { art, .. } = self;

        let greeting = greeting_of(&art.seed);
        div()
            .look(
                Look::new()
                    .hidden()
                    .items_center()
                    .gap_6()
                    .at_container(px(768.0), |look| look.flex()),
            )
            .child(
                AvatarArt::new()
                    .look(Look::new().size(rems(3.5)))
                    .options(art.clone()),
            )
            .child(
                AvatarArt::new()
                    .look(Look::new().size_9())
                    .options(art.clone()),
            )
            .child(
                AvatarArt::new()
                    .look(Look::new().size_6())
                    .options(art.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().items_end().gap_2())
                    .child(AvatarArt::new().look(Look::new().size_7()).options(art))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .max_w_48()
                                    .truncate()
                                    .rounded(theme().radius_xl)
                                    .px_3()
                                    .py_1p5()
                                    .text_size(px(13.0)),
                            )
                            .child(greeting),
                    ),
            )
    }
}

pub struct Stage {
    key: Key,
    studio: Signal<Studio>,
}

component!(Stage);

#[allow(dead_code)]
impl Stage {
    #[track_caller]
    pub fn new(studio: Signal<Studio>) -> Self {
        Self {
            key: Key::here(),
            studio,
        }
    }
}

impl RenderOnce for Stage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { studio, .. } = self;

        let studio = studio;
        let art = studio.read().art();
        let can_undo = studio.read().can_undo();
        let can_redo = studio.read().can_redo();
        let is_kept = studio.read().is_kept();
        let label = format!("Avatar of {}", art.seed);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h_0()
                    .flex_1()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .p_3()
                    .at_container(px(768.0), |look| look.gap_8().p_6()),
            )
            .role(Role::Region)
            .aria_label("Preview")
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .size_40()
                            .flex_shrink_0()
                            .at_container(px(384.0), |look| look.size_48())
                            .at_container(px(768.0), |look| look.size_72()),
                    )
                    .child(
                        AvatarArt::new()
                            .look(layer_look())
                            .options(art.clone())
                            .label(label),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .items_center()
                            .gap_0p5()
                            .rounded_full()
                            .p_1()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .role(Role::Toolbar)
                    .aria_label("Avatar")
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .disabled(!can_undo)
                            .aria_label("Undo")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().undo()
                            })
                            .child(UndoIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .disabled(!can_redo)
                            .aria_label("Redo")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().redo()
                            })
                            .child(RedoIcon::new()),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_keyshortcuts("R")
                            .on_click({
                                let studio = studio.clone();
                                move |_| studio.write().roll()
                            })
                            .child(DiceIcon::new())
                            .child("Surprise me"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .disabled(is_kept)
                            .aria_keyshortcuts("S")
                            .on_click(move |_| studio.write().keep())
                            .child(
                                BookmarkIcon::new()
                                    .look(cn([Look::new().size_4(), kept_ink_of(is_kept)])),
                            )
                            .child(keep_label_of(is_kept)),
                    ),
            )
            .child(InUse::new(art))
    }
}
