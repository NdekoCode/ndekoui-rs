pub mod data;
pub mod inspector;
pub mod layers;
pub mod model;
pub mod stage;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{SendIcon, UndoIcon};
use ndekoui_dioxus::toast::{self, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider, SidebarSide, SidebarTrigger};

use self::inspector::Inspector;
use self::layers::LayersSidebar;
use self::model::Editor;
use self::stage::Stage;

#[component]
fn StageBar(editor: Signal<Editor>) -> Element {
    let mut editor = editor;
    let name = editor.read().screen().name;
    let can_undo = editor.read().can_undo();
    rsx! {
        div { class: "flex h-12 shrink-0 items-center gap-1 px-3",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                disabled: !can_undo,
                onclick: move |_| editor.write().undo(),
                UndoIcon {}
                "Undo"
            }
            Button {
                size: ButtonSize::Sm,
                class: "ml-auto",
                onclick: move |_| {
                    toast::success("Sent to 4 screens", ToastOptions::new().description(name));
                },
                SendIcon {}
                "Send to screens"
            }
            SidebarTrigger { side: SidebarSide::Right, label: "Toggle the inspector" }
        }
    }
}

#[component]
pub fn AppShells06() -> Element {
    let editor = use_signal(Editor::new);
    let name = editor.read().screen().name;
    let message = editor.read().spoken.clone();
    rsx! {
        div { class: "bg-background text-foreground h-dvh w-full overflow-hidden",
            SidebarProvider { class: "h-full",
                LayersSidebar { editor }
                SidebarInset {
                    header { class: "flex h-12 shrink-0 items-center gap-2 px-3",
                        SidebarTrigger { label: "Toggle screens and layers" }
                        h1 { class: "min-w-0 truncate text-sm font-semibold", "{name}" }
                    }
                    SidebarProvider { class: "min-h-0 flex-1", shortcut: false,
                        SidebarInset { class: "bg-foreground/[0.03]",
                            StageBar { editor }
                            main { class: "flex min-h-0 flex-1 items-center overflow-y-auto p-4 sm:p-8",
                                Stage { editor }
                            }
                        }
                        Inspector { editor }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
