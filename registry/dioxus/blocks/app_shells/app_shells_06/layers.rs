use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    EyeIcon, EyeOffIcon, MonitorIcon, PlusIcon, StickyNoteIcon, TextQuoteIcon, TypeIcon,
};

use crate::components::ui::dropdown_menu::{
    Align, DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};
use crate::components::ui::sidebar::{
    SIDEBAR_ACTION, Sidebar, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuAction, SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem,
};

use super::model::{Editor, KINDS, Kind, Layer};

#[component]
pub fn KindIcon(kind: Kind) -> Element {
    match kind {
        Kind::Title => rsx! {
            TypeIcon {}
        },
        Kind::Text => rsx! {
            TextQuoteIcon {}
        },
        Kind::Note => rsx! {
            StickyNoteIcon {}
        },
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
fn LayerItem(layer: Layer, editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let id = layer.id;
    let is_visible = layer.is_visible;
    rsx! {
        SidebarMenuItem {
            SidebarMenuButton {
                is_active: editor.read().selected == Some(id),
                onclick: move |_| editor.write().select(id),
                KindIcon { kind: layer.kind }
                span { class: text_look_of(is_visible), "{layer.text}" }
            }
            SidebarMenuAction {
                label: eye_label_of(&layer),
                shows_on_hover: is_visible,
                onclick: move |_| editor.write().toggle_visible(id),
                if is_visible {
                    EyeIcon {}
                } else {
                    EyeOffIcon {}
                }
            }
        }
    }
}

#[component]
fn AddMenu(editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: "{SIDEBAR_ACTION} top-2.5 right-3", aria_label: "Add a layer",
                PlusIcon {}
            }
            DropdownMenuContent { align: Align::End, class: "w-40",
                for kind in KINDS {
                    DropdownMenuItem {
                        key: "{kind.label()}",
                        onclick: move |_| editor.write().add(kind),
                        KindIcon { kind }
                        "{kind.label()}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn LayersSidebar(editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let screens = editor.read().screens.clone();
    let layers = editor.read().screen().layers;
    rsx! {
        Sidebar { label: "Screens and layers", width: "15rem",
            SidebarHeader {
                p { class: "flex h-8 items-center px-2 text-sm font-semibold", "Pier 9 signs" }
            }
            SidebarContent {
                SidebarGroup {
                    SidebarGroupLabel { "Screens" }
                    SidebarMenu {
                        for screen in screens {
                            SidebarMenuItem { key: "{screen.id}",
                                SidebarMenuButton {
                                    is_active: editor.read().is_open(screen.id),
                                    keeps_sheet: true,
                                    onclick: move |_| editor.write().open(screen.id),
                                    MonitorIcon {}
                                    span { class: "min-w-0 flex-1 truncate", "{screen.name}" }
                                }
                                SidebarMenuBadge { "{screen.layers.len()}" }
                            }
                        }
                    }
                }
                SidebarGroup {
                    SidebarGroupLabel { "Layers" }
                    AddMenu { editor }
                    SidebarMenu {
                        for layer in layers {
                            LayerItem { key: "{layer.id}", layer, editor }
                        }
                    }
                }
            }
        }
    }
}
