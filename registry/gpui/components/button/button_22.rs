use ndekoui_gpui::icons::PlusIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

pub struct Button22 {
    key: Key,
}

component!(Button22);
ndekoui_gpui::default_new!(Button22);

#[allow(dead_code)]
impl Button22 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button22 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = 0u32;
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Icon);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(look)
                    .delay(number_value)
                    .aria_label("Add item")
                    .child(PlusIcon::new()),
            )
            .child(TooltipContent::new().child("Add item"))
    }
}
