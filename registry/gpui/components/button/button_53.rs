use ndekoui_gpui::icons::{
    ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, ChevronUpIcon, CircleIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

pub struct Button53 {
    key: Key,
}

component!(Button53);
ndekoui_gpui::default_new!(Button53);

#[allow(dead_code)]
impl Button53 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button53 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(Look::new().grid().w_fit().grid_cols(3).gap_1())
            .child(
                Button::new()
                    .look(Look::new().col_start(2))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Pan camera up")
                    .child(ChevronUpIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().col_start(1))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Pan camera left")
                    .child(ChevronLeftIcon::new()),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_center())
                    .data("aria-hidden", true)
                    .child(CircleIcon::new().look(Look::new().opacity(0.6))),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Pan camera right")
                    .child(ChevronRightIcon::new()),
            )
            .child(
                Button::new()
                    .look(Look::new().col_start(2))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Icon)
                    .aria_label("Pan camera down")
                    .child(ChevronDownIcon::new()),
            )
    }
}
