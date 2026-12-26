use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronsLeftIcon, ChevronsRightIcon};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageButton, PageView};
use crate::components::sidebar::parts::pages::{page_of, pages_of};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarCollapsible, SidebarContent, SidebarFooter, SidebarGroup,
    SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
    SidebarRail, use_sidebar,
};

const MAIN: [&str; 6] = ["inbox", "tasks", "orders", "customers", "reports", "files"];

fn fold_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Collapse";
    }
    "Expand"
}

#[component]
fn FoldButton() -> impl IntoView {
    let sidebar = use_sidebar();
    let is_open = Signal::derive(move || sidebar.is_open());
    let label = Signal::derive(move || fold_label_of(is_open.get()).to_string());
    let toggle = move |_: ev::MouseEvent| sidebar.toggle();
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton tooltip=label aria_expanded=is_open on_click=toggle>
                <Show when=move || is_open.get() fallback=|| view! { <ChevronsRightIcon /> }>
                    <ChevronsLeftIcon />
                </Show>
                <span class="min-w-0 flex-1 truncate">{move || label.get()}</span>
                <KbdGroup>
                    <Kbd>"Ctrl"</Kbd>
                    <Kbd>"B"</Kbd>
                </KbdGroup>
            </SidebarMenuButton>
        </SidebarMenuItem>
    }
}

#[component]
pub fn Sidebar02() -> impl IntoView {
    let active = RwSignal::new("orders".to_string());
    let is_open = RwSignal::new(true);
    let follow = move |next: bool| is_open.set(next);
    let page = Signal::derive(move || page_of(&active.get()));
    let buttons = move || {
        let buttons = pages_of(&MAIN)
            .into_iter()
            .map(move |page| view! { <PageButton page=page active=active /> });
        buttons.collect_view()
    };
    view! {
        <DemoFrame>
            <SidebarProvider
                contained=true
                breakpoint=SidebarBreakpoint::Compact
                open=is_open
                on_open_change=follow
                class="h-full"
            >
                <Sidebar collapsible=SidebarCollapsible::Icon label="Halden navigation">
                    <SidebarHeader>
                        <BrandRow name="Halden" />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{buttons}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <SidebarFooter>
                        <SidebarMenu>
                            <FoldButton />
                        </SidebarMenu>
                    </SidebarFooter>
                    <SidebarRail />
                </Sidebar>
                <SidebarInset>
                    <PageView page=page />
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
