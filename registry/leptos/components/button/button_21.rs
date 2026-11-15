use leptos::prelude::*;
use ndekoui_leptos::icons::PlusIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

/// A plus that turns into a cross when the menu opens.
#[component]
pub fn Button21() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let toggle_menu = move |_| is_open.update(|current| *current = !*current);
    view! {
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Icon
            on_click=toggle_menu
            attr:aria-expanded=move || is_open.get().to_string()
            attr:aria-label=move || menu_label_of(is_open.get())
        >
            <PlusIcon
                class="transition-[rotate] duration-200 ease-(--ease-out-strong) group-aria-expanded/button:rotate-135"
            />
        </Button>
    }
}
