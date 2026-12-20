use crate::components::lib::brand_logos::BrandSlug;

/// A tool of the stack, known by its brand.
pub type ToolId = BrandSlug;

#[derive(PartialEq)]
pub struct Tool {
    pub id: ToolId,
    /// The tool's id as ndekoui writes it, for `data-tool`.
    pub slug: &'static str,
    /// The demo's press on the tool's pill: `tool-<slug>`.
    pub press: &'static str,
    pub kind: &'static str,
    pub summary: &'static str,
}

pub struct Section {
    pub title: &'static str,
    pub description: &'static str,
}

pub const SECTION: Section = Section {
    title: "Bring your stack in one tool at a time",
    description: "Press a tool to see what Harbourline does with it, then connect it. Connected tools keep their colour, so the rows fill in as your stack comes together.",
};

pub const TOOLS: &[Tool] = &[
    Tool {
        id: BrandSlug::Gmail,
        slug: "gmail",
        press: "tool-gmail",
        kind: "Mail",
        summary: "Threads from your inbox become tasks, with the sender and the files attached.",
    },
    Tool {
        id: BrandSlug::Notion,
        slug: "notion",
        press: "tool-notion",
        kind: "Docs",
        summary: "Pages you link show their title and status on the task they belong to.",
    },
    Tool {
        id: BrandSlug::Linear,
        slug: "linear",
        press: "tool-linear",
        kind: "Issues",
        summary: "Issues stay in step with Harbourline tasks, in both directions.",
    },
    Tool {
        id: BrandSlug::GitHub,
        slug: "github",
        press: "tool-github",
        kind: "Code",
        summary: "Pull requests attach to the task and close it when they are merged.",
    },
    Tool {
        id: BrandSlug::Figma,
        slug: "figma",
        press: "tool-figma",
        kind: "Design",
        summary: "Frames appear on the task as a live preview, never as a stale export.",
    },
    Tool {
        id: BrandSlug::Stripe,
        slug: "stripe",
        press: "tool-stripe",
        kind: "Payments",
        summary: "Paid invoices mark their task as billed, with no copy and paste.",
    },
    Tool {
        id: BrandSlug::Zoom,
        slug: "zoom",
        press: "tool-zoom",
        kind: "Calls",
        summary: "Meetings you start from a task keep their notes on that task.",
    },
    Tool {
        id: BrandSlug::GoogleDrive,
        slug: "googledrive",
        press: "tool-googledrive",
        kind: "Files",
        summary: "Files you pick open from the task and stay in your own Drive.",
    },
    Tool {
        id: BrandSlug::Jira,
        slug: "jira",
        press: "tool-jira",
        kind: "Issues",
        summary: "Tickets sync their status to the card, so nobody updates two boards.",
    },
    Tool {
        id: BrandSlug::Sentry,
        slug: "sentry",
        press: "tool-sentry",
        kind: "Errors",
        summary: "A new error opens a task with its stack trace already in it.",
    },
    Tool {
        id: BrandSlug::Loom,
        slug: "loom",
        press: "tool-loom",
        kind: "Video",
        summary: "Recordings play on the task, next to the comment that asked for them.",
    },
    Tool {
        id: BrandSlug::Dropbox,
        slug: "dropbox",
        press: "tool-dropbox",
        kind: "Files",
        summary: "Shared folders show their latest files on the task.",
    },
];

pub fn tool_of(id: ToolId) -> Option<&'static Tool> {
    TOOLS.iter().find(|tool| tool.id == id)
}

/// The tool's name, as its brand gives it.
pub fn name_of(tool: &Tool) -> &'static str {
    let brand = tool.id.brand();
    brand.title
}
