use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{
    CopyIcon, FileTextIcon, FolderIcon, FolderOpenIcon, PencilIcon, Trash2Icon,
};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuItemVariant, ContextMenuSeparator,
    ContextMenuShortcut, ContextMenuSub, ContextMenuSubContent, ContextMenuSubTrigger,
    ContextMenuTrigger,
};
use crate::components::ui::empty_state::EmptyState;
use crate::components::ui::input::Input;

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW: &str = "focus-visible:ring-ring/25 flex h-11 w-full cursor-default items-center gap-3 rounded-lg px-2.5 text-left transition-colors duration-150 outline-none select-none focus-visible:ring-[3px]";

const ROW_ON: &str = "bg-foreground/[0.06]";

const ROW_OFF: &str = "hover:bg-foreground/[0.03]";

const FOCUS_DELAY_MS: u64 = 200;

const FOLDERS: [&str; 3] = ["Contracts", "Invoices", "Archive"];

const NO_ACTION: &str = "Right press a file to act on it.";

#[derive(Clone, Debug, PartialEq)]
struct FileEntry {
    id: u32,
    name: String,
    folder: &'static str,
    size: &'static str,
}

fn first_files() -> Vec<FileEntry> {
    let entries = [
        (1, "Lease renewal.pdf", "Contracts", "412 KB"),
        (2, "Studio quote.pdf", "Invoices", "88 KB"),
        (3, "Site photos notes.txt", "Archive", "6 KB"),
        (4, "Insurance 2026.pdf", "Contracts", "1.2 MB"),
    ];
    let files = entries.map(|(id, name, folder, size)| FileEntry {
        id,
        name: name.to_string(),
        folder,
        size,
    });
    files.to_vec()
}

fn copy_name_of(name: &str) -> String {
    let Some((stem, ending)) = name.rsplit_once('.') else {
        return format!("{name} copy");
    };
    format!("{stem} copy.{ending}")
}

fn duplicated(files: &[FileEntry], id: u32) -> Vec<FileEntry> {
    let mut next = files.to_vec();
    let Some(index) = files.iter().position(|file| file.id == id) else {
        return next;
    };
    let highest = files.iter().map(|file| file.id).max().unwrap_or_default();
    let mut copy = files[index].clone();
    copy.id = highest + 1;
    copy.name = copy_name_of(&copy.name);
    next.insert(index + 1, copy);
    next
}

fn row_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return ROW_ON;
    }
    ROW_OFF
}

#[component]
fn RenameRow(
    name: String,
    #[prop(into)] on_save: Callback<String>,
    #[prop(into)] on_cancel: Callback<()>,
) -> impl IntoView {
    let label = format!("New name for {name}");
    let text = RwSignal::new(name);
    let field = NodeRef::<html::Input>::new();
    let is_blank = Signal::derive(move || text.with(|text| text.trim().is_empty()));
    Effect::new(move |_| {
        let Some(input) = field.get() else {
            return;
        };
        let timer = start_timeout(
            move || {
                let _ = input.focus();
            },
            FOCUS_DELAY_MS,
        );
        on_cleanup(move || timer.clear());
    });
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let wanted = text.with_untracked(|text| text.trim().to_string());
        if !wanted.is_empty() {
            on_save.run(wanted);
        }
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            on_cancel.run(());
        }
    };
    view! {
        <form class="flex h-11 items-center gap-1 px-1" on:submit=save>
            <Input
                node_ref=field
                class="flex-1"
                value=text
                on_value_change=move |next: String| text.set(next)
                attr:aria-label=label
                on:keydown=press_key
            />
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                on_click=move |_: ev::MouseEvent| on_cancel.run(())
            >
                "Cancel"
            </Button>
            <Button r#type="submit" disabled=is_blank>
                "Save"
            </Button>
        </form>
    }
}

