use gpui::Empty;
use ndekoui_gpui::icons::HeartIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::Track;
use super::store::{Store, act};

fn swap_look() -> Look {
    Look::new()
        .size_4()
        .grid()
        .grid_cols(1)
        .children_look(|look| look.col_start(1).row_start(1))
        .svg_look(|look| look.size_full())
}

fn glyph_look() -> Look {
    Look::new()
        .flex()
        .size_full()
        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::OutStrong)
        .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
}

fn glyph_look_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new().opacity(1.0);
    }
    Look::new().scale(0.6).opacity(0.0).blur(px(2.0))
}

pub struct GlyphSwap {
    key: Key,
    is_on: bool,
    on: AnyElement,
    off: AnyElement,
    look: Option<Look>,
}

component!(GlyphSwap);
ndekoui_gpui::default_new!(GlyphSwap);

#[allow(dead_code)]
impl GlyphSwap {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_on: false,
            on: Empty.into_any_element(),
            off: Empty.into_any_element(),
            look: None,
        }
    }

    pub fn is_on(mut self, is_on: bool) -> Self {
        self.is_on = is_on;
        self
    }

    pub fn on(mut self, on: impl IntoElement) -> Self {
        self.on = on.into_any_element();
        self
    }

    pub fn off(mut self, off: impl IntoElement) -> Self {
        self.off = off.into_any_element();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for GlyphSwap {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_on,
            on,
            off,
            look,
            ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        div()
            .look(cn([swap_look(), caller_looks]))
            .data("aria-hidden", true)
            .child(
                div()
                    .look(cn([glyph_look(), glyph_look_of(is_on)]))
                    .child(on),
            )
            .child(
                div()
                    .look(cn([glyph_look(), glyph_look_of(!is_on)]))
                    .child(off),
            )
    }
}

fn like_label_of(is_liked: bool, title: &str) -> String {
    if is_liked {
        return format!("Remove {title} from liked songs");
    }
    format!("Add {title} to liked songs")
}

pub struct LikeButton {
    key: Key,
    store: Store,
    track: &'static Track,
    look: Option<Look>,
}

component!(LikeButton);

#[allow(dead_code)]
impl LikeButton {
    #[track_caller]
    pub fn new(store: Store, track: &'static Track) -> Self {
        Self {
            key: Key::here(),
            store,
            track,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for LikeButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store, track, look, ..
        } = self;

        let is_liked = store.read().is_liked(track.id);
        let caller_looks = look.unwrap_or_default();
        Button::new()
            .look(cn([
                Look::new()
                    .text_color(theme().muted_foreground)
                    .rounded_full()
                    .when_data("aria-pressed", |look| look.text_color(theme().primary_ink)),
                caller_looks,
            ]))
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .aria_label(like_label_of(is_liked, track.title))
            .aria_pressed(is_liked)
            .on_click(move |_| act(store, |player| player.toggle_like(track.id)))
            .child(
                GlyphSwap::new()
                    .is_on(is_liked)
                    .on(HeartIcon::new().filled().into_any_element())
                    .off(HeartIcon::new().into_any_element()),
            )
    }
}

pub struct EmptyNote {
    key: Key,
    title: &'static str,
    line: &'static str,
    icon: AnyElement,
}

component!(EmptyNote);
ndekoui_gpui::default_new!(EmptyNote);

#[allow(dead_code)]
impl EmptyNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: "",
            line: "",
            icon: Empty.into_any_element(),
        }
    }

    pub fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    pub fn line(mut self, line: &'static str) -> Self {
        self.line = line;
        self
    }

    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = icon.into_any_element();
        self
    }
}

impl RenderOnce for EmptyNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            title, line, icon, ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_1()
                    .px_6()
                    .py(rems(3.5))
                    .text_center(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .mb_2()
                            .size_9()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg),
                    )
                    .child(icon),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w_80()
                            .text_size(px(13.0)),
                    )
                    .child(line),
            )
    }
}
