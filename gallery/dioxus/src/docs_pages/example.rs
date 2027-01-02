use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::code::{FileCode, TRAY_FILE_SURFACE};
use super::content::{Example, example_path_of};
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::docs::docs_example_at;
use crate::site::full_page_button::FullPageButton;
use crate::site::preview_note::{PreviewNote, use_preview};
use crate::site::replay_button::ReplayButton;
use crate::site::tray_style::{TRAY, TRAY_CELL, TRAY_CORNERS};

const PREVIEW: &str = "preview";

const CODE: &str = "code";

const GPUI_FRAME: &str = "block min-h-[350px] w-full rounded-xl";

const STAGE: &str = "group @container/tile-header flex min-h-[350px] w-full items-center justify-center rounded-xl p-4 sm:p-6";

#[component]
fn ExampleStage(class: &'static str, is_replayable: bool, demo: Callback<(), Element>) -> Element {
    let mut replay_count = use_signal(|| 0_u32);
    let replay = move |()| replay_count += 1;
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

#[component]
pub fn ExamplePreview(slug: &'static str, example: &'static Example) -> Element {
    let path = example_path_of(slug, example);
    let preview = use_preview(example.name);
    let Some(entry) = docs_example_at(&path) else {
        return rsx! {};
    };
    let draw = entry.demo;
    let tray_class = cn(&[TRAY, "relative w-full min-w-0"]);
    let preview_class = cn(&[TRAY_CELL, "mt-0"]);
    let code_class = cn(&[TRAY_CORNERS, "mt-0"]);
    rsx! {
        div { class: "not-prose relative z-0 flex items-center justify-between pb-4",
            Tabs { default_value: PREVIEW, class: tray_class,
                div { class: "flex items-center justify-between p-0.5 pb-2",
                    TabsList {
                        TabsTrigger { value: PREVIEW, "Preview" }
                        TabsTrigger { value: CODE, "Code" }
                    }
                    FullPageButton {
                        href: path,
                        title: example.title,
                        class: "text-muted-foreground",
                    }
                }
                TabsContent { value: PREVIEW, class: preview_class,
                    if let Some(address) = preview.gpui_page() {
                        iframe {
                            src: address,
                            title: example.title,
                            "loading": "lazy",
                            class: GPUI_FRAME,
                        }
                    } else {
                        ExampleStage {
                            class: example.class,
                            is_replayable: example.is_replayable,
                            demo: move |()| draw(),
                        }
                    }
                }
                TabsContent { value: CODE, class: code_class,
                    FileCode { file: example.file, surface: TRAY_FILE_SURFACE }
                }
                PreviewNote {
                    note: preview.note(),
                    class: "px-4 pt-2.5 pb-1.5 text-xs text-pretty",
                }
            }
        }
    }
}
