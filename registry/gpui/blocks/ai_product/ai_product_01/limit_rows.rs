use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use super::data::{LIMITS, Limit, is_near_limit, share_of};

fn meter_tone_of(is_near: bool) -> Look {
    if is_near {
        return Look::new().bg(theme().warning);
    }
    Look::new().bg(theme().primary)
}

fn figure_tone_of(is_near: bool) -> Look {
    if is_near {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

fn figure_text_of(limit: &Limit) -> String {
    let used = number_text(limit.used);
    let max = number_text(limit.max);
    format!("{used} of {max}{}", limit.unit)
}

fn fill_style_of(share: f64) -> Look {
    let open = 1.0 - share;
    Look::new().translate_x(relative(-open as f32))
}

struct LimitRow {
    key: Key,
    limit: Limit,
}

component!(LimitRow);

impl LimitRow {
    #[track_caller]
    pub fn new(limit: Limit) -> Self {
        Self {
            key: Key::here(),
            limit,
        }
    }
}

impl RenderOnce for LimitRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { limit, .. } = self;

        let share = share_of(limit.used, limit.max);
        let is_near = is_near_limit(share);
        let fill_style = fill_style_of(share);
        let figure_look = cn([
            Look::new().text_xs().line_height(rems(1.0)).tabular(),
            figure_tone_of(is_near),
        ]);
        let fill_look = cn([
            Look::new().block().h_full().rounded_full(),
            meter_tone_of(is_near),
        ]);
        let figure = figure_text_of(&limit);
        let max_text = number_text(limit.max);
        let used_text = number_text(limit.used);
        div()
            .look(Look::new().flex().flex_col().gap_1p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3()
                            .text_size(px(13.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .child(limit.label),
                    )
                    .child(
                        div()
                            .look(figure_look)
                            .child(figure)
                            .when(is_near, |parent| {
                                parent.child(
                                    div().look(Look::new().sr_only()).child(", near the limit"),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::Meter)
                    .aria_label(limit.label)
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value(html::number(&max_text))
                    .aria_numeric_value(html::number(&used_text))
                    .child(div().look(cn([fill_style, fill_look]))),
            )
    }
}

pub struct LimitRows {
    key: Key,
}

component!(LimitRows);
ndekoui_gpui::default_new!(LimitRows);

#[allow(dead_code)]
impl LimitRows {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for LimitRows {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().flex().flex_col().gap_4())
            .role(Role::List)
            .children(
                LIMITS
                    .into_iter()
                    .map(|limit| LimitRow::new(limit).key(limit.label)),
            )
    }
}
