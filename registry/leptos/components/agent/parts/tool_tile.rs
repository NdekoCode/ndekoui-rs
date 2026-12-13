#![allow(dead_code, reason = "each item uses only some of the sizes")]

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    BlocksIcon, FileSpreadsheetIcon, FileTextIcon, GitBranchIcon, GlobeIcon, ListChecksIcon,
    MailIcon, MemoryIcon, PencilIcon, SearchIcon, TerminalIcon,
};

/// The size of a tool's tile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ToolTileSize {
    /// The square, the corners and the glyph of the size.
    pub const fn class(self) -> &'static str {
        match self {
            Self::Sm => "size-6 rounded-md [&_svg]:size-3.5",
            Self::Md => "size-7 rounded-md [&_svg]:size-3.5",
            Self::Lg => "size-8 rounded-lg [&_svg]:size-4",
        }
    }
}

/// The glyph of a tool, by its name. A tool with no glyph of its own gets
/// the blocks.
pub fn tool_glyph_of(tool: &str) -> AnyView {
    match tool {
        "web_search" => view! { <SearchIcon /> }.into_any(),
        "fetch_page" => view! { <GlobeIcon /> }.into_any(),
        "read_sheet" => view! { <FileSpreadsheetIcon /> }.into_any(),
        "read_file" | "write_doc" => view! { <FileTextIcon /> }.into_any(),
        "edit_file" => view! { <PencilIcon /> }.into_any(),
        "send_email" | "draft_email" => view! { <MailIcon /> }.into_any(),
        "run_python" | "shell" => view! { <TerminalIcon /> }.into_any(),
        "run_tests" => view! { <ListChecksIcon /> }.into_any(),
        "recall" => view! { <MemoryIcon /> }.into_any(),
        "git" => view! { <GitBranchIcon /> }.into_any(),
        _ => view! { <BlocksIcon /> }.into_any(),
    }
}

/// The tool name sits beside the tile or in the label of its control, so
/// screen readers skip the glyph.
#[component]
pub fn ToolTile(
    #[prop(into)] tool: String,
    #[prop(optional)] size: ToolTileSize,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            "keycap-3d text-muted-foreground inline-flex shrink-0 items-center justify-center",
            size.class(),
            &caller_classes,
        ])
    };
    view! {
        <span aria-hidden="true" class=classes>
            {tool_glyph_of(&tool)}
        </span>
    }
}
