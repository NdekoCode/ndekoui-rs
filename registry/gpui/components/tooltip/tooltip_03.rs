use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

pub struct Tooltip03 {
    key: Key,
}

component!(Tooltip03);
ndekoui_gpui::default_new!(Tooltip03);

#[allow(dead_code)]
impl Tooltip03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Tooltip03 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let number_value = 0u32;
        let look = cn([
            button_variants(ButtonVariant::Outline, ButtonSize::Sm),
            Look::new().when_data("disabled", |look| look.cursor_not_allowed()),
        ]);
        Tooltip::new()
            .child(
                TooltipTrigger::new()
                    .look(look)
                    .delay(number_value)
                    .close_on_click(false)
                    .button_disabled(true)
                    .focusable_when_disabled(true)
                    .child("Merge"),
            )
            .child(TooltipContent::new().child("Needs one more approval to merge"))
    }
}
