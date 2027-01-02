use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger, Side,
};

pub struct Popover04 {
    key: Key,
}

component!(Popover04);
ndekoui_gpui::default_new!(Popover04);

#[allow(dead_code)]
impl Popover04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        Popover::new()
            .child(PopoverTrigger::new().look(look).child("About previews"))
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w_64().flex_col().gap_3().p_3())
                    .side(Side::Top)
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(
                                PopoverTitle::new()
                                    .look(Look::new().text_size(px(13.0)))
                                    .child("Branch previews"),
                            )
                            .child(
                                PopoverDescription::new()
                                    .look(Look::new().text_xs().line_height(rems(1.0)))
                                    .child(
                                        "Every pull request gets its own preview link. Turn them on in the project settings.",
                                    ),
                            ),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().self_start())
                            .size(ButtonSize::Sm)
                            .child("Open settings"),
                    ),
            )
    }
}
