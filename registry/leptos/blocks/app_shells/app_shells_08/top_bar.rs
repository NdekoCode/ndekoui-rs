use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronsUpDownIcon;

use crate::components::ui::avatar::Avatar;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuTrigger,
};
use crate::components::ui::sidebar::SidebarTrigger;

use super::data::WORKSPACES;
use super::model::{PAGES, Page, Shell};

const SWITCHER: &str = "hover:bg-foreground/5 data-popup-open:bg-foreground/5 focus-visible:ring-ring/25 flex h-9 min-w-0 cursor-pointer items-center gap-2 rounded-lg px-1.5 text-left outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const TAB: &str = "focus-visible:ring-ring/25 relative flex h-8 cursor-pointer items-center gap-1.5 rounded-full px-3 text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn tab_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

pub fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

#[component]
fn Switcher(shell: RwSignal<Shell>) -> impl IntoView {
    let workspace = Memo::new(move |_| shell.with(Shell::workspace));
    let id = Signal::derive(move || workspace.get().id.to_string());
    let label = move || format!("Workspace: {}", workspace.get().name);
    let change = move |id: String| shell.update(|shell| shell.change_workspace(&id));
    let choices = move || {
        WORKSPACES
            .iter()
            .map(|choice| {
                view! {
                    <DropdownMenuRadioItem value=choice.id close_on_click=true class="h-auto py-2">
                        <CompanyMark seed=choice.id size=CompanyMarkSize::Sm />
                        <span class="flex min-w-0 flex-col">
                            <span class="truncate font-medium">{choice.name}</span>
                            <span class="text-muted-foreground text-xs">{choice.plan}</span>
                        </span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=SWITCHER attr:aria-label=label>
                <CompanyMark seed=id size=CompanyMarkSize::Sm />
                <span class="min-w-0 truncate text-[13px] font-semibold">
                    {move || workspace.get().name}
                </span>
                <ChevronsUpDownIcon class="text-muted-foreground size-3.5 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-64">
                <DropdownMenuRadioGroup value=id on_value_change=change>
                    {choices()}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn Tab(page: Page, shell: RwSignal<Shell>) -> impl IntoView {
    let is_active = Memo::new(move |_| shell.with(|shell| shell.page == page));
    view! {
        <button
            type="button"
            aria-current=move || current_of(is_active.get())
            on:click=move |_| shell.update(|shell| shell.open(page))
            class=move || cn(&[TAB, tab_look_of(is_active.get())])
        >
            {page.label()}
        </button>
    }
}

#[component]
pub fn TopBar(shell: RwSignal<Shell>) -> impl IntoView {
    let tabs = PAGES
        .into_iter()
        .map(|page| view! { <Tab page=page shell=shell /> })
        .collect_view();
    view! {
        <header class="bg-card hairline-b border-border flex h-14 shrink-0 items-center gap-2 px-3">
            <SidebarTrigger label="Toggle the projects" class="hidden @3xl/sidebar:inline-flex" />
            <Switcher shell=shell />
            <nav aria-label="Pages" class="mx-auto hidden items-center gap-1 @3xl/sidebar:flex">
                {tabs}
            </nav>
            <Avatar seed="June Adeyemi" class="ml-auto size-8 @3xl/sidebar:ml-0" />
        </header>
    }
}
