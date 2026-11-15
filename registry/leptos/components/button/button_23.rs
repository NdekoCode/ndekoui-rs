use leptos::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

fn menu_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

/// Three lines that fold into a cross when the menu opens.
#[component]
pub fn Button23() -> impl IntoView {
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
            <svg
                width=16
                height=16
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="1.75"
                stroke-linecap="round"
                stroke-linejoin="round"
                aria-hidden="true"
            >
                <path
                    d="M4 12L20 12"
                    class="origin-center -translate-y-[7px] transition-[translate,rotate] duration-300 ease-(--ease-out-strong) group-aria-expanded/button:translate-x-0 group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[315deg]"
                />
                <path
                    d="M4 12H20"
                    class="origin-center transition-[rotate] duration-300 ease-(--ease-out-strong) group-aria-expanded/button:rotate-45"
                />
                <path
                    d="M4 12H20"
                    class="origin-center translate-y-[7px] transition-[translate,rotate] duration-300 ease-(--ease-out-strong) group-aria-expanded/button:translate-y-0 group-aria-expanded/button:rotate-[135deg]"
                />
            </svg>
        </Button>
    }
}
