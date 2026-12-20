//! An example of a docs page, as `components/website/component-code-preview.tsx`
//! draws it: the example on its stage or its Rust file, one tab each, with
//! the button that opens it alone. The menu that opens it in an AI app
//! builder has no counterpart, since those builders make React projects.

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::code::CodePreview;
use super::content::{Example, example_path_of};
use super::source_of;
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::docs::docs_example_at;
use crate::site::full_page_button::FullPageButton;
use crate::site::replay_button::ReplayButton;

const PREVIEW: &str = "preview";

const CODE: &str = "code";

const STAGE: &str = "group @container/tile-header flex min-h-[350px] w-full items-center justify-center rounded-xl p-4 sm:p-6";

/// The example on its stage. Replaying it draws it anew.
#[component]
fn ExampleStage(class: &'static str, is_replayable: bool, demo: Callback<(), Element>) -> Element {
    let mut replay_count = use_signal(|| 0_u32);
    let replay = move |()| replay_count += 1;
    // A play keys the example, so each one mounts it anew.
    let plays = [replay_count()];
    let stage_class = cn(&[STAGE, class]);
    rsx! {
        div { class: "{stage_class}",
            if is_replayable {
                div { class: "absolute top-3 right-3 z-10",
                    div { class: "flex items-center gap-1",
                        ReplayButton { on_replay: replay }
                    }
                }
            }
            for play in plays {
                Fragment { key: "{play}", {demo.call(())} }
            }
        }
    }
}

/// The example, or nothing while the gallery does not have it.
#[component]
pub fn ExamplePreview(slug: &'static str, example: &'static Example) -> Element {
    let path = example_path_of(slug, example);
    let Some(entry) = docs_example_at(&path) else {
        return rsx! {};
    };
    let Some(source) = source_of(example.file) else {
        return rsx! {};
    };
    let draw = entry.demo;
    rsx! {
        div { class: "not-prose relative z-0 flex items-center justify-between pb-4",
            Tabs { default_value: PREVIEW, class: "relative mr-auto w-full",
                TabsList {
                    TabsTrigger { value: PREVIEW, "Preview" }
                    TabsTrigger { value: CODE, "Code" }
                }
                div { class: "absolute top-1.5 right-0",
                    FullPageButton {
                        href: path,
                        title: example.title,
                        class: "text-muted-foreground",
                    }
                }
                TabsContent {
                    value: PREVIEW,
                    class: "bg-card hairline-ring ring-border shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    ExampleStage {
                        class: example.class,
                        is_replayable: example.is_replayable,
                        demo: move |()| draw(),
                    }
                }
                TabsContent { value: CODE,
                    CodePreview { code: source }
                }
            }
        }
    }
}
