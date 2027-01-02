use leptos::attr::loading;
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::code::{FileCode, TRAY_FILE_SURFACE};
use super::content::{Example, example_path_of};
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::docs::{DocsExample, docs_example_at};
use crate::site::full_page_button::FullPageButton;
use crate::site::preview_note::{PreviewNote, use_preview};
use crate::site::replay_button::ReplayButton;
use crate::site::tray_style::{TRAY, TRAY_CELL, TRAY_CORNERS};

const PREVIEW: &str = "preview";

const CODE: &str = "code";

const GPUI_FRAME: &str = "block min-h-[350px] w-full rounded-xl";

const STAGE: &str = "group @container/tile-header flex min-h-[350px] w-full items-center justify-center rounded-xl p-4 sm:p-6";

#[component]
fn ExampleStage(example: &'static Example, entry: &'static DocsExample) -> impl IntoView {
    let replay_count = RwSignal::new(0);
    let replay = move |()| replay_count.update(|count| *count += 1);
    let demo = move || {
        replay_count.track();
        (entry.demo)()
    };
    let stage_class = cn(&[STAGE, example.class]);
    view! {
        <div class=stage_class>
            <Show when=move || example.is_replayable>
                <div class="absolute top-3 right-3 z-10">
                    <div class="flex items-center gap-1">
                        <ReplayButton on_replay=replay />
                    </div>
                </div>
            </Show>
            {demo}
        </div>
    }
}

#[component]
pub fn ExamplePreview(slug: &'static str, example: &'static Example) -> impl IntoView {
    let path = example_path_of(slug, example);
    let entry = docs_example_at(&path)?;
    let preview = use_preview(example.name);
    let stage = move || match preview.get().gpui_page() {
        Some(address) => view! {
            <iframe
                src=address
                title=example.title
                class={GPUI_FRAME}
                {..loading("lazy")}
            ></iframe>
        }
        .into_any(),
        None => view! { <ExampleStage example entry /> }.into_any(),
    };
    Some(view! {
        <div class="not-prose relative z-0 flex items-center justify-between pb-4">
            <Tabs default_value=PREVIEW class=cn(&[TRAY, "relative w-full min-w-0"])>
                <div class="flex items-center justify-between p-0.5 pb-2">
                    <TabsList>
                        <TabsTrigger value=PREVIEW>"Preview"</TabsTrigger>
                        <TabsTrigger value=CODE>"Code"</TabsTrigger>
                    </TabsList>
                    <FullPageButton href=path title=example.title class="text-muted-foreground" />
                </div>
                <TabsContent value=PREVIEW class=cn(&[TRAY_CELL, "mt-0"])>
                    {stage}
                </TabsContent>
                <TabsContent value=CODE class=cn(&[TRAY_CORNERS, "mt-0"])>
                    <FileCode file=example.file surface=TRAY_FILE_SURFACE />
                </TabsContent>
                <PreviewNote preview class="px-4 pt-2.5 pb-1.5 text-xs text-pretty" />
            </Tabs>
        </div>
    })
}
