use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    EyeIcon, EyeOffIcon, MonitorIcon, PlusIcon, StickyNoteIcon, TextQuoteIcon, TypeIcon,
};
use ndekoui_leptos::position::Align;

use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::sidebar::{
    SIDEBAR_ACTION, Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuAction, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem,
};

use super::model::{Editor, KINDS, Kind, Layer};

#[component]
pub fn KindIcon(kind: Kind) -> impl IntoView {
    match kind {
        Kind::Title => view! { <TypeIcon /> }.into_any(),
        Kind::Text => view! { <TextQuoteIcon /> }.into_any(),
        Kind::Note => view! { <StickyNoteIcon /> }.into_any(),
    }
}

fn eye_label_of(layer: &Layer) -> String {
    if layer.is_visible {
        return format!("Hide {}", layer.text);
    }
    format!("Show {}", layer.text)
}

fn text_look_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "min-w-0 flex-1 truncate";
    }
    "text-muted-foreground min-w-0 flex-1 truncate line-through"
}

#[component]
fn LayerItem(layer: Layer, editor: RwSignal<Editor>) -> impl IntoView {
    let id = layer.id;
    let is_visible = layer.is_visible;
    let is_active = Signal::derive(move || editor.with(|editor| editor.selected == Some(id)));
    let label = eye_label_of(&layer);
    view! {
        <SidebarMenuItem>
            <SidebarMenuButton
                is_active=is_active
                on_click=move |_| editor.update(|editor| editor.select(id))
            >
                <KindIcon kind=layer.kind />
                <span class=text_look_of(is_visible)>{layer.text}</span>
            </SidebarMenuButton>
            <SidebarMenuAction
                label=label
                shows_on_hover=is_visible
                on_click=move |_| editor.update(|editor| editor.toggle_visible(id))
            >
                <Show when=move || is_visible fallback=|| view! { <EyeOffIcon /> }>
                    <EyeIcon />
                </Show>
            </SidebarMenuAction>
        </SidebarMenuItem>
    }
}

#[component]
fn AddMenu(editor: RwSignal<Editor>) -> impl IntoView {
    let kinds = move || {
        KINDS
            .into_iter()
            .map(|kind| {
                view! {
                    <DropdownMenuItem on_click=move |_| editor.update(|editor| editor.add(kind))>
                        <KindIcon kind=kind />
                        {kind.label()}
                    </DropdownMenuItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                class=cn(&[SIDEBAR_ACTION, "top-2.5 right-3"])
                attr:aria-label="Add a layer"
            >
                <PlusIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End class="w-40">
                {kinds()}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn LayersSidebar(editor: RwSignal<Editor>) -> impl IntoView {
    let screens = Memo::new(move |_| editor.with(|editor| editor.screens.clone()));
    let layers = Memo::new(move |_| editor.with(|editor| editor.screen().layers));
    let screen_rows = move || {
        let screens = screens.get().into_iter();
        screens
            .map(|screen| {
                let id = screen.id;
                let is_active = Signal::derive(move || editor.with(|editor| editor.is_open(id)));
                view! {
                    <SidebarMenuItem>
                        <SidebarMenuButton
                            is_active=is_active
                            keeps_sheet=true
                            on_click=move |_| editor.update(|editor| editor.open(id))
                        >
                            <MonitorIcon />
                            <span class="min-w-0 flex-1 truncate">{screen.name}</span>
                        </SidebarMenuButton>
                        <SidebarMenuBadge>{screen.layers.len()}</SidebarMenuBadge>
                    </SidebarMenuItem>
                }
            })
            .collect_view()
    };
    let layer_rows = move || {
        let layers = layers.get().into_iter();
        layers
            .map(|layer| view! { <LayerItem layer=layer editor=editor /> })
            .collect_view()
    };
    view! {
        <Sidebar label="Screens and layers" width="15rem">
            <SidebarHeader>
                <p class="flex h-8 items-center px-2 text-sm font-semibold">"Pier 9 signs"</p>
            </SidebarHeader>
            <SidebarContent>
                <SidebarGroup>
                    <SidebarGroupLabel>"Screens"</SidebarGroupLabel>
                    <SidebarMenu>{screen_rows}</SidebarMenu>
                </SidebarGroup>
                <SidebarGroup>
                    <SidebarGroupLabel>"Layers"</SidebarGroupLabel>
                    <AddMenu editor=editor />
                    <SidebarMenu>{layer_rows}</SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
        </Sidebar>
    }
}
