use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{RotateCcwIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::surface::{card_look, chip_look, color_of, fill_style_of};

fn token_row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
}

fn preview_look() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_lg)
        .using(|look, vars| look.bg(vars.color("t-background")))
        .p_5()
        .using(|look, vars| look.text_color(vars.color("t-foreground")))
        .transition(Moves::COLORS, 150, Curve::Default)
}

#[derive(Clone)]
struct Token {
    name: &'static str,
    label: &'static str,
    light: &'static str,
    dark: &'static str,
}

static TOKENS: [Token; 6] = [
    Token {
        name: "background",
        label: "Page",
        light: "#FAFAF9",
        dark: "#171717",
    },
    Token {
        name: "card",
        label: "Card",
        light: "#FFFFFF",
        dark: "#232323",
    },
    Token {
        name: "foreground",
        label: "Text",
        light: "#1C1917",
        dark: "#F5F5F4",
    },
    Token {
        name: "muted",
        label: "Quiet text",
        light: "#6B6560",
        dark: "#A8A29E",
    },
    Token {
        name: "primary",
        label: "Accent",
        light: "#4338CA",
        dark: "#A5B4FC",
    },
    Token {
        name: "on-primary",
        label: "Text on accent",
        light: "#FFFFFF",
        dark: "#1E1B4B",
    },
];

const PAIRS: [(usize, usize); 4] = [(2, 0), (3, 1), (2, 1), (5, 4)];

const TOKEN_COUNT: usize = 6;

type Theme = [Color; TOKEN_COUNT];

fn light_theme() -> Theme {
    std::array::from_fn(|index| color_of(TOKENS[index].light))
}

fn dark_theme() -> Theme {
    std::array::from_fn(|index| color_of(TOKENS[index].dark))
}

fn first_theme_of(mode: &str) -> Theme {
    match mode {
        "dark" => dark_theme(),
        _ => light_theme(),
    }
}

fn preview_style_of(theme: &Theme) -> Look {
    let mut look = Look::new();
    for (name, color) in PREVIEW_NAMES.into_iter().zip(theme) {
        look = look.var(name, css_color(&color.css()));
    }
    look
}

fn block_of(selector: &str, theme: &Theme) -> String {
    let lines: Vec<String> = TOKENS
        .iter()
        .zip(theme)
        .map(|(token, color)| {
            let name = token.name;
            let css = color.css();
            format!("  --{name}: {css};")
        })
        .collect();
    let body = lines.join("\n");
    [selector, " {\n", body.as_str(), "\n}"].concat()
}

fn css_of(light: &Theme, dark: &Theme) -> String {
    let light_block = block_of(":root", light);
    let dark_block = block_of(".dark", dark);
    [light_block, dark_block].join("\n\n")
}

fn weak_pairs_of(theme: &Theme) -> Vec<String> {
    let mut weak = Vec::new();
    for (ink, ground) in PAIRS {
        let ratio = theme[ink].contrast_with(theme[ground]);
        if ratio >= 4.5 {
            continue;
        }
        let ink_label = TOKENS[ink].label;
        let ground_label = TOKENS[ground].label.to_lowercase();
        weak.push(format!("{ink_label} on {ground_label}: {ratio:.1} to 1"));
    }
    weak
}

fn verdict_of(weak: &[String]) -> String {
    if weak.is_empty() {
        return "Every text pair reaches 4.5 to 1".to_string();
    }
    let pairs = count_of(weak.len(), "pair", None);
    format!("{pairs} under 4.5 to 1")
}

fn mode_segments() -> Vec<Segment> {
    vec![Segment::new("light", "Light"), Segment::new("dark", "Dark")]
}

struct ThemePreview {
    key: Key,
    theme: Theme,
}

component!(ThemePreview);

impl ThemePreview {
    #[track_caller]
    pub fn new(theme: Theme) -> Self {
        Self {
            key: Key::here(),
            theme,
        }
    }
}

impl RenderOnce for ThemePreview {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { theme, .. } = self;

        div()
            .look(cn([preview_look(), preview_style_of(&theme)]))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .rounded(ndekoui_gpui::theme::theme().radius_lg)
                            .using(|look, vars| look.bg(vars.color("t-card")))
                            .p_4()
                            .shadow_sm(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Saturday workshop"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .using(|look, vars| look.text_color(vars.color("t-muted"))),
                            )
                            .child("Twelve places, eight taken. Bring gloves."),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_8()
                                    .w_fit()
                                    .items_center()
                                    .rounded(ndekoui_gpui::theme::theme().radius_md)
                                    .using(|look, vars| look.bg(vars.color("t-primary")))
                                    .px_3()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .using(|look, vars| {
                                        look.text_color(vars.color("t-on-primary"))
                                    }),
                            )
                            .child("Book a place"),
                    ),
            )
            .child(
                html::inline()
                    .look(Look::new().text_size(px(13.0)))
                    .child("Doors open at nine. ")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .using(|look, vars| look.text_color(vars.color("t-primary")))
                                    .underline(),
                            )
                            .child("See the map"),
                    ),
            )
    }
}

