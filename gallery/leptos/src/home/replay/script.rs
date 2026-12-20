//! The replay of a session in Claude Code, on a timeline in milliseconds.
//! The tool names are those the `cargo ndekoui mcp` server gives, and the
//! output is what `cargo ndekoui add` prints in a project that has its theme,
//! cut down to its files and its totals.

pub struct Chapter {
    pub title: &'static str,
    pub detail: &'static str,
    pub start_ms: f64,
    pub end_ms: f64,
}

pub const CHAPTERS: [Chapter; 4] = [
    Chapter {
        title: "Ask",
        detail: "Say what the screen needs, in your own words",
        start_ms: 0.0,
        end_ms: 4200.0,
    },
    Chapter {
        title: "Find",
        detail: "The ndekoui server searches the catalogue",
        start_ms: 4200.0,
        end_ms: 9200.0,
    },
    Chapter {
        title: "Install",
        detail: "cargo ndekoui writes the files into your project",
        start_ms: 9200.0,
        end_ms: 15200.0,
    },
    Chapter {
        title: "Use",
        detail: "The component is on the page, ready to try",
        start_ms: 15200.0,
        end_ms: TOTAL_MS,
    },
];

pub const TOTAL_MS: f64 = 24000.0;

pub const PROJECT_NAME: &str = "my-app";

#[derive(Clone, Copy)]
pub enum OutputTone {
    Muted,
    Default,
    Success,
}

/// A line of the session after the prompt.
pub enum SessionLine {
    Call {
        at: f64,
        done_at: f64,
        label: &'static str,
        detail: &'static str,
    },
    Output {
        at: f64,
        text: &'static str,
        tone: OutputTone,
        is_first: bool,
    },
    Reply {
        at: f64,
        text: &'static str,
    },
}

impl SessionLine {
    pub fn at(&self) -> f64 {
        match self {
            Self::Call { at, .. } => *at,
            Self::Output { at, .. } => *at,
            Self::Reply { at, .. } => *at,
        }
    }
}

/// The first line under a call.
const fn first_output(at: f64, tone: OutputTone, text: &'static str) -> SessionLine {
    SessionLine::Output {
        at,
        text,
        tone,
        is_first: true,
    }
}

const fn output(at: f64, tone: OutputTone, text: &'static str) -> SessionLine {
    SessionLine::Output {
        at,
        text,
        tone,
        is_first: false,
    }
}

pub const PROMPT_AT: f64 = 500.0;

pub const PROMPT_TEXT: &str = "Add a stack of notifications to the dashboard page. Use ndekoui.";

pub const CHARACTER_MS: f64 = 34.0;

/// What the session prints after the prompt, in order.
pub static SESSION: [SessionLine; 18] = [
    SessionLine::Reply {
        at: 3400.0,
        text: "I will look for it in the ndekoui catalogue.",
    },
    SessionLine::Call {
        at: 4400.0,
        done_at: 5600.0,
        label: "ndeko-ui-rs · search_items",
        detail: "(query: \"notification stack\")",
    },
    first_output(
        5700.0,
        OutputTone::Default,
        "notification-28   Stack of notifications",
    ),
    SessionLine::Call {
        at: 6800.0,
        done_at: 7700.0,
        label: "ndeko-ui-rs · get_install_command",
        detail: "(names: [\"notification-28\"])",
    },
    first_output(
        7800.0,
        OutputTone::Default,
        "cargo ndekoui add notification-28",
    ),
    SessionLine::Call {
        at: 9400.0,
        done_at: 13600.0,
        label: "Bash",
        detail: "(cargo ndekoui add notification-28)",
    },
    first_output(10200.0, OutputTone::Muted, "  same     style/ndeko.css"),
    output(
        10400.0,
        OutputTone::Muted,
        "  create   src/components/ui/button.rs",
    ),
    output(
        10600.0,
        OutputTone::Muted,
        "  create   src/components/ui/status_orb.rs",
    ),
    output(
        10800.0,
        OutputTone::Muted,
        "  create   src/components/notification/notification_28.rs",
    ),
    output(11600.0, OutputTone::Muted, "Cargo.toml:"),
    output(
        11750.0,
        OutputTone::Muted,
        "  add      ndekoui-leptos = \"0.1.0\"",
    ),
    output(
        12950.0,
        OutputTone::Success,
        "3 files written, 1 already up to date.",
    ),
    output(13200.0, OutputTone::Success, "1 crate added to Cargo.toml."),
    output(
        13500.0,
        OutputTone::Success,
        "6 `mod` lines written, in 4 files.",
    ),
    SessionLine::Call {
        at: 15400.0,
        done_at: 16200.0,
        label: "Update",
        detail: "(src/dashboard.rs)",
    },
    first_output(16300.0, OutputTone::Muted, "3 lines added"),
    SessionLine::Reply {
        at: 19200.0,
        text: "The stack is on the dashboard. Hover it to spread the toasts.",
    },
];

