use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MoonIcon, SunIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::switch::Switch;

fn side_icon_look() -> Look {
    Look::new()
        .flex()
        .cursor_pointer()
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn side_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

pub struct Switch11 {
    key: Key,
}

component!(Switch11);
ndekoui_gpui::default_new!(Switch11);

#[allow(dead_code)]
impl Switch11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_dark = use_signal(window, cx, || false);
        let light_tone = side_tone_of(!is_dark());
        let dark_tone = side_tone_of(is_dark());
        let look = cn([side_icon_look(), light_tone]);
        let checked = is_dark();
        let look_2 = cn([side_icon_look(), dark_tone]);
        let choose_light = {
            let is_dark = is_dark.clone();
            move |_| is_dark.set(false)
        };
        let choose_dark = {
            let is_dark = is_dark.clone();
            move |_| is_dark.set(true)
        };
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                html::tag()
                    .look(look)
                    .data("aria-hidden", true)
                    .on_click(choose_light)
                    .child(SunIcon::new()),
            )
            .child(
                Switch::new()
                    .checked(checked)
                    .on_checked_change(move |value: bool| is_dark.set(value))
                    .aria_label("Dark mode"),
            )
            .child(
                html::tag()
                    .look(look_2)
                    .data("aria-hidden", true)
                    .on_click(choose_dark)
                    .child(MoonIcon::new()),
            )
    }
}
