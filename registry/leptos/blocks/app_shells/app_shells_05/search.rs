use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, IconProps, PinIcon};

use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

use super::data::PAGES;
use super::glyphs::icon_of;
use super::model::{Shell, path_text_of, pin_label_of};

#[component]
pub fn Search(shell: RwSignal<Shell>) -> impl IntoView {
    let is_searching = Signal::derive(move || shell.with(|shell| shell.is_searching));
    let is_pinned = Memo::new(move |_| shell.with(Shell::is_pinned));
    let follow_open = move |next: bool| shell.update(|shell| shell.is_searching = next);
    let toggle_pin = move |_: String| {
        shell.update(|shell| {
            let id = shell.page().id;
            shell.toggle_pin(id);
            shell.is_searching = false;
        });
    };
    let go_back = move |_: String| {
        shell.update(|shell| {
            shell.go_back();
            shell.is_searching = false;
        });
    };
    let pages = move || {
        let pages = PAGES.iter().map(|page| {
            view! {
                <CommandItem
                    value=path_text_of(page)
                    on_select=move |_: String| shell.update(|shell| shell.open(page.id))
                >
                    {icon_of(page.id)(IconProps::builder().build())}
                    <span class="min-w-0 truncate">{path_text_of(page)}</span>
                </CommandItem>
            }
        });
        pages.collect_view()
    };
    view! {
        <CommandDialog
            open=is_searching
            on_open_change=follow_open
            title="Search the kitchen"
            description="Go to a page or run an action"
        >
            <CommandInput placeholder="Go to a page or run an action" />
            <CommandList>
                <CommandEmpty>"Nothing matches. Try the name of a dish or a supplier."</CommandEmpty>
                <CommandGroup heading="Pages">{pages()}</CommandGroup>
                <CommandGroup heading="Actions">
                    <CommandItem value="Pin or unpin this page" on_select=toggle_pin>
                        <PinIcon />
                        {move || pin_label_of(is_pinned.get())}
                    </CommandItem>
                    <CommandItem value="Go back to the last page" on_select=go_back>
                        <ChevronLeftIcon />
                        "Go back to the last page"
                    </CommandItem>
                </CommandGroup>
            </CommandList>
        </CommandDialog>
    }
}
