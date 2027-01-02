use ndekoui_gpui::icons::ShareIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::popover::{
    Popover, PopoverContent, PopoverDescription, PopoverTitle, PopoverTrigger,
};

const SHARE_LINK: &str = "https://atlas.example.com/p/website-redesign";

pub struct PopoverDemo {
    key: Key,
}

component!(PopoverDemo);
ndekoui_gpui::default_new!(PopoverDemo);

#[allow(dead_code)]
impl PopoverDemo {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for PopoverDemo {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let variant_looks = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let trigger_looks = variant_looks;
        Popover::new()
            .child(
                PopoverTrigger::new()
                    .look(trigger_looks)
                    .child(ShareIcon::new())
                    .child("Share"),
            )
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().w_80().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .child(PopoverTitle::new().child("Share this project"))
                            .child(
                                PopoverDescription::new()
                                    .child("Anyone with the link can view it."),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(
                                Input::new()
                                    .default_value(SHARE_LINK)
                                    .readonly(true)
                                    .aria_label("Project link"),
                            )
                            .child(
                                CopyButton::new()
                                    .look(Look::new().size_7())
                                    .text(SHARE_LINK.to_string())
                                    .label("Copy link"),
                            ),
                    ),
            )
    }
}
