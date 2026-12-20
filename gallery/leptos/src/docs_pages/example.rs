//! An example of a docs page, as `components/website/component-code-preview.tsx`
//! draws it: the example on its stage or its Rust file, one tab each, with
//! the button that opens it alone. The menu that opens it in an AI app
//! builder has no counterpart, since those builders make React projects.

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::code::CodePreview;
use super::content::{Example, example_path_of};
use super::source_of;
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::docs::{DocsExample, docs_example_at};
use crate::site::full_page_button::FullPageButton;
use crate::site::replay_button::ReplayButton;

const PREVIEW: &str = "preview";

const CODE: &str = "code";

const STAGE: &str = "group @container/tile-header flex min-h-[350px] w-full items-center justify-center rounded-xl p-4 sm:p-6";

/// The example on its stage. Replaying it draws it anew.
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

/// The example, or nothing while the gallery does not have it.
#[component]
pub fn ExamplePreview(slug: &'static str, example: &'static Example) -> impl IntoView {
    let path = example_path_of(slug, example);
    let entry = docs_example_at(&path)?;
    let source = source_of(example.file)?;
    Some(view! {
        <div class="not-prose relative z-0 flex items-center justify-between pb-4">
            <Tabs default_value=PREVIEW class="relative mr-auto w-full">
                <TabsList>
                    <TabsTrigger value=PREVIEW>"Preview"</TabsTrigger>
                    <TabsTrigger value=CODE>"Code"</TabsTrigger>
                </TabsList>
                <div class="absolute top-1.5 right-0">
                    <FullPageButton href=path title=example.title class="text-muted-foreground" />
                </div>
                <TabsContent
                    value=PREVIEW
                    class="bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
                >
                    <ExampleStage example entry />
                </TabsContent>
                <TabsContent value=CODE>
                    <CodePreview code=source />
                </TabsContent>
            </Tabs>
        </div>
    })
}
