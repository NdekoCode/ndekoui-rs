use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, CopyIcon, ExternalLinkIcon, FileTextIcon};
use ndekoui_dioxus::position::Align;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::page_text::TextFormat;

const MENU_TRIGGER: &str = "-ms-px rounded-none rounded-e-full px-2 focus-visible:z-10";

fn copy_icon_of(is_copied: bool) -> Element {
    if is_copied {
        return rsx! {
            CheckIcon { class: "size-3.5" }
        };
    }
    rsx! {
        CopyIcon { class: "size-3.5" }
    }
}

/// Copies the page as text, its icon swapping while it says so; its menu copies it as Markdown
/// or opens it in a new tab.
#[component]
pub fn CopyPage(
    is_copied: bool,
    on_copy: EventHandler<TextFormat>,
    on_open_in_new_tab: EventHandler<()>,
) -> Element {
    let icon_key = is_copied.to_string();
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look, MENU_TRIGGER]);
    rsx! {
        div { class: "inline-flex shrink-0 items-center",
            Button {
                r#type: "button",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| on_copy.call(TextFormat::Plain),
                class: "rounded-none rounded-s-full focus-visible:z-10",
                Swap { swap_key: icon_key, {copy_icon_of(is_copied)} }
                "Copy page"
            }
            DropdownMenu {
                DropdownMenuTrigger {
                    class: trigger_class,
                    aria_label: "Other ways to use this page",
                    ChevronDownIcon { class: "size-3.5" }
                }
                DropdownMenuContent { align: Align::End, class: "min-w-48",
                    DropdownMenuItem { onclick: move |_| on_copy.call(TextFormat::Markdown),
                        FileTextIcon {}
                        "Copy as Markdown"
                    }
                    DropdownMenuItem { onclick: move |_| on_open_in_new_tab.call(()),
                        ExternalLinkIcon {}
                        "Open in a new tab"
                    }
                }
            }
        }
    }
}
