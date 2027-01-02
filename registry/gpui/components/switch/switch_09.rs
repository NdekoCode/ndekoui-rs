use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::switch::Switch;

fn side_label_look() -> Look {
    Look::new()
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
}

fn side_tone_of(is_active: bool) -> Look {
    if is_active {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().muted_foreground)
}

pub struct Switch09 {
    key: Key,
}

component!(Switch09);
ndekoui_gpui::default_new!(Switch09);

#[allow(dead_code)]
impl Switch09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Switch09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_on = use_signal(window, cx, || false);
        let off_tone = side_tone_of(!is_on());
        let on_tone = side_tone_of(is_on());
        let look = cn([side_label_look(), off_tone]);
        let checked = is_on();
        let look_2 = cn([side_label_look(), on_tone]);
        let turn_off = {
            let is_on = is_on.clone();
            move |_| is_on.set(false)
        };
        let turn_on = {
            let is_on = is_on.clone();
            move |_| is_on.set(true)
        };
        div()
            .look(Look::new().flex().items_center().gap_2())
            .child(
                html::tag()
                    .look(look)
                    .data("aria-hidden", true)
                    .on_click(turn_off)
                    .child("Off"),
            )
            .child(
                Switch::new()
                    .checked(checked)
                    .on_checked_change(move |value: bool| is_on.set(value))
                    .aria_label("Email notifications"),
            )
            .child(
                html::tag()
                    .look(look_2)
                    .data("aria-hidden", true)
                    .on_click(turn_on)
                    .child("On"),
            )
    }
}
