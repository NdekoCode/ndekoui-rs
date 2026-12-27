use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FolderOpenIcon, SearchIcon};
use ndekoui_leptos::motion::use_measured_size;

use super::dom::has_command;
use super::file_item::{FileItem, focus_file};
use super::model::{Look, Place};
use super::store::{Store, act};

const TILE_PX: f64 = 144.0;

const GAP_PX: f64 = 8.0;

fn list_look_of(look: Look) -> &'static str {
    match look {
        Look::Grid => "grid grid-cols-[repeat(auto-fill,minmax(9rem,1fr))] gap-2",
        Look::List => "flex flex-col gap-px",
    }
}

fn columns_of(look: Look, width: f64) -> i32 {
    match look {
        Look::Grid => {
            let columns = ((width + GAP_PX) / (TILE_PX + GAP_PX)).floor();
            columns.max(1.0) as i32
        }
        Look::List => 1,
    }
}

fn step_of(key: &str, columns: i32) -> Option<i32> {
    match key {
        "ArrowLeft" => Some(-1),
        "ArrowRight" => Some(1),
        "ArrowUp" => Some(-columns),
        "ArrowDown" => Some(columns),
        _ => None,
    }
}

fn nothing(store: Store) -> AnyView {
    let query = store.with(|cabinet| cabinet.query.trim().to_string());
    let place = store.with(|cabinet| cabinet.place);
    let (title, hint) = match place {
        Place::Starred => ("Nothing starred yet", "Add a star from the menu of a file."),
        Place::Folder(_) => ("This folder is empty", "Upload files or move some here."),
    };
    if query.is_empty() {
        return view! {
            <FolderOpenIcon class="mb-2 size-6" />
            <p class="text-foreground text-sm font-medium">{title}</p>
            <p class="text-[13px]">{hint}</p>
        }
        .into_any();
    }
    view! {
        <SearchIcon class="mb-2 size-6" />
        <p class="text-foreground text-sm font-medium">{format!("No file called {query}")}</p>
        <p class="text-[13px]">"Try a shorter word."</p>
    }
    .into_any()
}

#[component]
pub fn FileList(store: Store, #[prop(into)] is_narrow: Signal<bool>) -> impl IntoView {
    let measured = use_measured_size();
    let look = Memo::new(move |_| store.with(|cabinet| cabinet.look));
    let rows = Memo::new(move |_| {
        let look = look.get();
        let shown = store.with(|cabinet| cabinet.shown()).into_iter();
        shown
            .map(|item| (item.id, look))
            .collect::<Vec<(u32, Look)>>()
    });
    let title = move || store.with(|cabinet| cabinet.title());
    let press = move |event: ev::KeyboardEvent| {
        let is_ignored = has_command(&event) || event.alt_key();
        if is_ignored {
            return;
        }
        let size = untrack(|| measured.size());
        let width = size.map_or(0.0, |size| size.width);
        let columns = columns_of(look.get_untracked(), width);
        let Some(step) = step_of(&event.key(), columns) else {
            return;
        };
        event.prevent_default();
        let mut next = None;
        act(store, |cabinet| next = cabinet.step(step));
        if let Some(id) = next {
            focus_file(id);
        }
    };
    let empty = move || {
        view! {
            <div class="text-muted-foreground flex flex-1 flex-col items-center justify-center gap-1 p-6 text-center">
                {move || nothing(store)}
            </div>
        }
    };
    view! {
        <div class="flex min-h-0 flex-1 flex-col overflow-y-auto px-2 pb-24 @4xl:px-3">
            <Show when=move || rows.with(|rows| !rows.is_empty()) fallback=empty>
                <ul
                    node_ref=measured.node()
                    aria-label=title
                    class=move || list_look_of(look.get())
                    on:keydown=press
                >
                    <For
                        each=move || rows.get()
                        key=|row| *row
                        children=move |(id, look)| {
                            view! { <FileItem store=store id=id look=look is_narrow=is_narrow /> }
                        }
                    />
                </ul>
            </Show>
        </div>
    }
}
