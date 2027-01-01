use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

pub struct Button21 {
    key: Key,
}

component!(Button21);
ndekoui_gpui::default_new!(Button21);

#[allow(dead_code)]
impl Button21 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button21 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let aria_label = menu_label_of(is_open());
        let toggle_menu = {
            let is_open = is_open.clone();
            move |_| is_open.toggle()
        };
        Button::new()
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .on_click(toggle_menu)
            .aria_expanded(is_open())
            .aria_label(aria_label)
            .child(
                PlusIcon::new().look(
                    Look::new()
                        .transition(Moves::MOVE, 200, Curve::OutStrong)
                        .group_data("button", "aria-expanded", |look| look.rotate(135.0)),
                ),
            )
    }
}
