use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{FileTextIcon, FolderIcon, FolderOpenIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{APP_NAME, PROJECTS};
use super::model::Studio;

const PROJECT_ROW: &str = "focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-start text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-4 [&_svg]:shrink-0";

const CHAT_ROW: &str = "focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center rounded-md ps-8 pe-2 text-start text-[13px] outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const GROUP_TITLE: &str = "text-muted-foreground px-2 pb-1 text-xs";

fn project_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "text-foreground";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn chat_look_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.07] text-foreground";
    }
    "text-muted-foreground hover:bg-foreground/5 hover:text-foreground"
}

fn current_of(is_open: bool) -> Option<&'static str> {
    if is_open {
        return Some("page");
    }
    None
}

#[component]
fn ProjectChats(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let rows = studio.read().chat_rows();
    rsx! {
        ul { "aria-label": "Chats", class: "flex flex-col gap-px pb-2",
            for row in rows {
                li { key: "{row.id}",
                    button {
                        r#type: "button",
                        "aria-current": current_of(row.is_open),
                        onclick: move |_| studio.write().open_chat(row.id),
                        class: cn(&[CHAT_ROW, chat_look_of(row.is_open)]),
                        span { class: "truncate", "{row.title}" }
                    }
                }
            }
        }
    }
}

#[component]
fn ProjectFiles(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let rows = studio.read().file_rows();
    rsx! {
        section { "aria-label": "Project files",
            h2 { class: GROUP_TITLE, "Files, tick to attach" }
            ul { class: "flex flex-col gap-px",
                for row in rows {
                    li { key: "{row.file.id}", class: "flex items-center gap-2 rounded-md px-2 py-1.5",
                        Checkbox {
                            checked: row.is_attached,
                            on_checked_change: move |_: bool| studio.write().toggle_file(row.file.id),
                            aria_label: "Attach {row.file.name}",
                        }
                        FileTextIcon { class: "text-muted-foreground size-4 shrink-0" }
                        span { class: "flex min-w-0 flex-col leading-tight",
                            span { class: "truncate text-[13px]", "{row.file.name}" }
                            span { class: "text-muted-foreground truncate text-xs", "{row.file.note}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let current = studio.read().project;
    rsx! {
        div { class: "flex h-full min-h-0 flex-col gap-4 p-3",
            div { class: "flex h-8 items-center gap-2 px-1.5",
                CompanyMark { seed: APP_NAME, class: "size-6 rounded-md" }
                span { class: "text-[13px] font-semibold", "{APP_NAME}" }
            }
            Button {
                variant: ButtonVariant::Outline,
                class: "w-full",
                onclick: move |_| studio.write().start_chat(),
                PlusIcon {}
                "New chat"
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto",
                nav { "aria-label": "Projects",
                    h2 { class: GROUP_TITLE, "Projects" }
                    for (index , project) in PROJECTS.iter().enumerate() {
                        div { key: "{index}",
                            button {
                                r#type: "button",
                                "aria-expanded": "{index == current}",
                                onclick: move |_| studio.write().open_project(index),
                                class: cn(&[PROJECT_ROW, project_look_of(index == current)]),
                                if index == current {
                                    FolderOpenIcon {}
                                } else {
                                    FolderIcon {}
                                }
                                span { class: "truncate", "{project.name}" }
                            }
                            if index == current {
                                ProjectChats { studio }
                            }
                        }
                    }
                }
                ProjectFiles { studio }
            }
        }
    }
}
