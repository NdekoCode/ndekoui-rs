use ndekoui_gpui::icons::SettingsIcon;
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

pub struct SettingsMenu {
    key: Key,
}

component!(SettingsMenu);
ndekoui_gpui::default_new!(SettingsMenu);

#[allow(dead_code)]
impl SettingsMenu {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SettingsMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let trigger_look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::Icon),
            Look::new().text_color(theme().muted_foreground),
        ]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .aria_label("Open settings menu")
                    .child(SettingsIcon::new()),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().max_w_64())
                    .align(Align::End)
                    .child(DropdownMenuItem::new().child("Appearance"))
                    .child(DropdownMenuItem::new().child("Preferences"))
                    .child(DropdownMenuItem::new().child("API settings")),
            )
    }
}
