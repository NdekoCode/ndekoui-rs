pub mod bottom_bar;
pub mod data;
pub mod glyphs;
pub mod model;
pub mod top_bar;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FolderIcon, IconProps};

use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarInset, SidebarMenu,
    SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};

use self::bottom_bar::BottomBar;
use self::data::Entry;
use self::glyphs::icon_of;
use self::model::{Page, Shell};
use self::top_bar::TopBar;

const TITLE: &str = "truncate text-[13px] font-medium transition-colors duration-150";

fn title_look_of(is_done: bool) -> &'static str {
    if is_done {
        return "text-muted-foreground line-through";
    }
    "text-foreground"
}

#[component]
fn EntryRow(entry: &'static Entry, shell: RwSignal<Shell>) -> impl IntoView {
    let is_done = Memo::new(move |_| shell.with(|shell| shell.is_done(entry.title)));
    let is_task = entry.page == Page::Today;
    let icon = move || {
        view! {
            <span aria-hidden="true" class="text-muted-foreground [&_svg]:size-4">
                {icon_of(entry.page)(IconProps::builder().build())}
            </span>
        }
    };
    view! {
        <li class="flex items-center gap-3 px-4 py-3 transition-colors duration-150 hover:bg-foreground/[0.02]">
            <Show when=move || is_task fallback=icon>
                <Checkbox
                    checked=is_done
                    attr:aria-label=format!("Done: {}", entry.title)
                    on_checked_change=move |_: bool| {
                        shell.update(|shell| shell.toggle_done(entry.title));
                    }
                />
            </Show>
            <div class="min-w-0 flex-1">
                <p class=move || cn(&[TITLE, title_look_of(is_done.get())])>{entry.title}</p>
                <p class="text-muted-foreground truncate text-xs">{entry.hint}</p>
            </div>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{entry.meta}</span>
        </li>
    }
}

#[component]
fn Rooms(shell: RwSignal<Shell>) -> impl IntoView {
    let workspace = Memo::new(move |_| shell.with(Shell::workspace));
    let is_empty = move || workspace.get().rooms.is_empty();
    let rows = move || {
        let rooms = workspace.get().rooms.iter().copied();
        rooms
            .map(|room| {
                let is_active =
                    Signal::derive(move || shell.with(|shell| shell.room == Some(room)));
                view! {
                    <SidebarMenuItem>
                        <SidebarMenuButton
                            is_active=is_active
                            on_click=move |_| shell.update(|shell| shell.open_room(room))
                        >
                            <FolderIcon />
                            <span class="min-w-0 flex-1 truncate">{room}</span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                }
            })
            .collect_view()
    };
    view! {
        <Sidebar label="Projects" width="14rem">
            <SidebarContent>
                <SidebarGroup>
                    <SidebarGroupLabel>{move || workspace.get().name}</SidebarGroupLabel>
                    <Show when=is_empty>
                        <p class="text-muted-foreground px-2 py-1 text-xs">
                            "No project here yet."
                        </p>
                    </Show>
                    <SidebarMenu>{rows}</SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
        </Sidebar>
    }
}

#[component]
pub fn AppShells08() -> impl IntoView {
    let shell = RwSignal::new(Shell::new());
    let workspace = Memo::new(move |_| shell.with(Shell::workspace));
    let title = move || shell.with(Shell::title);
    let entries = Memo::new(move |_| shell.with(Shell::entries));
    let is_filled = move || entries.with(|entries| !entries.is_empty());
    let empty_hint =
        Signal::derive(move || shell.with(|shell| shell.page.empty_hint().to_string()));
    let message = Signal::derive(move || shell.with(|shell| shell.spoken.clone()));
    let rows = move || {
        let entries = entries.get().into_iter();
        entries
            .map(|entry| view! { <EntryRow entry=entry shell=shell /> })
            .collect_view()
    };
    let empty = move || {
        view! { <EmptyState title="Nothing here yet" description=empty_hint /> }
    };
    view! {
        <div class="bg-background text-foreground h-dvh w-full overflow-hidden">
            <SidebarProvider class="h-full flex-col">
                <TopBar shell=shell />
                <div class="flex min-h-0 flex-1">
                    <Rooms shell=shell />
                    <SidebarInset>
                        <main class="mx-auto flex min-h-0 w-full max-w-2xl flex-1 flex-col gap-4 overflow-y-auto px-4 py-6">
                            <div>
                                <h1 class="text-xl font-semibold">{title}</h1>
                                <p class="text-muted-foreground text-[13px]">
                                    {move || workspace.get().name} ", "
                                    {move || workspace.get().plan}
                                </p>
                            </div>
                            <Show when=is_filled fallback=empty>
                                <ul class="bg-card hairline-ring ring-border flex flex-col overflow-hidden rounded-xl py-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                                    {rows}
                                </ul>
                            </Show>
                        </main>
                    </SidebarInset>
                </div>
                <BottomBar shell=shell />
            </SidebarProvider>
            <LiveRegion message=message />
        </div>
    }
}
