use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

pub struct Dropdown02 {
    key: Key,
}

component!(Dropdown02);
ndekoui_gpui::default_new!(Dropdown02);

#[allow(dead_code)]
impl Dropdown02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown02 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Export 1,284 contacts")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().using(|look, vars| look.min_w(vars.px("anchor-width"))))
                    .child(DropdownMenuItem::new().child("CSV file"))
                    .child(DropdownMenuItem::new().child("Excel workbook"))
                    .child(DropdownMenuItem::new().child("vCard file"))
                    .child(DropdownMenuItem::new().child("Plain text")),
            )
    }
}
