#![allow(dead_code, reason = "each item uses only some of the sizes")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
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
pub fn tool_glyph_of(tool: &str) -> Element {
    match tool {
        "web_search" => rsx! {
            SearchIcon {}
        },
        "fetch_page" => rsx! {
            GlobeIcon {}
        },
        "read_sheet" => rsx! {
            FileSpreadsheetIcon {}
        },
        "read_file" | "write_doc" => rsx! {
            FileTextIcon {}
        },
        "edit_file" => rsx! {
            PencilIcon {}
        },
        "send_email" | "draft_email" => rsx! {
            MailIcon {}
        },
        "run_python" | "shell" => rsx! {
            TerminalIcon {}
        },
        "run_tests" => rsx! {
            ListChecksIcon {}
        },
        "recall" => rsx! {
            MemoryIcon {}
        },
        "git" => rsx! {
            GitBranchIcon {}
        },
        _ => rsx! {
            BlocksIcon {}
        },
    }
}

/// The tool name sits beside the tile or in the label of its control, so
/// screen readers skip the glyph.
#[component]
pub fn ToolTile(
    #[props(into)] tool: String,
    #[props(default)] size: ToolTileSize,
    #[props(into)] class: Option<String>,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "keycap-3d text-muted-foreground inline-flex shrink-0 items-center justify-center",
        size.class(),
        &caller_classes,
    ]);
    rsx! {
        span { "aria-hidden": "true", class: classes, {tool_glyph_of(&tool)} }
    }
}
