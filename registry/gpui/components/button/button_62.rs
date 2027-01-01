use ndekoui_gpui::icons::EyeIcon;
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::button::{Button, ButtonVariant};

const BASE_WATCHERS: i32 = 1099;

fn watchers_label_of(count: i32) -> String {
    let formatted = locale_text(f64::from(count), NumberLocale::EnUs);
    if count == 1 {
        return "1 person watching".to_string();
    }
    format!("{formatted} people watching")
}

fn locale_text(value: f64, locale: NumberLocale) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(locale, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

pub struct Button62 {
    key: Key,
}

component!(Button62);
ndekoui_gpui::default_new!(Button62);

#[allow(dead_code)]
impl Button62 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button62 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_watching = use_signal(window, cx, || false);
        let own_watch = i32::from(is_watching());
        let watcher_count = BASE_WATCHERS + own_watch;
        let watcher_count_value = f64::from(watcher_count);
        let text = watchers_label_of(watcher_count);
        let toggle_watch = {
            let is_watching = is_watching.clone();
            move |_| is_watching.toggle()
        };
        Button::new()
            .look(Look::new().py_0().pr_0())
            .variant(ButtonVariant::Outline)
            .aria_pressed(is_watching())
            .on_click(toggle_watch)
            .child(
                EyeIcon::new().look(
                    Look::new()
                        .opacity(0.6)
                        .transition(Moves::OPACITY | Moves::COLORS, 150, Curve::Default)
                        .group_data("button", "aria-pressed", |look| {
                            look.text_color(theme().primary_ink).opacity(1.0)
                        }),
                ),
            )
            .child("Watch")
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_l()
                            .border_color(theme().foreground.opacity(0.12))
                            .text_color(theme().muted_foreground)
                            .ml_1()
                            .flex()
                            .h_full()
                            .items_center()
                            .px_3()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular()
                            .dark(|look| look.border_color(theme().foreground.opacity(0.15))),
                    )
                    .child(
                        div()
                            .look(Look::new().flex())
                            .data("aria-hidden", true)
                            .child(
                                MotionNumber::new()
                                    .value(watcher_count_value)
                                    .locale(NumberLocale::EnUs),
                            ),
                    )
                    .child(div().look(Look::new().sr_only()).child(text)),
            )
    }
}
