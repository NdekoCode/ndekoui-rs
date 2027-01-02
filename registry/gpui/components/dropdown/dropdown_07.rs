use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};

pub struct Dropdown07 {
    key: Key,
}

component!(Dropdown07);
ndekoui_gpui::default_new!(Dropdown07);

#[allow(dead_code)]
impl Dropdown07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let framework = use_signal(window, cx, || "nextjs".to_string());
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Framework")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new().child(
                    DropdownMenuRadioGroup::new()
                        .value(framework())
                        .on_value_change(move |value: String| framework.set(value))
                        .child(
                            DropdownMenuRadioItem::new()
                                .value("nextjs")
                                .close_on_click(true)
                                .child("Next.js"),
                        )
                        .child(
                            DropdownMenuRadioItem::new()
                                .value("sveltekit")
                                .close_on_click(true)
                                .disabled(true)
                                .child("SvelteKit"),
                        )
                        .child(
                            DropdownMenuRadioItem::new()
                                .value("remix")
                                .close_on_click(true)
                                .child("Remix"),
                        )
                        .child(
                            DropdownMenuRadioItem::new()
                                .value("astro")
                                .close_on_click(true)
                                .child("Astro"),
                        ),
                ),
            )
    }
}
