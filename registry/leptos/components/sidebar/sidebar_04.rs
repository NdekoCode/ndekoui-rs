use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, CreditCardIcon, LogOutIcon, PlusIcon, UserIcon};
use ndekoui_leptos::position::{Align, Side};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::sidebar::parts::demo::{DemoFrame, PageButton, PageView, PersonFace};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButtonSize, SidebarProvider,
    sidebar_menu_button_variants, use_sidebar,
};

struct Workspace {
    name: &'static str,
    plan: &'static str,
    page_ids: [&'static str; 4],
}

static WORKSPACES: [Workspace; 3] = [
    Workspace {
        name: "Halden",
        plan: "Business plan",
        page_ids: ["inbox", "tasks", "customers", "reports"],
    },
    Workspace {
        name: "Harbor Freight Co",
        plan: "Team plan",
        page_ids: ["orders", "invoices", "customers", "files"],
    },
    Workspace {
        name: "Side projects",
        plan: "Free plan",
        page_ids: ["tasks", "calendar", "files", "inbox"],
    },
];

const TWO_LINES: &str = "flex min-w-0 flex-1 flex-col";

const LINE: &str = "truncate text-[13px] font-medium";

const HINT: &str = "text-muted-foreground truncate text-xs font-normal";

const TILE: &str = "size-6 rounded-md";

fn workspace_of(name: &str) -> &'static Workspace {
    let found = WORKSPACES.iter().find(|workspace| workspace.name == name);
    found.unwrap_or(&WORKSPACES[0])
}

fn menu_side_of(is_narrow: bool) -> Side {
    if is_narrow {
        return Side::Top;
    }
    Side::Right
}

#[component]
fn WorkspaceMenu(chosen: RwSignal<String>, on_choose: Callback<String>) -> impl IntoView {
    let workspace = Signal::derive(move || workspace_of(&chosen.get()));
    let trigger_class = sidebar_menu_button_variants(SidebarMenuButtonSize::Lg);
    let seed = Signal::derive(move || workspace.get().name.to_string());
    let options = move || {
        let options = WORKSPACES.iter().map(|option| {
            view! {
                <DropdownMenuRadioItem value=option.name close_on_click=true>
                    <MeshTile seed=option.name size=MeshTileSize::Sm class="size-5 rounded-sm" />
                    <span class="min-w-0 flex-1 truncate">{option.name}</span>
                </DropdownMenuRadioItem>
            }
        });
        options.collect_view()
    };
    let create = move |_: ev::MouseEvent| {
        toast::message(
            "The new workspace form would open here",
            ToastOptions::new(),
        );
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                <MeshTile seed=seed class=TILE />
                <span class=TWO_LINES>
                    <span class=LINE>{move || workspace.get().name}</span>
                    <span class=HINT>{move || workspace.get().plan}</span>
                </span>
                <ChevronsUpDownIcon class="size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-60">
                <DropdownMenuLabel>"Workspaces"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=chosen on_value_change=on_choose>
                    {options()}
                </DropdownMenuRadioGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem on_click=create>
                    <PlusIcon />
                    "New workspace"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn notice(text: &'static str) -> impl Fn(ev::MouseEvent) + Copy + Send + Sync + 'static {
    move |_| {
        toast::message(text, ToastOptions::new());
    }
}

#[component]
fn UserMenuButton() -> impl IntoView {
    let sidebar = use_sidebar();
    let trigger_class = sidebar_menu_button_variants(SidebarMenuButtonSize::Lg);
    let side = menu_side_of(sidebar.is_narrow());
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class>
                <PersonFace name="Naomi Adler" hint="naomi@halden.example" />
                <ChevronsUpDownIcon class="size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=side align=Align::End class="w-52">
                <DropdownMenuItem on_click=notice("Your profile would open here")>
                    <UserIcon />
                    "Profile"
                </DropdownMenuItem>
                <DropdownMenuItem on_click=notice("Billing would open here")>
                    <CreditCardIcon />
                    "Billing"
                </DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem on_click=notice("You would be signed out here")>
                    <LogOutIcon />
                    "Sign out"
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn Sidebar04() -> impl IntoView {
    let chosen = RwSignal::new(WORKSPACES[0].name.to_string());
    let active = RwSignal::new("tasks".to_string());
    let workspace_name = Signal::derive(move || workspace_of(&chosen.get()).name.to_string());
    let choose = Callback::new(move |name: String| {
        let first_page = workspace_of(&name).page_ids[0];
        active.set(first_page.to_string());
        chosen.set(name);
    });
    let page = Signal::derive(move || page_of(&active.get()));
    let buttons = move || {
        let workspace = workspace_of(&chosen.get());
        let buttons = pages_of(&workspace.page_ids)
            .into_iter()
            .map(move |page| view! { <PageButton page=page active=active /> });
        buttons.collect_view()
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar collapsible=SidebarCollapsible::Icon label="Workspace navigation">
                    <SidebarHeader>
                        <WorkspaceMenu chosen=chosen on_choose=choose />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{buttons}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <SidebarFooter>
                        <UserMenuButton />
                    </SidebarFooter>
                </Sidebar>
                <SidebarInset>
                    <PageView page=page>
                        <span class="text-muted-foreground truncate text-xs">
                            {move || workspace_name.get()}
                        </span>
                    </PageView>
                </SidebarInset>
            </SidebarProvider>
            <LiveRegion message=workspace_name />
        </DemoFrame>
    }
}
