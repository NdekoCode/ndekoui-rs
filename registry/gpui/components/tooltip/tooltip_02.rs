use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

pub struct Tooltip02 {
    key: Key,
}

component!(Tooltip02);
ndekoui_gpui::default_new!(Tooltip02);

#[allow(dead_code)]
impl Tooltip02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = 0u32;
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(look)
                    .delay(number_value)
                    .child("Sync"),
            )
            .child(
                TooltipContent::new()
                    .is_dark(true)
                    .child("Last synced 4 minutes ago"),
            )
    }
}
