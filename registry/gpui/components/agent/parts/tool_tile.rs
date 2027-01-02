use ndekoui_gpui::icons::{
    BlocksIcon, FileSpreadsheetIcon, FileTextIcon, GitBranchIcon, GlobeIcon, ListChecksIcon,
    MailIcon, MemoryIcon, PencilIcon, SearchIcon, TerminalIcon,
};
use ndekoui_gpui::prelude::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolTileSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ToolTileSize {
    pub fn look(self) -> Look {
        match self {
            Self::Sm => Look::new()
                .size_6()
                .rounded(theme().radius_md)
                .svg_look(|look| look.size_3p5()),
            Self::Md => Look::new()
                .size_7()
                .rounded(theme().radius_md)
                .svg_look(|look| look.size_3p5()),
            Self::Lg => Look::new()
                .size_8()
                .rounded(theme().radius_lg)
                .svg_look(|look| look.size_4()),
        }
    }
}

pub fn tool_glyph_of(tool: &str) -> AnyElement {
    match tool {
        "web_search" => SearchIcon::new().into_any_element(),
        "fetch_page" => GlobeIcon::new().into_any_element(),
        "read_sheet" => FileSpreadsheetIcon::new().into_any_element(),
        "read_file" | "write_doc" => FileTextIcon::new().into_any_element(),
        "edit_file" => PencilIcon::new().into_any_element(),
        "send_email" | "draft_email" => MailIcon::new().into_any_element(),
        "run_python" | "shell" => TerminalIcon::new().into_any_element(),
        "run_tests" => ListChecksIcon::new().into_any_element(),
        "recall" => MemoryIcon::new().into_any_element(),
        "git" => GitBranchIcon::new().into_any_element(),
        _ => BlocksIcon::new().into_any_element(),
    }
}

pub struct ToolTile {
    key: Key,
    tool: String,
    size: ToolTileSize,
    look: Option<Look>,
}

component!(ToolTile);
ndekoui_gpui::default_new!(ToolTile);

#[allow(dead_code)]
impl ToolTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tool: String::new(),
            size: Default::default(),
            look: None,
        }
    }

    pub fn tool(mut self, tool: impl Into<String>) -> Self {
        self.tool = tool.into();
        self
    }

    pub fn size(mut self, size: ToolTileSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ToolTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            tool, size, look, ..
        } = self;

        let caller_looks = look.unwrap_or_default();
        let looks = cn([
            Look::new()
                .keycap_3d()
                .text_color(theme().muted_foreground)
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center(),
            size.look(),
            caller_looks,
        ]);
        div()
            .look(looks)
            .data("aria-hidden", true)
            .child(tool_glyph_of(&tool))
    }
}
