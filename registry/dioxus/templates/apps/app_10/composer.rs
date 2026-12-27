use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronDownIcon, FileTextIcon, PaperclipIcon, TextQuoteIcon, XIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::MODELS;
use super::model::Studio;

const TAG: &str = "bg-foreground/[0.06] flex min-w-0 items-center gap-1.5 rounded-md py-1 ps-2 pe-1 text-xs [&>svg]:size-3.5 [&>svg]:shrink-0";

const TAG_CLOSE: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-full outline-none focus-visible:ring-[3px] [&>svg]:size-3";

#[component]
fn ModelMenu(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let model = studio.read().model();
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                class: cn(&[&look, "min-w-0"]),
                aria_label: "Model: {model.name}",
                span { class: "truncate", "{model.name}" }
                ChevronDownIcon {}
            }
            DropdownMenuContent { class: "w-64",
                DropdownMenuRadioGroup {
                    value: model.id,
                    on_value_change: move |id: String| studio.write().change_model(&id),
                    for candidate in MODELS.iter() {
                        DropdownMenuRadioItem {
                            key: "{candidate.id}",
                            value: candidate.id,
                            close_on_click: true,
                            class: "h-auto py-1.5",
                            span { class: "flex min-w-0 flex-col",
                                span { "{candidate.name}" }
                                span { class: "text-muted-foreground text-xs", "{candidate.note}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FileMenu(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let rows = studio.read().file_rows();
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: look, aria_label: "Attach project files",
                PaperclipIcon {}
            }
            DropdownMenuContent { class: "w-60",
                for row in rows {
                    DropdownMenuCheckboxItem {
                        key: "{row.file.id}",
                        checked: row.is_attached,
                        on_checked_change: move |_: bool| studio.write().toggle_file(row.file.id),
                        "{row.file.name}"
                    }
                }
            }
        }
    }
}

#[component]
fn Attachments(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let quote = studio.read().quote.clone();
    let files = studio.read().attached_files();
    let is_empty = quote.is_none() && files.is_empty();
    if is_empty {
        return rsx! {};
    }
    rsx! {
        ul { "aria-label": "Sent with your message", class: "flex flex-wrap gap-1.5 px-1 pb-1",
            if let Some(quote) = quote {
                li { class: TAG,
                    TextQuoteIcon {}
                    span { class: "max-w-56 truncate", "{quote}" }
                    button {
                        r#type: "button",
                        "aria-label": "Remove the passage",
                        onclick: move |_| studio.write().quote = None,
                        class: TAG_CLOSE,
                        XIcon {}
                    }
                }
            }
            for file in files {
                li { key: "{file.id}", class: TAG,
                    FileTextIcon {}
                    span { class: "truncate", "{file.name}" }
                    button {
                        r#type: "button",
                        "aria-label": "Remove {file.name}",
                        onclick: move |_| studio.write().toggle_file(file.id),
                        class: TAG_CLOSE,
                        XIcon {}
                    }
                }
            }
        }
    }
}

#[component]
pub fn Composer(studio: Signal<Studio>) -> Element {
    let mut studio = studio;
    let draft = studio.read().draft.clone();
    let is_streaming = studio.read().is_streaming();
    let can_send = studio.read().can_send();
    rsx! {
        div { class: "mx-auto w-full max-w-2xl shrink-0 px-4 pb-3",
            PromptInput {
                value: draft,
                on_value_change: move |text: String| studio.write().draft = text,
                on_submit: move |()| studio.write().send(),
                is_loading: is_streaming,
                Attachments { studio }
                PromptInputTextarea {
                    aria_label: "Message",
                    placeholder: "Ask for a change",
                }
                PromptInputActions { class: "justify-between gap-2 pt-1",
                    div { class: "flex min-w-0 items-center gap-1",
                        FileMenu { studio }
                        ModelMenu { studio }
                    }
                    PromptInputSubmit {
                        on_stop: move |()| studio.write().stop(),
                        can_submit: can_send,
                    }
                }
            }
            p { class: "text-muted-foreground pt-2 text-center text-xs", "Fictional models, scripted answers." }
        }
    }
}
