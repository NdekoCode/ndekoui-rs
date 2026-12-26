pub mod area_rail;
pub mod data;
pub mod glyphs;
pub mod model;
pub mod records;

use leptos::prelude::*;
use ndekoui_leptos::icons::IconProps;

use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarGroup, SidebarHeader, SidebarInset, SidebarMenu,
    SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarProvider,
};

use self::area_rail::{AreaRail, AreaTabs};
use self::data::TEAM;
use self::glyphs::icon_of_view;
use self::model::{Desk, View};
use self::records::RecordsPage;

#[component]
fn ViewItem(view: View, desk: RwSignal<Desk>) -> impl IntoView {
    let is_active = Signal::derive(move || desk.with(|desk| desk.view() == view));
    let count = Memo::new(move |_| desk.with(|desk| desk.count(view)));
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton
                is_active=is_active
                on_click=move |_| desk.update(|desk| desk.open_view(view))
            >
                {icon_of_view(view)(IconProps::builder().build())}
                <span class="min-w-0 flex-1 truncate">{view.label()}</span>
            </SidebarMenuButton>
            <Show when=move || { count.get() > 0 }>
                <SidebarMenuBadge>{move || count.get()}</SidebarMenuBadge>
            </Show>
        </SidebarMenuItem>
    }
}

#[component]
pub fn AppShells04() -> impl IntoView {
    let desk = RwSignal::new(Desk::new());
    let area = Memo::new(move |_| desk.with(|desk| desk.area));
    let message = Signal::derive(move || desk.with(|desk| desk.spoken.clone()));
    let views = move || {
        let views = area.get().views().iter().copied();
        views
            .map(|view| view! { <ViewItem view=view desk=desk /> })
            .collect_view()
    };
    view! {
        <div class="bg-background text-foreground h-dvh w-full overflow-hidden">
            <SidebarProvider class="h-full">
                <AreaRail desk=desk />
                <Sidebar label="Views" width="14rem">
                    <SidebarHeader>
                        <AreaTabs desk=desk />
                        <div class="flex flex-col px-2 pt-1.5">
                            <p class="text-sm font-semibold">{move || area.get().label()}</p>
                            <p class="text-muted-foreground truncate text-xs">
                                {move || area.get().hint()}
                            </p>
                        </div>
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarMenu>{views}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                    <p class="text-muted-foreground px-4 py-3 text-xs">{TEAM}</p>
                </Sidebar>
                <SidebarInset>
                    <RecordsPage desk=desk />
                </SidebarInset>
            </SidebarProvider>
            <LiveRegion message=message />
        </div>
    }
}
