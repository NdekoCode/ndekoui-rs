//! The project beside the conversation: its files as the CLI writes them,
//! then the page itself (`app/_home/replay/project-pane.tsx`).

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::highlight::highlighted_html;
use ndekoui_leptos::icons::{FileIcon, FolderIcon, FolderOpenIcon};

use super::script::{
    Change, INSTALLED_FILE, INSTALLED_FILE_PATH, INSTALLED_HEAD_LINES, PAGE_ADDED_LINES,
    PAGE_AFTER, PAGE_BEFORE, PAGE_FILE_PATH, PREVIEW_ADDRESS, PROJECT_NAME, ProjectView, TREE,
    TreeEntry, view_at,
};
use crate::components::notification::notification_28::Notification28;

const PANE_IN: &str = "animate-line-in motion-reduce:animate-none";

const CODE_SURFACE: &str = "h-full overflow-hidden px-4 py-3 font-mono text-[12.5px] leading-5 [&_.line]:inline-block [&_.line]:w-full [&_pre]:!bg-transparent [mask-image:linear-gradient(to_bottom,black_75%,transparent)]";

/// The lines the edit adds, tinted from the edge of the pane to the other.
const ADDED_LINES: &str = "[&_.line.is-added]:bg-success/12 [&_.line.is-added]:-mx-4 [&_.line.is-added]:px-4 [&_.line.is-added]:shadow-[inset_2px_0_0_var(--success)]";

const CODE_LANGUAGE: &str = "rust";

/// How the highlighter opens each line.
const LINE_OPEN: &str = "<span class=\"line\">";

const ADDED_LINE_OPEN: &str = "<span class=\"line is-added\">";

const ENTRY_ICON: &str = "size-3.5 shrink-0 opacity-60";

const ENTRY: &str = "flex h-6 items-center gap-1.5 pe-3 text-[12.5px]";

fn is_entry_shown(entry: &TreeEntry, elapsed: f64) -> bool {
    let Change::AddedAt(added_at) = entry.change else {
        return true;
    };
    elapsed >= added_at
}

fn is_modified_at(entry: &TreeEntry, elapsed: f64) -> bool {
    let Change::ModifiedAt(modified_at) = entry.change else {
        return false;
    };
    elapsed >= modified_at
}

fn is_new(entry: &TreeEntry) -> bool {
    matches!(entry.change, Change::AddedAt(_))
}

fn selected_path_of(view: ProjectView) -> Option<&'static str> {
    match view {
        ProjectView::InstalledFile => Some(INSTALLED_FILE_PATH),
        ProjectView::PageBefore | ProjectView::PageAfter => Some(PAGE_FILE_PATH),
        ProjectView::PreviewBefore | ProjectView::PreviewAfter => None,
    }
}

fn tab_label_of(view: ProjectView) -> &'static str {
    selected_path_of(view).unwrap_or(PREVIEW_ADDRESS)
}

fn indent_of(depth: u32) -> String {
    let indent = 0.75 + f64::from(depth) * 0.75;
    format!("padding-inline-start:{indent}rem")
}

fn entry_class_of(is_new: bool, is_selected: bool) -> String {
    let mut arrival = "";
    let mut ink = "";
    let mut selection = "";
    if is_new {
        arrival = PANE_IN;
        ink = "text-success-foreground";
    }
    if is_selected {
        selection = "bg-foreground/[0.07] text-foreground";
    }
    cn(&[ENTRY, arrival, ink, selection])
}

fn entry_icon_of(entry: &TreeEntry) -> AnyView {
    if !entry.is_folder {
        return view! { <FileIcon class=ENTRY_ICON /> }.into_any();
    }
    if entry.depth == 0 {
        return view! { <FolderOpenIcon class=ENTRY_ICON /> }.into_any();
    }
    view! { <FolderIcon class=ENTRY_ICON /> }.into_any()
}

#[component]
fn TreeRow(
    entry: &'static TreeEntry,
    elapsed: Signal<f64>,
    selected_path: Signal<Option<&'static str>>,
) -> impl IntoView {
    let is_new = is_new(entry);
    let is_modified = Memo::new(move |_| is_modified_at(entry, elapsed.get()));
    let is_new_file = is_new && !entry.is_folder;
    let is_selected = move || selected_path.get() == Some(entry.path);
    view! {
        <li
            style=indent_of(entry.depth)
            class=move || entry_class_of(is_new, is_selected())
        >
            {entry_icon_of(entry)}
            <span class="min-w-0 flex-1 truncate">{entry.name()}</span>
            {is_new_file
                .then(|| {
                    view! {
                        <span class="font-mono text-[11px] text-success-foreground">"A"</span>
                    }
                })}
            <Show when=move || is_modified.get()>
                <span class="font-mono text-[11px] text-warning-foreground">"M"</span>
            </Show>
        </li>
    }
}

