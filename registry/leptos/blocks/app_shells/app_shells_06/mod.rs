pub mod data;
pub mod inspector;
pub mod layers;
pub mod model;
pub mod stage;

use leptos::prelude::*;
use ndekoui_leptos::icons::{SendIcon, UndoIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider, SidebarSide, SidebarTrigger};

use self::inspector::Inspector;
use self::layers::LayersSidebar;
use self::model::Editor;
use self::stage::Stage;

#[component]
fn StageBar(editor: RwSignal<Editor>) -> impl IntoView {
    let cannot_undo = Signal::derive(move || !editor.with(Editor::can_undo));
    let send = move |_| {
        let name = editor.with_untracked(|editor| editor.screen().name);
        toast::success("Sent to 4 screens", ToastOptions::new().description(name));
    };
    view! {
        <div class="flex h-12 shrink-0 items-center gap-1 px-3">
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                disabled=cannot_undo
                on_click=move |_| editor.update(Editor::undo)
            >
                <UndoIcon />
                "Undo"
            </Button>
            <Button size=ButtonSize::Sm class="ml-auto" on_click=send>
                <SendIcon />
                "Send to screens"
            </Button>
            <SidebarTrigger side=SidebarSide::Right label="Toggle the inspector" />
        </div>
    }
}

#[component]
pub fn AppShells06() -> impl IntoView {
    let editor = RwSignal::new(Editor::new());
    let name = move || editor.with(|editor| editor.screen().name);
    let message = Signal::derive(move || editor.with(|editor| editor.spoken.clone()));
    view! {
        <div class="bg-background text-foreground h-dvh w-full overflow-hidden">
            <SidebarProvider class="h-full">
                <LayersSidebar editor=editor />
                <SidebarInset>
                    <header class="flex h-12 shrink-0 items-center gap-2 px-3">
                        <SidebarTrigger label="Toggle screens and layers" />
                        <h1 class="min-w-0 truncate text-sm font-semibold">{name}</h1>
                    </header>
                    <SidebarProvider class="min-h-0 flex-1" shortcut=false>
                        <SidebarInset class="bg-foreground/[0.03]">
                            <StageBar editor=editor />
                            <main class="flex min-h-0 flex-1 items-center overflow-y-auto p-4 sm:p-8">
                                <Stage editor=editor />
                            </main>
                        </SidebarInset>
                        <Inspector editor=editor />
                    </SidebarProvider>
                </SidebarInset>
            </SidebarProvider>
            <LiveRegion message=message />
        </div>
    }
}
