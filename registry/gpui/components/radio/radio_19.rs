use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, MinusIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::{self, InDark, in_dark};

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ThemeName {
    Light,
    Dark,
    System,
}

#[derive(Clone)]
struct Theme {
    value: ThemeName,
    label: &'static str,
}

const THEMES: &[Theme] = &[
    Theme {
        value: ThemeName::Light,
        label: "Light",
    },
    Theme {
        value: ThemeName::Dark,
        label: "Dark",
    },
    Theme {
        value: ThemeName::System,
        label: "System",
    },
];

fn preview_look() -> Look {
    Look::new()
        .relative()
        .block()
        .h(rems(4.5))
        .w(rems(5.5))
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().border)
        .transition(Moves::SHADOW, 150, Curve::Default)
        .peer_data("peer", "checked", |look| {
            look.shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0)),
                BoxShadow::new(px(0.0), px(6.0), theme().primary.opacity(0.35))
                    .blur_radius(px(16.0))
                    .spread_radius(px(-8.0)),
            ])
            .ring_color(theme().primary.opacity(0.45))
        })
        .peer_focus_visible("peer", |look| {
            look.ring(px(3.0), theme().ring.opacity(0.25))
        })
}

fn state_glyph_look() -> Look {
    Look::new().col_start(1).row_start(1).size_4().transition(
        Moves::OPACITY | Moves::MOVE,
        150,
        Curve::OutStrong,
    )
}

fn checked_glyph_look() -> Look {
    Look::new()
        .scale(0.6)
        .opacity(0.0)
        .blur(px(2.0))
        .group_data("theme", "has-checked", |look| {
            look.scale(1.0).opacity(1.0).blur(px(0.0))
        })
}

fn unchecked_glyph_look() -> Look {
    Look::new().group_data("theme", "has-checked", |look| {
        look.scale(0.6).opacity(0.0).blur(px(2.0))
    })
}

fn light_window_look() -> Look {
    Look::new().bg(white()).text_color(black().opacity(0.1))
}

fn dark_window(look: Look) -> InDark {
    let dark = theme::Theme::preset(theme().name, true);
    let window = Look::new()
        .bg(dark.background)
        .text_color(dark.foreground.opacity(0.15));
    in_dark(WindowSketch::new().look(cn([window, look])))
}

fn theme_name_text(theme_name: ThemeName) -> &'static str {
    match theme_name {
        ThemeName::Light => "light",
        ThemeName::Dark => "dark",
        ThemeName::System => "system",
    }
}

struct WindowSketch {
    key: Key,
    look: Option<Look>,
}

component!(WindowSketch);

impl WindowSketch {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for WindowSketch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let look = cn([
            Look::new().absolute().inset_0().flex().gap_1p5().p_2(),
            caller_looks,
        ]);
        div()
            .look(look)
            .child(
                div()
                    .look(Look::new().flex().w_4().flex_col().gap_1())
                    .child(
                        div().look(
                            Look::new()
                                .h_1()
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current())),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .h_1()
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current())),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .h_1()
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current())),
                        ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_1().flex_col().gap_1())
                    .child(
                        div().look(
                            Look::new()
                                .h_1p5()
                                .w_2_3()
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current())),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .h_1()
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current())),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .h_1()
                                .w_4_5()
                                .rounded_full()
                                .using(|look, vars| look.bg(vars.current())),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().primary)
                                .mt_auto()
                                .h_2p5()
                                .w_6()
                                .rounded_full(),
                        ),
                    ),
            )
    }
}

struct ThemeSketch {
    key: Key,
    theme: ThemeName,
}

roots!(ThemeSketch);

impl ThemeSketch {
    #[track_caller]
    pub fn new(theme: ThemeName) -> Self {
        Self {
            key: Key::here(),
            theme,
        }
    }
}

impl RenderRoots for ThemeSketch {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { theme, .. } = self;

        if theme == ThemeName::Light {
            return Roots::new().child(WindowSketch::new().look(light_window_look()));
        }
        if theme == ThemeName::Dark {
            return Roots::new().child(dark_window(Look::new()));
        }
        let right_half = Look::new().clip(0.0, 0.0, 0.0, 0.5);
        Roots::new()
            .child(WindowSketch::new().look(light_window_look()))
            .child(dark_window(right_half))
    }
}

pub struct Radio19 {
    key: Key,
}

component!(Radio19);
ndekoui_gpui::default_new!(Radio19);

#[allow(dead_code)]
impl Radio19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Radio19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_3())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_size(px(13.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Theme"),
            )
            .child(
                RadioGroup::new()
                    .look(Look::new().flex().gap_3())
                    .default_value("light")
                    .children(THEMES.iter().map(|choice| {
                        html::label()
                            .key(theme_name_text(choice.value))
                            .look(
                                Look::new()
                                    .group("theme")
                                    .flex()
                                    .cursor_pointer()
                                    .flex_col(),
                            )
                            .child(
                                RadioGroupItem::new()
                                    .look(Look::new().sr_only())
                                    .value(theme_name_text(choice.value)),
                            )
                            .child(
                                div()
                                    .look(preview_look())
                                    .children(ThemeSketch::new(choice.value).roots(window, cx)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_2()
                                            .flex()
                                            .items_center()
                                            .gap_1()
                                            .transition(Moves::COLORS, 150, Curve::Default)
                                            .group_data("theme", "has-checked", |look| {
                                                look.text_color(theme().foreground)
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().grid())
                                            .child(CheckIcon::new().look(cn([
                                                state_glyph_look(),
                                                checked_glyph_look(),
                                            ])))
                                            .child(MinusIcon::new().look(cn([
                                                state_glyph_look(),
                                                unchecked_glyph_look(),
                                            ]))),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(choice.label),
                                    ),
                            )
                    })),
            )
    }
}
