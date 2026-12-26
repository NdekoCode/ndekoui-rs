pub mod data;
pub mod glyphs;
pub mod model;
pub mod navigation;
pub mod search;
pub mod shortcut;
pub mod top_bar;

use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronRightIcon, IconProps};

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider};

use self::data::{Line, Page};
use self::glyphs::icon_of;
use self::model::{Shell, children_of};
use self::navigation::Navigation;
use self::search::Search;
use self::shortcut::use_search_shortcut;
use self::top_bar::TopBar;

const TILE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex cursor-pointer items-center gap-3 rounded-lg p-3 text-left outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.99] motion-reduce:transition-none";

const ICON: &str = "keycap-3d text-muted-foreground flex size-8 shrink-0 items-center justify-center rounded-lg [&_svg]:size-4";

#[component]
fn PageTile(page: &'static Page, shell: RwSignal<Shell>) -> impl IntoView {
    view! {
        <button
            type="button"
            class=TILE
            on:click=move |_| shell.update(|shell| shell.open(page.id))
        >
            <span aria-hidden="true" class=ICON>
                {icon_of(page.id)(IconProps::builder().build())}
            </span>
            <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-[13px] font-medium">{page.label}</span>
                <span class="text-muted-foreground truncate text-xs">{page.summary}</span>
            </span>
            <ChevronRightIcon class="text-muted-foreground size-4 shrink-0" />
        </button>
    }
}

#[component]
fn LineRow(line: &'static Line) -> impl IntoView {
    view! {
        <li class="flex items-center gap-3 rounded-lg px-3 py-2.5 odd:bg-foreground/[0.025]">
            <div class="min-w-0 flex-1">
                <p class="truncate text-[13px] font-medium">{line.title}</p>
                <p class="text-muted-foreground truncate text-xs">{line.hint}</p>
            </div>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{line.meta}</span>
        </li>
    }
}

#[component]
fn PageBody(page: &'static Page, shell: RwSignal<Shell>) -> impl IntoView {
    let children = children_of(page.id)
        .into_iter()
        .map(|child| view! { <PageTile page=child shell=shell /> })
        .collect_view();
    let lines = page
        .lines
        .iter()
        .map(|line| view! { <LineRow line=line /> })
        .collect_view();
    view! {
        <div class="mx-auto flex w-full max-w-2xl flex-col gap-5 px-5 pt-6 pb-10 transition-opacity duration-200 starting:opacity-0">
            <div class="flex flex-col gap-1">
                <h1 class="text-xl font-semibold text-balance">{page.label}</h1>
                <p class="text-muted-foreground text-[13px]">{page.summary}</p>
            </div>
            <div class="grid gap-2 sm:grid-cols-2">{children}</div>
            <ul class="flex flex-col">{lines}</ul>
        </div>
    }
}

#[component]
pub fn AppShells05() -> impl IntoView {
    let shell = RwSignal::new(Shell::new());
    let page = Memo::new(move |_| shell.with(Shell::page));
    let message = Signal::derive(move || shell.with(|shell| shell.spoken.clone()));
    let toggle_search = Callback::new(move |()| shell.update(Shell::toggle_search));
    use_search_shortcut(toggle_search);
    let body = move || view! { <PageBody page=page.get() shell=shell /> };
    view! {
        <div class="bg-sidebar text-foreground h-dvh w-full overflow-hidden">
            <SidebarProvider class="h-full">
                <Navigation shell=shell />
                <SidebarInset>
                    <TopBar shell=shell />
                    <main class="min-h-0 flex-1 overflow-y-auto">{body}</main>
                </SidebarInset>
            </SidebarProvider>
            <Search shell=shell />
            <LiveRegion message=message />
        </div>
    }
}
