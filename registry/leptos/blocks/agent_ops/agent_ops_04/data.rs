use crate::components::lib::brand_logos::BrandSlug;

pub const AGENT_NAME: &str = "Support agent";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Remote,
    Local,
}

impl Transport {
    /// The value its segment carries.
    pub fn value(self) -> &'static str {
        match self {
            Transport::Remote => "remote",
            Transport::Local => "local",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Transport::Remote => "Remote",
            Transport::Local => "Local",
        }
    }
}

/// The transport a segment's value names.
pub fn transport_of(value: &str) -> Transport {
    if value == Transport::Local.value() {
        return Transport::Local;
    }
    Transport::Remote
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
}

impl Access {
    pub fn word(self) -> &'static str {
        match self {
            Access::Read => "Read",
            Access::Write => "Write",
        }
    }

    pub fn color(self) -> &'static str {
        match self {
            Access::Read => "var(--muted-foreground)",
            Access::Write => "var(--warning)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tool {
    pub name: &'static str,
    pub summary: &'static str,
    pub access: Access,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Server {
    pub id: String,
    pub name: String,
    pub transport: Transport,
    /// The mark of a known product. A server of your own gets a picture
    /// drawn from its name.
    pub brand: Option<BrandSlug>,
    /// Shown for a server of your own: its address or the command that
    /// starts it.
    pub address: Option<String>,
    pub tools: &'static [Tool],
}

const fn tool(name: &'static str, summary: &'static str, access: Access) -> Tool {
    Tool {
        name,
        summary,
        access,
    }
}

static GITHUB_TOOLS: [Tool; 6] = [
    tool(
        "search_code",
        "Find code across the repositories",
        Access::Read,
    ),
    tool(
        "get_pull_request",
        "Read a pull request and its checks",
        Access::Read,
    ),
    tool("list_issues", "List open issues by label", Access::Read),
    tool(
        "create_issue",
        "Open an issue in a repository",
        Access::Write,
    ),
    tool(
        "comment_on_issue",
        "Reply in an issue thread",
        Access::Write,
    ),
    tool(
        "merge_pull_request",
        "Merge a pull request into its base",
        Access::Write,
    ),
];

static LINEAR_TOOLS: [Tool; 4] = [
    tool("list_issues", "List the issues of a team", Access::Read),
    tool("get_issue", "Read one issue", Access::Read),
    tool("create_issue", "Create an issue for a team", Access::Write),
    tool(
        "update_issue",
        "Change the state or the owner of an issue",
        Access::Write,
    ),
];

static NOTION_TOOLS: [Tool; 4] = [
    tool("search", "Search the workspace", Access::Read),
    tool("get_page", "Read a page", Access::Read),
    tool("create_page", "Create a page under a parent", Access::Write),
    tool(
        "append_to_page",
        "Add blocks at the end of a page",
        Access::Write,
    ),
];

static ORDERS_TOOLS: [Tool; 3] = [
    tool(
        "describe_table",
        "Read the columns of a table",
        Access::Read,
    ),
    tool("run_query", "Run a read-only query", Access::Read),
    tool(
        "update_order",
        "Change the state of one order",
        Access::Write,
    ),
];

fn known(
    id: &str,
    name: &str,
    transport: Transport,
    brand: BrandSlug,
    tools: &'static [Tool],
) -> Server {
    Server {
        id: id.to_string(),
        name: name.to_string(),
        transport,
        brand: Some(brand),
        address: None,
        tools,
    }
}

/// Tool lists written for this demo: what a server really offers comes
/// from the server.
pub fn servers() -> Vec<Server> {
    let orders = Server {
        address: Some(String::from("node ./mcp/orders-db.js")),
        ..known(
            "orders",
            "Orders database",
            Transport::Local,
            BrandSlug::PostgreSql,
            &ORDERS_TOOLS,
        )
    };
    vec![
        known(
            "github",
            "GitHub",
            Transport::Remote,
            BrandSlug::GitHub,
            &GITHUB_TOOLS,
        ),
        known(
            "linear",
            "Linear",
            Transport::Remote,
            BrandSlug::Linear,
            &LINEAR_TOOLS,
        ),
        known(
            "notion",
            "Notion",
            Transport::Remote,
            BrandSlug::Notion,
            &NOTION_TOOLS,
        ),
        orders,
    ]
}

pub const ADDED_SERVER_ID: &str = "added";

/// What the test connection finds on the server the dialog adds.
pub static FOUND_TOOLS: [Tool; 6] = [
    tool("search_docs", "Search the help center", Access::Read),
    tool("get_article", "Read one article", Access::Read),
    tool(
        "list_collections",
        "List the collections of articles",
        Access::Read,
    ),
    tool(
        "suggest_edit",
        "Propose a change to an article",
        Access::Write,
    ),
    tool("create_draft", "Start a draft article", Access::Write),
    tool("publish_article", "Publish a draft", Access::Write),
];

pub const DEMO_NAME: &str = "Docs search";

pub const DEMO_ADDRESS_FIRST: &str = "https://mcp.example.dev";

pub const DEMO_ADDRESS: &str = "https://mcp.example.dev/mcp";
