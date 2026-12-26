use leptos::prelude::*;
use ndekoui_leptos::icons::{IconProps, PinIcon, PinOffIcon, StoreIcon};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuAction, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub,
    SidebarMenuSubButton, SidebarMenuSubItem, SidebarVariant,
};

use super::data::{Page, SHOP};
use super::glyphs::icon_of;
use super::model::{Shell, children_of, page_of, root_pages};

const MARK: &str = "bg-primary text-primary-foreground flex size-7 shrink-0 items-center justify-center rounded-md [&_svg]:size-4";

#[component]
fn PinnedItem(id: &'static str, shell: RwSignal<Shell>) -> impl IntoView {
    let label = page_of(id).label;
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton on_click=move |_| shell.update(|shell| shell.open(id))>
                <PinIcon />
                <span class="min-w-0 flex-1 truncate">{label}</span>
            </SidebarMenuButton>
            <SidebarMenuAction
                label=format!("Unpin {label}")
                shows_on_hover=true
                on_click=move |_| shell.update(|shell| shell.toggle_pin(id))
            >
                <PinOffIcon />
            </SidebarMenuAction>
        </SidebarMenuItem>
    }
}

#[component]
fn ChildItem(page: &'static Page, shell: RwSignal<Shell>) -> impl IntoView {
    let is_active = Signal::derive(move || shell.with(|shell| shell.is_inside(page.id)));
    view! {
        <SidebarMenuSubItem>
            <SidebarMenuSubButton
                is_active=is_active
                on_click=move |_| shell.update(|shell| shell.open(page.id))
            >
                <span class="min-w-0 flex-1 truncate">{page.label}</span>
            </SidebarMenuSubButton>
        </SidebarMenuSubItem>
    }
}

#[component]
fn RootItem(page: &'static Page, shell: RwSignal<Shell>) -> impl IntoView {
    let is_active = Signal::derive(move || shell.with(|shell| shell.page().id == page.id));
    let is_unfolded = Memo::new(move |_| {
        let is_inside = shell.with(|shell| shell.is_inside(page.id));
        let has_children = !children_of(page.id).is_empty();
        is_inside && has_children
    });
    let children = move || {
        let children = children_of(page.id).into_iter();
        children
            .map(|child| view! { <ChildItem page=child shell=shell /> })
            .collect_view()
    };
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton
                is_active=is_active
                on_click=move |_| shell.update(|shell| shell.open(page.id))
            >
                {icon_of(page.id)(IconProps::builder().build())}
                <span class="min-w-0 flex-1 truncate">{page.label}</span>
            </SidebarMenuButton>
            <Show when=move || is_unfolded.get()>
                <SidebarMenuSub>{children()}</SidebarMenuSub>
            </Show>
        </SidebarMenuItem>
    }
}

#[component]
pub fn Navigation(shell: RwSignal<Shell>) -> impl IntoView {
    let pinned = Memo::new(move |_| shell.with(|shell| shell.pinned.clone()));
    let has_pinned = move || pinned.with(|pinned| !pinned.is_empty());
    let roots = move || {
        let roots = root_pages().into_iter();
        roots
            .map(|page| view! { <RootItem page=page shell=shell /> })
            .collect_view()
    };
    view! {
        <Sidebar variant=SidebarVariant::Inset label="Pages">
            <SidebarHeader>
                <div class="flex h-9 items-center gap-2 px-1">
                    <span aria-hidden="true" class=MARK>
                        <StoreIcon />
                    </span>
                    <span class="min-w-0 truncate text-sm font-semibold">{SHOP}</span>
                </div>
            </SidebarHeader>
            <SidebarContent>
                <Show when=has_pinned>
                    <SidebarGroup>
                        <SidebarGroupLabel>"Pinned"</SidebarGroupLabel>
                        <SidebarMenu>
                            <For each=move || pinned.get() key=|id| *id let:id>
                                <PinnedItem id=id shell=shell />
                            </For>
                        </SidebarMenu>
                    </SidebarGroup>
                </Show>
                <SidebarGroup>
                    <SidebarGroupLabel>"Kitchen"</SidebarGroupLabel>
                    <SidebarMenu>{roots()}</SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
            <SidebarFooter>
                <div class="flex items-center gap-2 px-1 py-1">
                    <Avatar seed="Ade Bauer" class="size-7" />
                    <span class="min-w-0 truncate text-[13px] font-medium">"Ade Bauer"</span>
                </div>
            </SidebarFooter>
        </Sidebar>
    }
}
