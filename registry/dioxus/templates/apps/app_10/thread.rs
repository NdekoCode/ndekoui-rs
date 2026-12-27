use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileTextIcon, PanelLeftIcon, PanelRightIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_container::{ChatContainerContent, ChatContainerRoot};
use crate::components::ui::chat_markdown::Markdown;
use crate::components::ui::streamed_text::StreamCaret;

use super::composer::Composer;
use super::data::{FILES, SUGGESTIONS};
use super::model::{Author, Studio, Turn};

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] ms-auto flex max-w-[85%] flex-col gap-2 rounded-2xl px-3.5 py-2.5 text-sm";

fn file_names_of(ids: &[u32]) -> Vec<&'static str> {
    let attached = FILES.iter().filter(|file| ids.contains(&file.id));
    attached.map(|file| file.name).collect()
}

#[component]
fn PersonTurn(turn: Turn) -> Element {
    let names = file_names_of(&turn.files);
    rsx! {
        div { class: PERSON_BUBBLE,
            if let Some(quote) = turn.quote {
                blockquote { class: "border-primary/60 text-muted-foreground line-clamp-3 border-s-2 ps-2.5 text-[13px]",
                    "{quote}"
                }
            }
            p { class: "whitespace-pre-wrap", "{turn.text}" }
            for name in names {
                span {
                    key: "{name}",
                    class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    FileTextIcon { class: "size-3.5 shrink-0" }
                    "{name}"
                }
            }
        }
    }
}

#[component]
fn ModelTurn(turn: Turn, on_open: EventHandler<usize>) -> Element {
    rsx! {
        div { class: "flex flex-col items-start gap-2 text-sm",
            Markdown { text: turn.text }
            if let Some(version) = turn.version {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_open.call(version),
                    FileTextIcon {}
                    "Open version {version}"
                }
            }
        }
    }
}

#[component]
fn EmptyThread(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let project = studio.read().project_name();
    rsx! {
        div { class: "flex min-h-0 flex-1 flex-col items-center justify-center gap-4 overflow-y-auto px-6 text-center",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-lg font-semibold text-balance", "What should change on the page?" }
                p { class: "text-muted-foreground text-[13px]", "This chat reads the canvas and files of {project}." }
            }
            div { class: "flex flex-wrap justify-center gap-2",
                for suggestion in SUGGESTIONS {
                    Button {
                        key: "{suggestion}",
                        variant: ButtonVariant::Outline,
                        onclick: move |_| studio.write().use_suggestion(suggestion),
                        "{suggestion}"
                    }
                }
            }
        }
    }
}

#[component]
pub fn Thread(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let title = studio.read().chat_title();
    let project = studio.read().project_name();
    let turns = studio.read().turns();
    let is_empty = turns.is_empty();
    let is_streaming = studio.read().is_streaming();
    let streamed = studio.read().streamed_text();
    rsx! {
        header { class: "flex h-12 shrink-0 items-center gap-2 px-3 @3xl:px-5",
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Open projects and files",
                onclick: move |_| studio.write().is_side_open = true,
                class: "@3xl:hidden",
                PanelLeftIcon {}
            }
            div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                h1 { class: "truncate text-[13px] font-medium", "{title}" }
                p { class: "text-muted-foreground truncate text-xs", "{project}" }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Open the canvas",
                onclick: move |_| studio.write().is_canvas_open = true,
                class: "@6xl:hidden",
                PanelRightIcon {}
            }
        }
        if is_empty {
            EmptyThread { studio }
        } else {
            ChatContainerRoot { class: "min-h-0 flex-1",
                ChatContainerContent { class: "mx-auto flex w-full max-w-2xl flex-col gap-6 px-4 py-4",
                    for (index , turn) in turns.into_iter().enumerate() {
                        div { key: "{index}", class: "flex flex-col",
                            if turn.author == Author::Person {
                                PersonTurn { turn }
                            } else {
                                ModelTurn {
                                    turn,
                                    on_open: move |version: usize| studio.write().show_version(version),
                                }
                            }
                        }
                    }
                    if is_streaming {
                        p { class: "text-sm leading-relaxed",
                            "{streamed} "
                            span { class: "relative", StreamCaret {} }
                        }
                    }
                }
            }
        }
        Composer { studio }
    }
}
