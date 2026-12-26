use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon, PinIcon, PinOffIcon, SearchIcon};

use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::sidebar::SidebarTrigger;

use super::model::{Shell, pin_label_of, trail_of};

const CRUMB: &str = "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 cursor-pointer rounded-sm outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const SEARCH: &str = "bg-foreground/[0.04] text-muted-foreground hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex h-8 cursor-pointer items-center gap-2 rounded-full px-2.5 text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px] md:w-52 [&_svg]:size-4";

#[component]
fn Trail(shell: RwSignal<Shell>) -> impl IntoView {
    let page = Memo::new(move |_| shell.with(Shell::page));
    let parents = move || {
        let mut parents = trail_of(page.get());
        parents.pop();
        parents
            .into_iter()
            .map(|parent| {
                view! {
                    <BreadcrumbItem class="hidden shrink-0 md:inline-flex">
                        <button
                            type="button"
                            class=CRUMB
                            on:click=move |_| shell.update(|shell| shell.open(parent.id))
                        >
                            {parent.label}
                        </button>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator class="hidden md:list-item" />
                }
            })
            .collect_view()
    };
    view! {
        <Breadcrumb attr:class="min-w-0 flex-1">
            <BreadcrumbList class="flex-nowrap">
                {parents} <BreadcrumbItem class="min-w-0">
                    <BreadcrumbPage class="truncate">{move || page.get().label}</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn TopBar(shell: RwSignal<Shell>) -> impl IntoView {
    let is_pinned = Memo::new(move |_| shell.with(Shell::is_pinned));
    let cannot_go_back = Signal::derive(move || !shell.with(Shell::can_go_back));
    let cannot_go_forward = Signal::derive(move || !shell.with(Shell::can_go_forward));
    let toggle_pin = move |_| {
        shell.update(|shell| {
            let id = shell.page().id;
            shell.toggle_pin(id);
        });
    };
    view! {
        <header class="flex h-13 shrink-0 items-center gap-1 px-2.5">
            <SidebarTrigger label="Toggle the pages" />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=cannot_go_back
                attr:aria-label="Go back"
                on_click=move |_| shell.update(Shell::go_back)
            >
                <ChevronLeftIcon />
            </Button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                disabled=cannot_go_forward
                class="mr-1"
                attr:aria-label="Go forward"
                on_click=move |_| shell.update(Shell::go_forward)
            >
                <ChevronRightIcon />
            </Button>
            <Trail shell=shell />
            <button
                type="button"
                class=SEARCH
                aria-label="Search the kitchen"
                aria-keyshortcuts="Meta+K Control+K"
                on:click=move |_| shell.update(Shell::toggle_search)
            >
                <SearchIcon />
                <span class="hidden flex-1 text-left md:inline">"Search"</span>
                <Kbd class="hidden md:inline-flex">"K"</Kbd>
            </button>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=move || pin_label_of(is_pinned.get())
                on_click=toggle_pin
            >
                <Show when=move || is_pinned.get() fallback=|| view! { <PinIcon /> }>
                    <PinOffIcon />
                </Show>
            </Button>
        </header>
    }
}
