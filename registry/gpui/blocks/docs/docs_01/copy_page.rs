use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, CopyIcon, ExternalLinkIcon, FileTextIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::page_text::TextFormat;

fn menu_trigger_look() -> Look {
    Look::new()
        .ml_neg_px()
        .rounded_none()
        .rounded_r_full()
        .px_2()
        .focus_visible(|look| look.z(10))
}

fn copy_icon_of(is_copied: bool) -> AnyElement {
    if is_copied {
        return CheckIcon::new()
            .look(Look::new().size_3p5())
            .into_any_element();
    }
    CopyIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

pub struct CopyPage {
    key: Key,
    is_copied: bool,
    on_copy: EventHandler<TextFormat>,
    on_open_in_new_tab: EventHandler<()>,
}

component!(CopyPage);
ndekoui_gpui::default_new!(CopyPage);

#[allow(dead_code)]
impl CopyPage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_copied: false,
            on_copy: Callback::new(|_| {}),
            on_open_in_new_tab: Callback::new(|_| {}),
        }
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(TextFormat) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }

    pub fn on_open_in_new_tab(mut self, on_open_in_new_tab: impl Fn(()) + 'static) -> Self {
        self.on_open_in_new_tab = Callback::new(on_open_in_new_tab);
        self
    }
}

impl RenderOnce for CopyPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_copied,
            on_copy,
            on_open_in_new_tab,
            ..
        } = self;

        let icon_key = is_copied.to_string();
        let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
        let trigger_look = cn([trigger_look, menu_trigger_look()]);
        div()
            .look(Look::new().flex().flex_shrink_0().items_center())
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .rounded_none()
                            .rounded_l_full()
                            .focus_visible(|look| look.z(10)),
                    )
                    .r#type("button")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let on_copy = on_copy.clone();
                        move |_| on_copy.call(TextFormat::Plain)
                    })
                    .child(
                        Swap::new()
                            .swap_key(icon_key)
                            .content(move || copy_icon_of(is_copied)),
                    )
                    .child("Copy page"),
            )
            .child(
                DropdownMenu::new()
                    .child(
                        DropdownMenuTrigger::new()
                            .look(trigger_look)
                            .aria_label("Other ways to use this page")
                            .child(ChevronDownIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        DropdownMenuContent::new()
                            .look(Look::new().min_w_48())
                            .align(Align::End)
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(move |_| on_copy.call(TextFormat::Markdown))
                                    .child(FileTextIcon::new())
                                    .child("Copy as Markdown"),
                            )
                            .child(
                                DropdownMenuItem::new()
                                    .on_click(move |_| on_open_in_new_tab.call(()))
                                    .child(ExternalLinkIcon::new())
                                    .child("Open in a new tab"),
                            ),
                    ),
            )
    }
}