#[component]
pub fn ContextMenu01() -> impl IntoView {
    let files = RwSignal::new(first_files());
    let target = RwSignal::new(1_u32);
    let renaming = RwSignal::new(None::<u32>);
    let before = RwSignal::new(None::<Vec<FileEntry>>);
    let status = RwSignal::new(NO_ACTION.to_string());
    let name_of = move || {
        let id = target.get_untracked();
        let listed = files.get_untracked();
        let found = listed.into_iter().find(|file| file.id == id);
        found.map(|file| file.name).unwrap_or_default()
    };
    let change = move |next: Vec<FileEntry>, text: String| {
        before.set(Some(files.get_untracked()));
        files.set(next);
        status.set(text);
    };
    let duplicate = move |_: ev::MouseEvent| {
        let name = name_of();
        let next = files.with_untracked(|files| duplicated(files, target.get_untracked()));
        change(next, format!("{name} duplicated"));
    };
    let remove = move |_: ev::MouseEvent| {
        let name = name_of();
        let id = target.get_untracked();
        let mut next = files.get_untracked();
        next.retain(|file| file.id != id);
        change(next, format!("{name} deleted"));
    };
    let move_to = move |folder: &'static str| {
        let name = name_of();
        let id = target.get_untracked();
        let mut next = files.get_untracked();
        for file in &mut next {
            if file.id == id {
                file.folder = folder;
            }
        }
        change(next, format!("{name} moved to {folder}"));
    };
    let rename = move |id: u32, name: String| {
        let mut next = files.get_untracked();
        for file in &mut next {
            if file.id == id {
                file.name = name.clone();
            }
        }
        renaming.set(None);
        change(next, format!("Renamed to {name}"));
    };
    let restore = move |_: ev::MouseEvent| {
        if let Some(saved) = before.get_untracked() {
            files.set(saved);
        }
        before.set(None);
        status.set("Last change undone".to_string());
    };
    let is_empty = Signal::derive(move || files.with(Vec::is_empty));
    let current_folder = move || {
        let id = target.get();
        let found = files.with(|files| {
            let file = files.iter().find(|file| file.id == id);
            file.map(|file| file.folder)
        });
        found.unwrap_or_default()
    };
    let has_before = move || before.with(Option::is_some);
    let row = move |file: FileEntry| {
        let id = file.id;
        let is_renaming = Memo::new(move |_| renaming.get() == Some(id));
        let is_target = move || target.get() == id;
        let file = StoredValue::new(file);
        let content = move || {
            let file = file.get_value();
            if is_renaming.get() {
                return view! {
                    <RenameRow
                        name=file.name
                        on_save=move |name: String| rename(id, name)
                        on_cancel=move |_: ()| renaming.set(None)
                    />
                }
                .into_any();
            }
            view! {
                <button
                    type="button"
                    aria-pressed=move || is_target().to_string()
                    class=move || cn(&[ROW, row_tone_of(is_target())])
                    on:click=move |_| target.set(id)
                    on:contextmenu=move |_| target.set(id)
                    on:pointerdown=move |_| target.set(id)
                    on:focus=move |_| target.set(id)
                >
                    <FileTextIcon class="text-muted-foreground size-4 shrink-0" />
                    <span class="min-w-0 flex-1 truncate text-[13px]">{file.name}</span>
                    <span class="text-muted-foreground shrink-0 text-xs">{file.folder}</span>
                    <span class="text-muted-foreground w-14 shrink-0 text-right text-xs tabular-nums">
                        {file.size}
                    </span>
                </button>
            }
            .into_any()
        };
        view! { <li>{content}</li> }
    };
    view! {
        <div class=CARD>
            <ContextMenu>
                <ContextMenuTrigger disabled=is_empty>
                    <Show when=move || is_empty.get()>
                        <EmptyState
                            title="This folder is empty"
                            description="Undo the last change to bring the file back."
                            icon=|| view! { <FolderOpenIcon /> }
                        />
                    </Show>
                    <ul class="flex flex-col">
                        <For
                            each=move || files.get()
                            key=|file| (file.id, file.name.clone(), file.folder)
                            children=row
                        />
                    </ul>
                </ContextMenuTrigger>
                <ContextMenuContent label="File actions">
                    <ContextMenuItem on_click=move |_: ev::MouseEvent| {
                        renaming.set(Some(target.get_untracked()))
                    }>
                        <PencilIcon />
                        "Rename"
                        <ContextMenuShortcut>"R"</ContextMenuShortcut>
                    </ContextMenuItem>
                    <ContextMenuItem on_click=duplicate>
                        <CopyIcon />
                        "Duplicate"
                        <ContextMenuShortcut>"D"</ContextMenuShortcut>
                    </ContextMenuItem>
                    <ContextMenuSub>
                        <ContextMenuSubTrigger>
                            <FolderIcon />
                            "Move to"
                        </ContextMenuSubTrigger>
                        <ContextMenuSubContent>
                            {FOLDERS
                                .into_iter()
                                .map(|folder| {
                                    let is_here = Signal::derive(move || {
                                        folder == current_folder()
                                    });
                                    view! {
                                        <ContextMenuItem
                                            disabled=is_here
                                            on_click=move |_: ev::MouseEvent| move_to(folder)
                                        >
                                            {folder}
                                        </ContextMenuItem>
                                    }
                                })
                                .collect_view()}
                        </ContextMenuSubContent>
                    </ContextMenuSub>
                    <ContextMenuSeparator />
                    <ContextMenuItem variant=ContextMenuItemVariant::Destructive on_click=remove>
                        <Trash2Icon />
                        "Delete"
                    </ContextMenuItem>
                </ContextMenuContent>
            </ContextMenu>
            <div class="flex h-9 items-center justify-between gap-2 ps-2.5">
                <p aria-live="polite" class="text-muted-foreground min-w-0 truncate text-xs">
                    {move || status.get()}
                </p>
                <Show when=has_before>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=restore>
                        "Undo"
                    </Button>
                </Show>
            </div>
        </div>
    }
}
