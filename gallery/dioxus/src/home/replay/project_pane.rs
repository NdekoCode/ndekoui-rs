//! The project beside the conversation: its files as the CLI writes them,
//! then the page itself (`app/_home/replay/project-pane.tsx`).

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::highlight::highlighted_html;
use ndekoui_dioxus::icons::{FileIcon, FolderIcon, FolderOpenIcon};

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

fn entry_icon_of(entry: &TreeEntry) -> Element {
    if !entry.is_folder {
        return rsx! {
            FileIcon { class: ENTRY_ICON }
        };
    }
    if entry.depth == 0 {
        return rsx! {
            FolderOpenIcon { class: ENTRY_ICON }
        };
    }
    rsx! {
        FolderIcon { class: ENTRY_ICON }
    }
}

#[component]
fn TreeRow(index: usize, elapsed: Memo<f64>, is_selected: bool) -> Element {
    let entry = &TREE[index];
    let is_new = is_new(entry);
    let is_modified = use_memo(move || is_modified_at(&TREE[index], elapsed()));
    let is_new_file = is_new && !entry.is_folder;
    let name = entry.name();
    rsx! {
        li {
            style: indent_of(entry.depth),
            class: entry_class_of(is_new, is_selected),
            {entry_icon_of(entry)}
            span { class: "min-w-0 flex-1 truncate", "{name}" }
            if is_new_file {
                span { class: "font-mono text-[11px] text-success-foreground", "A" }
            }
            if is_modified() {
                span { class: "font-mono text-[11px] text-warning-foreground", "M" }
            }
        }
    }
}

fn shown_entries_at(elapsed: f64) -> Vec<usize> {
    let entries = TREE.iter().enumerate();
    let shown = entries.filter(|(_, entry)| is_entry_shown(entry, elapsed));
    shown.map(|(index, _)| index).collect()
}

#[component]
fn FileTree(elapsed: Memo<f64>, selected_path: Option<&'static str>) -> Element {
    let shown = use_memo(move || shown_entries_at(elapsed()));
    rsx! {
        div { class: "text-muted-foreground hidden w-52 shrink-0 flex-col gap-1 py-2 lg:flex",
            p { class: "px-3 pb-1 text-[11px] font-medium tracking-wide", "{PROJECT_NAME}" }
            ul {
                for index in shown() {
                    TreeRow {
                        key: "{index}",
                        index,
                        elapsed,
                        is_selected: selected_path == Some(TREE[index].path),
                    }
                }
            }
        }
    }
}

#[component]
fn DashboardPreview(has_stack: bool) -> Element {
    rsx! {
        div { class: "flex h-full flex-col items-center overflow-hidden px-6 pt-8",
            div { class: "flex w-full max-w-sm flex-col gap-4",
                p { class: "font-sans text-xl font-semibold", "Dashboard" }
                if has_stack {
                    div { class: "animate-settle-plain motion-reduce:animate-none", Notification28 {} }
                } else {
                    div { class: "hairline-border border-border h-24 rounded-xl border-dashed" }
                }
            }
        }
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
    #[props(into)] code: String,
    #[props(default)] added_lines: &'static [usize],
) -> Element {
    let mut tint = "";
    if !added_lines.is_empty() {
        tint = ADDED_LINES;
    }
    let classes = cn(&[CODE_SURFACE, PANE_IN, tint]);
    let html = code_html_of(&code, added_lines);
    rsx! {
        div { aria_hidden: "true", class: classes, dangerous_inner_html: html }
    }
}

/// The imports of the installed file and its first type, read from the
/// registry's own copy.
fn installed_file_head() -> String {
    let lines = INSTALLED_FILE.lines().take(INSTALLED_HEAD_LINES);
    let lines: Vec<&str> = lines.collect();
    lines.join("\n")
}

fn view_body_of(view: ProjectView) -> Element {
    match view {
        ProjectView::PreviewBefore => rsx! {
            DashboardPreview { has_stack: false }
        },
        ProjectView::PreviewAfter => rsx! {
            DashboardPreview { has_stack: true }
        },
        ProjectView::InstalledFile => rsx! {
            CodeSurface { code: installed_file_head() }
        },
        ProjectView::PageBefore => rsx! {
            CodeSurface { code: PAGE_BEFORE }
        },
        ProjectView::PageAfter => rsx! {
            CodeSurface { code: PAGE_AFTER, added_lines: PAGE_ADDED_LINES }
        },
    }
}

#[component]
pub fn ProjectPane(elapsed: Memo<f64>) -> Element {
    // The pane is drawn again only when the view changes, so the live stack
    // keeps its own state from one frame to the next.
    let view = use_memo(move || view_at(elapsed()));
    let selected_path = selected_path_of(view());
    let tab_label = tab_label_of(view());
    rsx! {
        div { class: "bg-foreground/[0.03] flex h-full min-h-0",
            FileTree { elapsed, selected_path }
            div { class: "bg-background/60 flex min-w-0 flex-1 flex-col",
                p { class: "text-muted-foreground flex h-9 shrink-0 items-center truncate px-4 font-mono text-[11.5px]",
                    "{tab_label}"
                }
                // A list of one, so each view gets an element of its own and
                // plays its entrance.
                for view in [view()] {
                    div { key: "{view:?}", class: "min-h-0 flex-1", {view_body_of(view)} }
                }
            }
        }
    }
}
