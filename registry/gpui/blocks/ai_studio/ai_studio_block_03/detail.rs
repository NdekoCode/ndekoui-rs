use gpui::Role;
use ndekoui_gpui::icons::{BookmarkIcon, CopyPlusIcon, PenIcon, Trash2Icon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Shot, alt_of, ratio_label_of, ratio_look_of};
use super::panel::enter_look;
use super::picture::Picture;

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
}

fn keep_label_of(is_kept: bool) -> &'static str {
    if is_kept {
        return "Kept";
    }
    "Keep picture"
}

fn keep_variant_of(is_kept: bool) -> ButtonVariant {
    if is_kept {
        return ButtonVariant::Secondary;
    }
    ButtonVariant::Outline
}

fn picture_look_of(ratio: &str) -> Look {
    cn([
        Look::new().w_full().rounded(theme().radius_lg),
        ratio_look_of(ratio),
    ])
}

pub struct Detail {
    key: Key,
    shot: Shot,
    is_busy: bool,
    on_keep: EventHandler<()>,
    on_vary: EventHandler<()>,
    on_reuse: EventHandler<()>,
    on_remove: EventHandler<()>,
    on_close: EventHandler<()>,
}

component!(Detail);

#[allow(dead_code)]
impl Detail {
    #[track_caller]
    pub fn new(shot: Shot) -> Self {
        Self {
            key: Key::here(),
            shot,
            is_busy: false,
            on_keep: Callback::new(|_| {}),
            on_vary: Callback::new(|_| {}),
            on_reuse: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn is_busy(mut self, is_busy: bool) -> Self {
        self.is_busy = is_busy;
        self
    }

    pub fn on_keep(mut self, on_keep: impl Fn(()) + 'static) -> Self {
        self.on_keep = Callback::new(on_keep);
        self
    }

    pub fn on_vary(mut self, on_vary: impl Fn(()) + 'static) -> Self {
        self.on_vary = Callback::new(on_vary);
        self
    }

    pub fn on_reuse(mut self, on_reuse: impl Fn(()) + 'static) -> Self {
        self.on_reuse = Callback::new(on_reuse);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for Detail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            shot,
            is_busy,
            on_keep,
            on_vary,
            on_reuse,
            on_remove,
            on_close,
            ..
        } = self;

        div()
            .look(cn([panel_look(), enter_look()]))
            .role(Role::Region)
            .aria_label("Picture")
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(format!("Picture {}", shot.id + 1)),
                    )
                    .child(
                        Button::new()
                            .size(ButtonSize::IconSm)
                            .variant(ButtonVariant::Ghost)
                            .aria_label("Close the picture")
                            .on_click(move |_| on_close.call(()))
                            .child(XIcon::new()),
                    ),
            )
            .child(
                Picture::new()
                    .look(picture_look_of(&shot.ratio))
                    .seed(shot.seed)
                    .label(alt_of(&shot)),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)))
                    .child(shot.prompt.clone()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Rem(4.0), Track::Fr(1.0)])
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Style"),
                    )
                    .child(div().child(shot.style.clone()))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Shape"),
                    )
                    .child(div().child(ratio_label_of(&shot.ratio)))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Seed"),
                    )
                    .child(
                        div()
                            .look(Look::new().tabular())
                            .child(shot.seed.to_string()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().grid_cols(2).gap_1p5())
                    .child(
                        Button::new()
                            .variant(keep_variant_of(shot.is_kept))
                            .aria_pressed(shot.is_kept)
                            .on_click(move |_| on_keep.call(()))
                            .child(BookmarkIcon::new())
                            .child(keep_label_of(shot.is_kept)),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .disabled(is_busy)
                            .on_click(move |_| on_vary.call(()))
                            .child(CopyPlusIcon::new())
                            .child("Draw variations"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_reuse.call(()))
                            .child(PenIcon::new())
                            .child("Reuse the text"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_remove.call(()))
                            .child(Trash2Icon::new())
                            .child("Remove"),
                    ),
            )
    }
}