pub struct ColorPicker06 {
    key: Key,
}

component!(ColorPicker06);
ndekoui_gpui::default_new!(ColorPicker06);

#[allow(dead_code)]
impl ColorPicker06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || "light".to_string());
        let light = use_signal(window, cx, light_theme);
        let dark = use_signal(window, cx, dark_theme);
        let is_dark = mode() == "dark";
        let theme = match is_dark {
            true => dark(),
            false => light(),
        };
        let is_untouched = theme == first_theme_of(&mode.read());
        let weak = weak_pairs_of(&theme);
        let change = {
            let dark = dark.clone();
            let light = light.clone();
            let mode = mode.clone();
            move |next: Theme| {
                let is_dark = *mode.peek() == "dark";
                match is_dark {
                    true => dark.set(next),
                    false => light.set(next),
                }
            }
        };
        let reset = {
            let change = change.clone();
            let mode = mode.clone();
            move |_| {
                let first = first_theme_of(&mode.peek());
                change(first);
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
                    .sm(|look| look.grid_columns(&[Track::Rem(16.0), Track::Fr(1.0)])),
            ]))
            .role(Role::Region)
            .aria_label("Theme tokens")
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3().p_2p5())
                    .child(
                        Segments::new()
                            .label("Mode")
                            .value(mode())
                            .segments(mode_segments())
                            .on_value_change(move |next| mode.set(next)),
                    )
                    .child(div().look(Look::new().flex().flex_col()).children(
                        TOKENS.iter().enumerate().map(|(index, token)| {
                            Popover::new()
                                .key(token.name)
                                .child(
                                    PopoverTrigger::new()
                                        .look(token_row_look())
                                        .child(div().look(cn([
                                            cn([chip_look(), Look::new().size_5()]),
                                            fill_style_of(theme[index]),
                                        ])))
                                        .child(
                                            div()
                                                .look(Look::new().min_w_0().flex_1().truncate())
                                                .child(token.label),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(
                                                            ndekoui_gpui::theme::theme()
                                                                .muted_foreground,
                                                        )
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(theme[index].hex()),
                                        ),
                                )
                                .child(
                                    PopoverContent::new().look(Look::new().w_72().p_3()).child(
                                        ColorPicker::new()
                                            .value(theme[index])
                                            .show_alpha(false)
                                            .on_value_change({
                                                let change = change.clone();
                                                let theme = theme.clone();
                                                move |color| {
                                                    let mut next = theme;
                                                    next[index] = color;
                                                    change(next);
                                                }
                                            }),
                                    ),
                                )
                        }),
                    ))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mt_auto()
                                    .flex()
                                    .items_center()
                                    .justify_between(),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .disabled(is_untouched)
                                    .on_click(reset)
                                    .child(RotateCcwIcon::new())
                                    .child("Reset"),
                            )
                            .child(
                                CopyButton::new()
                                    .text(css_of(&light.read(), &dark.read()))
                                    .label("Copy both modes as CSS"),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(ndekoui_gpui::theme::theme().foreground.opacity(0.03))
                            .flex()
                            .min_w_0()
                            .flex_col()
                            .gap_3()
                            .rounded(ndekoui_gpui::theme::theme().radius_lg)
                            .p_3(),
                    )
                    .child(ThemePreview::new(theme))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .px_1()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .role(Role::Status)
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_1p5())
                                    .when(!weak.is_empty(), |parent| {
                                        parent.child(
                                            TriangleAlertIcon::new().look(
                                                Look::new()
                                                    .text_color(
                                                        ndekoui_gpui::theme::theme()
                                                            .warning_foreground,
                                                    )
                                                    .size_3p5(),
                                            ),
                                        )
                                    })
                                    .child(verdict_of(&weak)),
                            )
                            .children(weak.iter().map(|line| {
                                div()
                                    .id(line.clone())
                                    .look(
                                        Look::new().text_color(
                                            ndekoui_gpui::theme::theme().muted_foreground,
                                        ),
                                    )
                                    .child(line.clone())
                            })),
                    ),
            )
    }
}

/// The colours of the preview, in the order of `TOKENS`.
const PREVIEW_NAMES: [&str; 6] = [
    "t-background",
    "t-card",
    "t-foreground",
    "t-muted",
    "t-primary",
    "t-on-primary",
];
