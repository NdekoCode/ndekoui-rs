use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, CopyIcon, ExternalLinkIcon, FileTextIcon};
use ndekoui_leptos::position::Align;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::page_text::TextFormat;

const MENU_TRIGGER: &str = "-ms-px rounded-none rounded-e-full px-2 focus-visible:z-10";

fn copy_icon_of(is_copied: bool) -> AnyView {
    if is_copied {
        return view! { <CheckIcon class="size-3.5" /> }.into_any();
    }
    view! { <CopyIcon class="size-3.5" /> }.into_any()
}

/// Copies the page as text, its icon swapping while it says so; its menu copies it as Markdown
/// or opens it in a new tab.
#[component]
pub fn CopyPage(
    #[prop(into)] is_copied: Signal<bool>,
    on_copy: Callback<TextFormat>,
    on_open_in_new_tab: Callback<()>,
) -> impl IntoView {
    let icon_key = Signal::derive(move || is_copied.get().to_string());
    let copy_icon = move || copy_icon_of(is_copied.get());
    let copy_plain = move |_: MouseEvent| on_copy.run(TextFormat::Plain);
    let copy_markdown = move |_: MouseEvent| on_copy.run(TextFormat::Markdown);
    let open_in_new_tab = move |_: MouseEvent| on_open_in_new_tab.run(());
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Sm);
    let trigger_class = cn(&[&trigger_look, MENU_TRIGGER]);
    view! {
        <div class="inline-flex shrink-0 items-center">
            <Button
                r#type="button"
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on_click=copy_plain
                class="rounded-none rounded-s-full focus-visible:z-10"
            >
                <Swap swap_key=icon_key>{copy_icon}</Swap>
                "Copy page"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger
                    class=trigger_class
                    attr:aria-label="Other ways to use this page"
                >
                    <ChevronDownIcon class="size-3.5" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-48">
                    <DropdownMenuItem on_click=copy_markdown>
                        <FileTextIcon />
                        "Copy as Markdown"
                    </DropdownMenuItem>
                    <DropdownMenuItem on_click=open_in_new_tab>
                        <ExternalLinkIcon />
                        "Open in a new tab"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
