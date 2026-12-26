use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageButton, PageView, glyph};
use crate::components::sidebar::parts::pages::{PAGES, page_of, pages_of};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarProvider, SidebarVariant,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "calendar", "orders", "customers"];

const SEARCH_BUTTON: &str = "bg-foreground/[0.04] text-muted-foreground hover:bg-foreground/[0.07] focus-visible:ring-ring/25 flex h-8 w-full items-center gap-2 rounded-md px-2 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const MAX_RECENT: usize = 3;

fn with_recent(recent: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = recent.to_vec();
    if MAIN.contains(&id) {
        return next;
    }
    next.retain(|recent_id| *recent_id != id);
    next.insert(0, id);
    next.truncate(MAX_RECENT);
    next
}

fn is_search_shortcut(event: &ev::KeyboardEvent) -> bool {
    let is_key = event.key().to_lowercase() == "k";
    let has_command = event.meta_key() || event.ctrl_key();
    is_key && has_command
}

#[component]
pub fn Sidebar07() -> impl IntoView {
    let active = RwSignal::new("calendar".to_string());
    let is_searching = RwSignal::new(false);
    let recent = RwSignal::new(vec!["reports", "files"]);
    let open_page = move |id: &'static str| {
        recent.update(|recent| *recent = with_recent(recent, id));
        active.set(id.to_string());
        is_searching.set(false);
    };
    let follow_shortcut = move |event: ev::KeyboardEvent| {
        if !is_search_shortcut(&event) {
            return;
        }
        event.prevent_default();
        is_searching.set(true);
    };
    let page = Signal::derive(move || page_of(&active.get()));
    let main_buttons = move || {
        let buttons = pages_of(&MAIN)
            .into_iter()
            .map(move |page| view! { <PageButton page=page active=active /> });
        buttons.collect_view()
    };
    let recent_pages = move || recent.with(|recent| pages_of(recent));
    let found = move || {
        let found = PAGES.iter().map(move |page| {
            view! {
                <CommandItem value=page.label on_select=move |_: String| open_page(page.id)>
                    {glyph(page.icon)}
                    {page.label}
                </CommandItem>
            }
        });
        found.collect_view()
    };
    view! {
        <DemoFrame>
            <div class="bg-foreground/[0.03] h-full" on:keydown=follow_shortcut>
                <SidebarProvider
                    contained=true
                    breakpoint=SidebarBreakpoint::Compact
                    class="h-full"
                >
                    <Sidebar variant=SidebarVariant::Floating label="Halden navigation">
                        <SidebarHeader>
                            <BrandRow name="Halden" />
                            <button
                                type="button"
                                class=SEARCH_BUTTON
                                aria-haspopup="dialog"
                                on:click=move |_| is_searching.set(true)
                            >
                                <SearchIcon class="size-4 shrink-0" />
                                <span class="min-w-0 flex-1 truncate text-left">"Search"</span>
                                <KbdGroup>
                                    <Kbd>"Ctrl"</Kbd>
                                    <Kbd>"K"</Kbd>
                                </KbdGroup>
                            </button>
                        </SidebarHeader>
                        <SidebarContent>
                            <SidebarGroup>
                                <SidebarMenu>{main_buttons}</SidebarMenu>
                            </SidebarGroup>
                            <SidebarGroup>
                                <SidebarGroupLabel>"Found lately"</SidebarGroupLabel>
                                <SidebarMenu>
                                    <For each=recent_pages key=|page| page.id let:page>
                                        <PageButton page=page active=active />
                                    </For>
                                </SidebarMenu>
                            </SidebarGroup>
                        </SidebarContent>
                    </Sidebar>
                    <SidebarInset class="bg-transparent">
                        <PageView page=page />
                    </SidebarInset>
                </SidebarProvider>
            </div>
            <CommandDialog
                open=is_searching
                on_open_change=move |next: bool| is_searching.set(next)
                title="Search Halden"
                description="Find a page and open it."
            >
                <CommandInput placeholder="Search pages" aria_label="Search pages" />
                <CommandList>
                    <CommandEmpty>"No page has that name"</CommandEmpty>
                    <CommandGroup heading="Pages">{found()}</CommandGroup>
                </CommandList>
            </CommandDialog>
        </DemoFrame>
    }
}
