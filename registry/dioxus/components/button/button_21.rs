use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

/// A plus that turns into a cross when the menu opens.
#[component]
pub fn Button21() -> Element {
    let mut is_open = use_signal(|| false);
    let aria_label = menu_label_of(is_open());
    let toggle_menu = move |_| is_open.toggle();
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Icon,
            onclick: toggle_menu,
            aria_expanded: "{is_open()}",
            aria_label: "{aria_label}",
            PlusIcon { class: "transition-[rotate] duration-200 ease-(--ease-out-strong) group-aria-expanded/button:rotate-135" }
        }
    }
}
