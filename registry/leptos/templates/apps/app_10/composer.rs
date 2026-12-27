use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, FileTextIcon, PaperclipIcon, TextQuoteIcon, XIcon};

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_prompt_input::{
    PromptInput, PromptInputActions, PromptInputSubmit, PromptInputTextarea,
};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuTrigger,
};

use super::data::{MODELS, ProjectFile};
use super::model::Studio;

const TAG: &str = "bg-foreground/[0.06] flex min-w-0 items-center gap-1.5 rounded-md py-1 ps-2 pe-1 text-xs [&>svg]:size-3.5 [&>svg]:shrink-0";

const TAG_CLOSE: &str = "hover:bg-foreground/10 focus-visible:ring-ring/25 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-full outline-none focus-visible:ring-[3px] [&>svg]:size-3";

#[component]
fn ModelMenu(studio: RwSignal<Studio>) -> impl IntoView {
    let model = Memo::new(move |_| studio.with(Studio::model));
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::Sm);
    let trigger_class = cn(&[&look, "min-w-0"]);
    let trigger_label = move || format!("Model: {}", model.get().name);
    let value = Signal::derive(move || model.get().id.to_string());
    let change_model = Callback::new(move |id: String| {
        studio.update(|studio| studio.change_model(&id));
    });
    let items = move || {
        MODELS
            .iter()
            .map(|candidate| {
                view! {
                    <DropdownMenuRadioItem
                        value=candidate.id
                        close_on_click=true
                        class="h-auto py-1.5"
                    >
                        <span class="flex min-w-0 flex-col">
                            <span>{candidate.name}</span>
                            <span class="text-muted-foreground text-xs">{candidate.note}</span>
                        </span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class attr:aria-label=trigger_label>
                <span class="truncate">{move || model.get().name}</span>
                <ChevronDownIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-64">
                <DropdownMenuRadioGroup value=value on_value_change=change_model>
                    {items}
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn FileOption(file: &'static ProjectFile, studio: RwSignal<Studio>) -> impl IntoView {
    let id = file.id;
    let is_attached = Signal::derive(move || studio.with(|studio| studio.attached.contains(&id)));
    view! {
        <DropdownMenuCheckboxItem
            checked=is_attached
            on_checked_change=move |_: bool| studio.update(|studio| studio.toggle_file(id))
        >
            {file.name}
        </DropdownMenuCheckboxItem>
    }
}

#[component]
fn FileMenu(studio: RwSignal<Studio>) -> impl IntoView {
    let project = Memo::new(move |_| studio.with(|studio| studio.project));
    let look = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    let items = move || {
        let _ = project.get();
        let rows = studio.with_untracked(Studio::file_rows);
        rows.into_iter()
            .map(|row| view! { <FileOption file=row.file studio=studio /> })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=look attr:aria-label="Attach project files">
                <PaperclipIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-60">{items}</DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
fn FileTag(file: &'static ProjectFile, studio: RwSignal<Studio>) -> impl IntoView {
    let id = file.id;
    let label = format!("Remove {}", file.name);
    view! {
        <li class=TAG>
            <FileTextIcon />
            <span class="truncate">{file.name}</span>
            <button
                type="button"
                aria-label=label
                on:click=move |_| studio.update(|studio| studio.toggle_file(id))
                class=TAG_CLOSE
            >
                <XIcon />
            </button>
        </li>
    }
}

#[component]
fn QuoteTag(quote: String, studio: RwSignal<Studio>) -> impl IntoView {
    view! {
        <li class=TAG>
            <TextQuoteIcon />
            <span class="max-w-56 truncate">{quote}</span>
            <button
                type="button"
                aria-label="Remove the passage"
                on:click=move |_| studio.update(|studio| studio.quote = None)
                class=TAG_CLOSE
            >
                <XIcon />
            </button>
        </li>
    }
}

#[component]
fn Attachments(studio: RwSignal<Studio>) -> impl IntoView {
    let quote = Memo::new(move |_| studio.with(|studio| studio.quote.clone()));
    let files = Memo::new(move |_| studio.with(Studio::attached_files));
    move || {
        let quote = quote.get();
        let files = files.get();
        let is_empty = quote.is_none() && files.is_empty();
        if is_empty {
            return None;
        }
        let quote_tag = quote.map(|quote| view! { <QuoteTag quote=quote studio=studio /> });
        let file_tags = files
            .into_iter()
            .map(|file| view! { <FileTag file=file studio=studio /> })
            .collect_view();
        Some(view! {
            <ul aria-label="Sent with your message" class="flex flex-wrap gap-1.5 px-1 pb-1">
                {quote_tag}
                {file_tags}
            </ul>
        })
    }
}

#[component]
pub fn Composer(studio: RwSignal<Studio>) -> impl IntoView {
    let draft = Signal::derive(move || studio.with(|studio| studio.draft.clone()));
    let is_streaming = Signal::derive(move || studio.with(Studio::is_streaming));
    let can_send = Signal::derive(move || studio.with(Studio::can_send));
    let change_draft = Callback::new(move |text: String| {
        studio.update(|studio| studio.draft = text);
    });
    let send = Callback::new(move |()| studio.update(Studio::send));
    let stop = Callback::new(move |()| studio.update(Studio::stop));
    view! {
        <div class="mx-auto w-full max-w-2xl shrink-0 px-4 pb-3">
            <PromptInput
                value=draft
                on_value_change=change_draft
                on_submit=send
                is_loading=is_streaming
            >
                <Attachments studio=studio />
                <PromptInputTextarea
                    attr:aria-label="Message"
                    attr:placeholder="Ask for a change"
                />
                <PromptInputActions class="justify-between gap-2 pt-1">
                    <div class="flex min-w-0 items-center gap-1">
                        <FileMenu studio=studio />
                        <ModelMenu studio=studio />
                    </div>
                    <PromptInputSubmit on_stop=stop can_submit=can_send />
                </PromptInputActions>
            </PromptInput>
            <p class="text-muted-foreground pt-2 text-center text-xs">
                "Fictional models, scripted answers."
            </p>
        </div>
    }
}
