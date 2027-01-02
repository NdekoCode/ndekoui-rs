use ndekoui_gpui::icons::ChevronDownIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuTrigger,
};

pub struct Dropdown06 {
    key: Key,
}

component!(Dropdown06);
ndekoui_gpui::default_new!(Dropdown06);

#[allow(dead_code)]
impl Dropdown06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Dropdown06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let has_nextjs = use_signal(window, cx, || false);
        let has_sveltekit = use_signal(window, cx, || true);
        let has_remix = use_signal(window, cx, || false);
        let has_astro = use_signal(window, cx, || false);
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let checked = has_nextjs();
        let checked_2 = has_sveltekit();
        let checked_3 = has_remix();
        let checked_4 = has_astro();
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(look)
                    .child("Frameworks")
                    .child(ChevronDownIcon::new().look(Look::new().mr_neg_1().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .child(
                        DropdownMenuCheckboxItem::new()
                            .checked(checked)
                            .on_checked_change(move |value: bool| has_nextjs.set(value))
                            .child("Next.js"),
                    )
                    .child(
                        DropdownMenuCheckboxItem::new()
                            .checked(checked_2)
                            .on_checked_change(move |value: bool| has_sveltekit.set(value))
                            .child("SvelteKit"),
                    )
                    .child(
                        DropdownMenuCheckboxItem::new()
                            .checked(checked_3)
                            .on_checked_change(move |value: bool| has_remix.set(value))
                            .disabled(true)
                            .child("Remix"),
                    )
                    .child(
                        DropdownMenuCheckboxItem::new()
                            .checked(checked_4)
                            .on_checked_change(move |value: bool| has_astro.set(value))
                            .child("Astro"),
                    ),
            )
    }
}
