use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::FolderIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::color_picker::{Color, ColorSwatches};

use super::parts::surface::{card_look, color_of, owned};

#[derive(Clone)]
struct Family {
    name: &'static str,
    colors: [&'static str; 6],
}

static FAMILIES: [Family; 4] = [
    Family {
        name: "Calm",
        colors: [
            "#0F766E", "#0E7490", "#0369A1", "#4338CA", "#64748B", "#57534E",
        ],
    },
    Family {
        name: "Warm",
        colors: [
            "#B91C1C", "#C2410C", "#B45309", "#A16207", "#9F1239", "#7C2D12",
        ],
    },
    Family {
        name: "Bright",
        colors: [
            "#EF4444", "#F59E0B", "#22C55E", "#06B6D4", "#6366F1", "#EC4899",
        ],
    },
    Family {
        name: "Soft",
        colors: [
            "#FCA5A5", "#FCD34D", "#86EFAC", "#67E8F9", "#A5B4FC", "#F9A8D4",
        ],
    },
];

fn family_of(color: Color) -> &'static str {
    let hex = color.hex();
    let found = FAMILIES.iter().find(|family| {
        let mut colors = family.colors.iter();
        colors.any(|text| text.eq_ignore_ascii_case(&hex))
    });
    found.map_or("Custom", |family| family.name)
}

fn folder_style_of(color: Color) -> Look {
    let hex = color.hex();
    let ink = css_color(&hex);
    Look::new().text_color(ink).bg(ink.opacity(0.14))
}

fn step_of(key: &str) -> Option<isize> {
    match key {
        "ArrowRight" => Some(1),
        "ArrowLeft" => Some(-1),
        "ArrowDown" => Some(6),
        "ArrowUp" => Some(-6),
        _ => None,
    }
}

fn moved(color: Color, step: isize) -> Color {
    let texts: Vec<&str> = FAMILIES.iter().flat_map(|family| family.colors).collect();
    let hex = color.hex();
    let index = texts
        .iter()
        .position(|text| text.eq_ignore_ascii_case(&hex));
    let count = texts.len() as isize;
    let next = (index.unwrap_or(0) as isize + step).rem_euclid(count);
    color_of(texts[next as usize])
}

pub struct ColorPicker02 {
    key: Key,
}

component!(ColorPicker02);
ndekoui_gpui::default_new!(ColorPicker02);

#[allow(dead_code)]
impl ColorPicker02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ColorPicker02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = use_signal(window, cx, || color_of(FAMILIES[0].colors[1]));
        let press_key = {
            let color = color.clone();
            move |event: KeyDownEvent| {
                let Some(step) = step_of(&html::key_of(&event).to_string()) else {
                    return;
                };
                prevent_default();
                let next = moved(*color.peek(), step);
                color.set(next);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .flex()
                    .w_full()
                    .max_w_80()
                    .flex_col()
                    .gap_4()
                    .p_4(),
            ]))
            .role(Role::Region)
            .aria_label("Folder color")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3())
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .flex()
                                    .size_10()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg)
                                    .transition(Moves::COLORS, 150, Curve::Default),
                                folder_style_of(color()),
                            ]))
                            .child(FolderIcon::new().look(Look::new().size_5())),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Invoices 2026"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .role(Role::Status)
                                    .child(format!("{}, {}", family_of(color()), color().hex())),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().flex_col().gap_3())
                    .on_key_down(press_key)
                    .children(FAMILIES.iter().map(|family| {
                        div()
                            .id(family.name)
                            .look(Look::new().flex().items_center().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .w_12()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(family.name),
                            )
                            .child(
                                ColorSwatches::new()
                                    .label(family.name)
                                    .colors(owned(&family.colors))
                                    .value(color())
                                    .on_pick({
                                        let color = color.clone();
                                        move |next| color.set(next)
                                    }),
                            )
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Arrow keys move through the colors."),
            )
    }
}