/// What the session does to a file of the project, and when.
#[derive(Clone, Copy)]
pub enum Change {
    None,
    AddedAt(f64),
    ModifiedAt(f64),
}

pub struct TreeEntry {
    pub path: &'static str,
    pub depth: u32,
    pub is_folder: bool,
    pub change: Change,
}

impl TreeEntry {
    /// The last part of its path.
    pub fn name(&self) -> &'static str {
        let last_part = self.path.rsplit('/').next();
        last_part.unwrap_or(self.path)
    }
}

const fn folder(path: &'static str, depth: u32, change: Change) -> TreeEntry {
    TreeEntry {
        path,
        depth,
        is_folder: true,
        change,
    }
}

const fn file(path: &'static str, depth: u32, change: Change) -> TreeEntry {
    TreeEntry {
        path,
        depth,
        is_folder: false,
        change,
    }
}

/// The files of the project, as the starter lays them out.
pub static TREE: [TreeEntry; 18] = [
    folder("src", 0, Change::None),
    folder("src/components", 1, Change::AddedAt(12650.0)),
    folder("src/components/notification", 2, Change::AddedAt(12950.0)),
    file(
        "src/components/notification/mod.rs",
        3,
        Change::AddedAt(13500.0),
    ),
    file(INSTALLED_FILE_PATH, 3, Change::AddedAt(12950.0)),
    folder("src/components/ui", 2, Change::AddedAt(12650.0)),
    file("src/components/ui/button.rs", 3, Change::AddedAt(12650.0)),
    file("src/components/ui/mod.rs", 3, Change::AddedAt(13500.0)),
    file(
        "src/components/ui/status_orb.rs",
        3,
        Change::AddedAt(12800.0),
    ),
    file("src/components/mod.rs", 2, Change::AddedAt(13500.0)),
    file(PAGE_FILE_PATH, 1, Change::ModifiedAt(16200.0)),
    file("src/main.rs", 1, Change::ModifiedAt(13500.0)),
    folder("style", 0, Change::None),
    file("style/main.css", 1, Change::None),
    file("style/ndeko.css", 1, Change::None),
    file("Cargo.toml", 0, Change::ModifiedAt(13200.0)),
    file("index.html", 0, Change::None),
    file("Trunk.toml", 0, Change::None),
];

#[derive(Clone, Copy, PartialEq)]
pub enum ProjectView {
    PreviewBefore,
    InstalledFile,
    PageBefore,
    PageAfter,
    PreviewAfter,
}

/// What the right pane shows, in order, from the moment it starts.
const PROJECT_VIEWS: [(ProjectView, f64); 5] = [
    (ProjectView::PreviewBefore, 0.0),
    (ProjectView::InstalledFile, 12950.0),
    (ProjectView::PageBefore, 15400.0),
    (ProjectView::PageAfter, 16200.0),
    (ProjectView::PreviewAfter, 18600.0),
];

pub const INSTALLED_FILE_PATH: &str = "src/components/notification/notification_28.rs";

pub const PAGE_FILE_PATH: &str = "src/dashboard.rs";

pub const PREVIEW_ADDRESS: &str = "localhost:8080/dashboard";

/// The file as the CLI writes it.
pub const INSTALLED_FILE: &str =
    include_str!("../../../../../registry/leptos/components/notification/notification_28.rs");

/// Its imports and its first type.
pub const INSTALLED_HEAD_LINES: usize = 17;

pub const PAGE_BEFORE: &str = r#"use leptos::prelude::*;

#[component]
pub fn DashboardPage() -> impl IntoView {
    view! {
        <main class="mx-auto max-w-md p-8">
            <h1 class="text-xl font-semibold">"Dashboard"</h1>
        </main>
    }
}"#;

pub const PAGE_AFTER: &str = r#"use leptos::prelude::*;

use crate::components::notification::notification_28::Notification28;

#[component]
pub fn DashboardPage() -> impl IntoView {
    view! {
        <main class="mx-auto max-w-md p-8">
            <h1 class="text-xl font-semibold">"Dashboard"</h1>
            <Notification28 />
        </main>
    }
}"#;

/// Line numbers, from 1, of the lines the edit adds to the page.
pub const PAGE_ADDED_LINES: &[usize] = &[2, 3, 10];

pub fn chapter_index_at(elapsed: f64) -> usize {
    let index = CHAPTERS.iter().position(|chapter| elapsed < chapter.end_ms);
    let last_index = CHAPTERS.len() - 1;
    index.unwrap_or(last_index)
}

pub fn chapter_progress_of(chapter: &Chapter, elapsed: f64) -> f64 {
    let length = chapter.end_ms - chapter.start_ms;
    let into = elapsed - chapter.start_ms;
    let ratio = into / length;
    ratio.clamp(0.0, 1.0)
}

pub fn view_at(elapsed: f64) -> ProjectView {
    let mut current = ProjectView::PreviewBefore;
    for (view, from) in PROJECT_VIEWS {
        if elapsed >= from {
            current = view;
        }
    }
    current
}