fn shown_entries_at(elapsed: f64) -> Vec<usize> {
    let entries = TREE.iter().enumerate();
    let shown = entries.filter(|(_, entry)| is_entry_shown(entry, elapsed));
    shown.map(|(index, _)| index).collect()
}

#[component]
fn FileTree(elapsed: Signal<f64>, selected_path: Signal<Option<&'static str>>) -> impl IntoView {
    let shown = Memo::new(move |_| shown_entries_at(elapsed.get()));
    view! {
        <div class="text-muted-foreground hidden w-52 shrink-0 flex-col gap-1 py-2 lg:flex">
            <p class="px-3 pb-1 text-[11px] font-medium tracking-wide">{PROJECT_NAME}</p>
            <ul>
                <For each=move || shown.get() key=|index| *index let:index>
                    <TreeRow entry=&TREE[index] elapsed=elapsed selected_path=selected_path />
                </For>
            </ul>
        </div>
    }
}

#[component]
fn DashboardPreview(has_stack: bool) -> impl IntoView {
    let stack = has_stack.then(|| {
        view! {
            <div class="animate-settle-plain motion-reduce:animate-none">
                <Notification28 />
            </div>
        }
    });
    let empty = (!has_stack).then(|| {
        view! { <div class="hairline-border border-border h-24 rounded-xl border-dashed"></div> }
    });
    view! {
        <div class="flex h-full flex-col items-center overflow-hidden px-6 pt-8">
            <div class="flex w-full max-w-sm flex-col gap-4">
                <p class="font-sans text-xl font-semibold">"Dashboard"</p>
                {stack}
                {empty}
            </div>
        </div>
    }
}

/// `code` as the site colours it, with the lines the edit adds marked.
/// `added_lines` are line numbers, from 1.
fn code_html_of(code: &str, added_lines: &[usize]) -> String {
    let html = highlighted_html(code, CODE_LANGUAGE);
    let mut marked = String::new();
    // What comes before the first line is the opening of the block.
    for (number, part) in html.split(LINE_OPEN).enumerate() {
        let is_added = added_lines.contains(&number);
        if is_added {
            marked.push_str(ADDED_LINE_OPEN);
        } else if number > 0 {
            marked.push_str(LINE_OPEN);
        }
        marked.push_str(part);
    }
    marked
}

#[component]
fn CodeSurface(
    #[prop(into)] code: String,
    #[prop(optional)] added_lines: &'static [usize],
) -> impl IntoView {
    let mut tint = "";
    if !added_lines.is_empty() {
        tint = ADDED_LINES;
    }
    let classes = cn(&[CODE_SURFACE, PANE_IN, tint]);
    let html = code_html_of(&code, added_lines);
    view! { <div aria-hidden="true" class=classes inner_html=html></div> }
}

/// The imports of the installed file and its first type, read from the
/// registry's own copy.
fn installed_file_head() -> String {
    let lines = INSTALLED_FILE.lines().take(INSTALLED_HEAD_LINES);
    let lines: Vec<&str> = lines.collect();
    lines.join("\n")
}

fn view_body_of(view: ProjectView) -> AnyView {
    match view {
        ProjectView::PreviewBefore => view! { <DashboardPreview has_stack=false /> }.into_any(),
        ProjectView::PreviewAfter => view! { <DashboardPreview has_stack=true /> }.into_any(),
        ProjectView::InstalledFile => {
            view! { <CodeSurface code=installed_file_head() /> }.into_any()
        }
        ProjectView::PageBefore => view! { <CodeSurface code=PAGE_BEFORE /> }.into_any(),
        ProjectView::PageAfter => {
            view! { <CodeSurface code=PAGE_AFTER added_lines=PAGE_ADDED_LINES /> }.into_any()
        }
    }
}

#[component]
pub fn ProjectPane(elapsed: Signal<f64>) -> impl IntoView {
    let view = Memo::new(move |_| view_at(elapsed.get()));
    let selected_path = Signal::derive(move || selected_path_of(view.get()));
    // The body is drawn again only when the view changes, so the live stack
    // keeps its own state from one frame to the next.
    let body = move || view_body_of(view.get());
    view! {
        <div class="bg-foreground/[0.03] flex h-full min-h-0">
            <FileTree elapsed=elapsed selected_path=selected_path />
            <div class="bg-background/60 flex min-w-0 flex-1 flex-col">
                <p class="text-muted-foreground flex h-9 shrink-0 items-center truncate px-4 font-mono text-[11.5px]">
                    {move || tab_label_of(view.get())}
                </p>
                <div class="min-h-0 flex-1">{body}</div>
            </div>
        </div>
    }
}
