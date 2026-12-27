use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileTextIcon, FolderIcon, FolderOpenIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::company_mark::CompanyMark;

use super::data::{APP_NAME, PROJECTS, ProjectFile};
use super::model::{ChatRow, Studio};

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
fn ChatItem(row: ChatRow, studio: RwSignal<Studio>) -> impl IntoView {
    let id = row.id;
    view! {
        <li>
            <button
                type="button"
                aria-current=current_of(row.is_open)
                on:click=move |_| studio.update(|studio| studio.open_chat(id))
                class=cn(&[CHAT_ROW, chat_look_of(row.is_open)])
            >
                <span class="truncate">{row.title}</span>
            </button>
        </li>
    }
}

#[component]
fn ProjectChats(studio: RwSignal<Studio>) -> impl IntoView {
    let rows = Memo::new(move |_| studio.with(Studio::chat_rows));
    let items = move || {
        let shown = rows.get();
        shown
            .into_iter()
            .map(|row| view! { <ChatItem row=row studio=studio /> })
            .collect_view()
    };
    view! {
        <ul aria-label="Chats" class="flex flex-col gap-px pb-2">
            {items}
        </ul>
    }
}

#[component]
fn FileItem(file: &'static ProjectFile, studio: RwSignal<Studio>) -> impl IntoView {
    let id = file.id;
    let label = format!("Attach {}", file.name);
    let is_attached = Signal::derive(move || studio.with(|studio| studio.attached.contains(&id)));
    view! {
        <li class="flex items-center gap-2 rounded-md px-2 py-1.5">
            <Checkbox
                checked=is_attached
                on_checked_change=move |_: bool| studio.update(|studio| studio.toggle_file(id))
                attr:aria-label=label
            />
            <FileTextIcon class="text-muted-foreground size-4 shrink-0" />
            <span class="flex min-w-0 flex-col leading-tight">
                <span class="truncate text-[13px]">{file.name}</span>
                <span class="text-muted-foreground truncate text-xs">{file.note}</span>
            </span>
        </li>
    }
}

#[component]
fn ProjectFiles(studio: RwSignal<Studio>) -> impl IntoView {
    let project = Memo::new(move |_| studio.with(|studio| studio.project));
    let items = move || {
        let _ = project.get();
        let rows = studio.with_untracked(Studio::file_rows);
        rows.into_iter()
            .map(|row| view! { <FileItem file=row.file studio=studio /> })
            .collect_view()
    };
    view! {
        <section aria-label="Project files">
            <h2 class=GROUP_TITLE>"Files, tick to attach"</h2>
            <ul class="flex flex-col gap-px">{items}</ul>
        </section>
    }
}

#[component]
fn ProjectFolder(index: usize, name: &'static str, studio: RwSignal<Studio>) -> impl IntoView {
    let is_open = Memo::new(move |_| studio.with(|studio| studio.project == index));
    let glyph = move || {
        if is_open.get() {
            return view! { <FolderOpenIcon /> }.into_any();
        }
        view! { <FolderIcon /> }.into_any()
    };
    view! {
        <div>
            <button
                type="button"
                aria-expanded=move || is_open.get().to_string()
                on:click=move |_| studio.update(|studio| studio.open_project(index))
                class=move || cn(&[PROJECT_ROW, project_look_of(is_open.get())])
            >
                {glyph}
                <span class="truncate">{name}</span>
            </button>
            <Show when=move || is_open.get()>
                <ProjectChats studio=studio />
            </Show>
        </div>
    }
}

#[component]
pub fn Sidebar(studio: RwSignal<Studio>) -> impl IntoView {
    let folders = PROJECTS
        .iter()
        .enumerate()
        .map(|(index, project)| {
            view! { <ProjectFolder index=index name=project.name studio=studio /> }
        })
        .collect_view();
    view! {
        <div class="flex h-full min-h-0 flex-col gap-4 p-3">
            <div class="flex h-8 items-center gap-2 px-1.5">
                <CompanyMark seed=APP_NAME class="size-6 rounded-md" />
                <span class="text-[13px] font-semibold">{APP_NAME}</span>
            </div>
            <Button
                variant=ButtonVariant::Outline
                class="w-full"
                on_click=move |_| studio.update(Studio::start_chat)
            >
                <PlusIcon />
                "New chat"
            </Button>
            <div class="flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto">
                <nav aria-label="Projects">
                    <h2 class=GROUP_TITLE>"Projects"</h2>
                    {folders}
                </nav>
                <ProjectFiles studio=studio />
            </div>
        </div>
    }
}
