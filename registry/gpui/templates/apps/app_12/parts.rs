use ndekoui_gpui::prelude::*;

use super::glyphs::icon_of;
use super::model::Category;

pub fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn fill_look_of(is_over: bool) -> Look {
    if is_over {
        return Look::new().bg(theme().destructive);
    }
    Look::new().bg(theme().foreground.opacity(0.7))
}

fn fill_style_of(share: f64) -> Look {
    Look::new().scale_x(share as f32)
}

pub struct Meter {
    key: Key,
    share: f64,
    is_over: bool,
}

component!(Meter);
ndekoui_gpui::default_new!(Meter);

#[allow(dead_code)]
impl Meter {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            share: 0.0,
            is_over: false,
        }
    }

    pub fn share(mut self, share: f64) -> Self {
        self.share = share;
        self
    }

    pub fn is_over(mut self, is_over: bool) -> Self {
        self.is_over = is_over;
        self
    }
}

impl RenderOnce for Meter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { share, is_over, .. } = self;

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.1))
                    .h_1p5()
                    .overflow_hidden()
                    .rounded_full(),
            )
            .data("aria-hidden", true)
            .child(div().look(cn([
                cn([fill_look(), fill_look_of(is_over)]),
                fill_style_of(share),
            ])))
    }
}

pub struct CategoryTile {
    key: Key,
    category: Category,
}

component!(CategoryTile);

#[allow(dead_code)]
impl CategoryTile {
    #[track_caller]
    pub fn new(category: Category) -> Self {
        Self {
            key: Key::here(),
            category,
        }
    }
}

impl RenderOnce for CategoryTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { category, .. } = self;

        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .size_8()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_lg)
                    .svg_look(|look| look.size_4()),
            )
            .data("aria-hidden", true)
            .child(icon_of(category).draw().into_any_element())
    }
}

pub struct PageTitle {
    key: Key,
    title: String,
    line: String,
}

component!(PageTitle);
ndekoui_gpui::default_new!(PageTitle);

#[allow(dead_code)]
impl PageTitle {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            line: String::new(),
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn line(mut self, line: impl Into<String>) -> Self {
        self.line = line.into();
        self
    }
}

impl RenderOnce for PageTitle {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { title, line, .. } = self;

        div()
            .look(Look::new().flex().min_w_0().flex_col().gap_1())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::SEMIBOLD)
                            .balance(),
                    )
                    .child(title),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_size(px(13.0))
                            .tabular(),
                    )
                    .child(line),
            )
    }
}
