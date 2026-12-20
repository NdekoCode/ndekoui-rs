//! What the page on the MCP server says, as `app/mcp` words it for
//! ndekoui's hosted server. This server runs on the reader's machine, started
//! by the editor, so the steps, the tools and the answers are its own. Both
//! galleries include this file.
//!
//! Left out: the apps that only reach a server over the network (Claude,
//! ChatGPT, v0 and Lovable) and the route through shadcn's own server.

use crate::components::lib::brand_logos::BrandSlug;

pub const MCP_PAGE_PATH: &str = "/mcp/connect";

/// The part of the page a link to one client opens on.
pub const SETUP_SECTION_ID: &str = "setup";

pub const SERVER_NAME: &str = "ndeko-ui-rs";

pub const SERVER_COMMAND: &str = "cargo ndekoui mcp";

/// The parameter of the address that names a client.
const CLIENT_PARAMETER: &str = "client=";

/// The mark of a client.
#[derive(Clone, Copy, PartialEq)]
pub enum ClientMark {
    /// One the registry has.
    Brand(BrandSlug),
    /// One it does not have: its path, the box around it and its colour.
    Path {
        path: &'static str,
        view_box: &'static str,
        class: &'static str,
    },
    /// The app has no mark here: a neutral icon.
    Neutral,
}

/// Code to paste, with the file or the place it belongs to.
pub struct Snippet {
    pub label: &'static str,
    pub language: &'static str,
    pub code: &'static str,
}

/// The text may hold `inline code` between backticks.
pub struct SetupStep {
    pub text: &'static str,
    pub snippet: Option<Snippet>,
    /// Shows the name, the transport and the command to type into a form.
    pub shows_fields: bool,
}

pub struct Client {
    pub id: &'static str,
    pub name: &'static str,
    pub mark: ClientMark,
    /// Shown as an "Add to" button at the top of the page.
    pub is_featured: bool,
    pub steps: &'static [SetupStep],
    pub note: Option<&'static str>,
    pub source: Option<Source>,
}

/// The client's own documentation.
pub struct Source {
    pub label: &'static str,
    pub url: &'static str,
}

const SQUARE_VIEW_BOX: &str = "0 0 24 24";

// Simple Icons 16.33.0 (CC0 1.0) for the first three, the Kiro ghost cut from
// its LobeHub app icon (LobeHub Icons 1.102.0, MIT). The names and marks stay
// the trademarks of their owners.
const GEMINI_PATH: &str = "M11.04 19.32Q12 21.51 12 24q0-2.49.93-4.68.96-2.19 2.58-3.81t3.81-2.55Q21.51 12 24 12q-2.49 0-4.68-.93a12.3 12.3 0 0 1-3.81-2.58 12.3 12.3 0 0 1-2.58-3.81Q12 2.49 12 0q0 2.49-.96 4.68-.93 2.19-2.55 3.81a12.3 12.3 0 0 1-3.81 2.58Q2.49 12 0 12q2.49 0 4.68.96 2.19.93 3.81 2.55t2.55 3.81";

const OPENCODE_PATH: &str = "M22 24H2V0h20zM17 4.8H7v14.4h10z";

const WARP_PATH: &str = "M12.035 2.723h9.253A2.712 2.712 0 0 1 24 5.435v10.529a2.712 2.712 0 0 1-2.712 2.713H8.047Zm-1.681 2.6L6.766 19.677h5.598l-.399 1.6H2.712A2.712 2.712 0 0 1 0 18.565V8.036a2.712 2.712 0 0 1 2.712-2.712Z";

const KIRO_PATH: &str = "M7.97 16.376c-1.644 3.642 1.86 4.556 4.443 2.424.76 2.39 3.608.607 4.631-1.247 2.251-4.084 1.342-8.249 1.108-9.108-1.6-5.859-9.6-5.869-10.976.03-.323 1.033-.328 2.206-.507 3.423-.09.617-.16 1.009-.393 1.655-.139.373-.323.7-.62 1.257-.458.865-.264 2.53 2.101 1.665l.224-.1h-.01l-.001.001zM12.722 10.985c-.656 0-.755-.785-.755-1.252 0-.423.074-.756.218-.97a.61.61 0 01.537-.283c.229 0 .428.095.567.289.159.218.243.55.243.964 0 .785-.303 1.252-.805 1.252h-.005zm2.703 0c-.656 0-.755-.785-.755-1.252 0-.423.074-.756.219-.97a.61.61 0 01.536-.283c.229 0 .428.095.567.289.159.218.243.55.243.964 0 .785-.303 1.252-.805 1.252h-.005z";

const PROJECT_JSON: &str = r#"{
  "mcpServers": {
    "ndeko-ui-rs": {
      "type": "stdio",
      "command": "cargo",
      "args": ["ndekoui", "mcp"]
    }
  }
}"#;

const SERVERS_JSON: &str = r#"{
  "mcpServers": {
    "ndeko-ui-rs": {
      "command": "cargo",
      "args": ["ndekoui", "mcp"]
    }
  }
}"#;

const CURSOR_JSON: &str = r#"{
  "mcpServers": {
    "ndeko-ui-rs": {
      "type": "stdio",
      "command": "cargo",
      "args": [
        "ndekoui",
        "mcp",
        "--manifest-path",
        "${workspaceFolder}/Cargo.toml"
      ]
    }
  }
}"#;

const CODEX_TOML: &str = r#"[mcp_servers.ndeko-ui-rs]
command = "cargo"
args = ["ndekoui", "mcp"]"#;

const ZED_JSON: &str = r#"{
  "context_servers": {
    "ndeko-ui-rs": {
      "command": "cargo",
      "args": ["ndekoui", "mcp"]
    }
  }
}"#;

const OPENCODE_JSON: &str = r#"{
  "$schema": "https://opencode.ai/config.json",
  "mcp": {
    "ndeko-ui-rs": {
      "type": "local",
      "command": ["cargo", "ndekoui", "mcp"],
      "enabled": true
    }
  }
}"#;

const TERMINAL: &str = "Terminal";

/// For the clients whose servers may start outside the project.
const FOLDER_NOTE: &str = "The server reads the framework from the Cargo.toml of the folder it starts in. When the app starts it somewhere else, add --manifest-path and the path of your Cargo.toml to the arguments.";

const fn command(text: &'static str, code: &'static str) -> SetupStep {
    SetupStep {
        text,
        snippet: Some(Snippet {
            label: TERMINAL,
            language: "bash",
            code,
        }),
        shows_fields: false,
    }
}

const fn setting(
    text: &'static str,
    label: &'static str,
    language: &'static str,
    code: &'static str,
) -> SetupStep {
    SetupStep {
        text,
        snippet: Some(Snippet {
            label,
            language,
            code,
        }),
        shows_fields: false,
    }
}

pub const CLIENTS: &[Client] = &[
    Client {
        id: "claude-code",
        name: "Claude Code",
        mark: ClientMark::Brand(BrandSlug::ClaudeCode),
        is_featured: true,
        steps: &[
            command(
                "Run this in the folder of your project.",
                "cargo ndekoui mcp init --client claude",
            ),
            setting(
                "It writes `.mcp.json` at the root. Commit it to share the server with everyone on the project.",
                ".mcp.json",
                "json",
                PROJECT_JSON,
            ),
        ],
        note: Some(
            "Claude Code asks you to approve the servers of .mcp.json the first time it starts in this folder.",
        ),
        source: Some(Source {
            label: "Claude Code docs",
            url: "https://code.claude.com/docs/en/mcp",
        }),
    },
    Client {
        id: "codex",
        name: "Codex",
        mark: ClientMark::Brand(BrandSlug::Codex),
        is_featured: true,
        steps: &[
            command(
                "Run this in the folder of your project.",
                "cargo ndekoui mcp init --client codex",
            ),
            setting(
                "It writes `.codex/config.toml`, which you can also fill in yourself.",
                ".codex/config.toml",
                "toml",
                CODEX_TOML,
            ),
        ],
        note: Some("Codex reads the servers of .codex/config.toml once you trust this project."),
        source: Some(Source {
            label: "Codex docs",
            url: "https://learn.chatgpt.com/docs/extend/mcp?surface=cli",
        }),
    },
    Client {
        id: "cursor",
        name: "Cursor",
        mark: ClientMark::Brand(BrandSlug::Cursor),
        is_featured: true,
        steps: &[
            command(
                "Run this in the folder of your project.",
                "cargo ndekoui mcp init --client cursor",
            ),
            setting(
                "It writes `.cursor/mcp.json`, where Cursor puts the folder it opens in place of `${workspaceFolder}`.",
                ".cursor/mcp.json",
                "json",
                CURSOR_JSON,
            ),
        ],
        note: None,
        source: Some(Source {
            label: "Cursor docs",
            url: "https://cursor.com/docs/context/mcp",
        }),
    },
    Client {
        id: "vs-code",
        name: "VS Code",
        mark: ClientMark::Neutral,
        is_featured: true,
        steps: &[
            command(
                "Run this in the folder of your project.",
                "cargo ndekoui mcp init --client vscode",
            ),
            setting(
                "It writes `.mcp.json` at the root, which the Copilot agent of VS Code reads.",
                ".mcp.json",
                "json",
                PROJECT_JSON,
            ),
        ],
        note: Some("VS Code starts the servers of .mcp.json once you trust this workspace."),
        source: Some(Source {
            label: "VS Code docs",
            url: "https://code.visualstudio.com/docs/agents/reference/mcp-configuration",
        }),
    },
    Client {
        id: "windsurf",
        name: "Windsurf",
        mark: ClientMark::Brand(BrandSlug::Windsurf),
        is_featured: false,
        steps: &[SetupStep {
            text: "Open the MCP settings and add a custom server with these values.",
            snippet: None,
            shows_fields: true,
        }],
        note: Some(FOLDER_NOTE),
        source: Some(Source {
            label: "Devin Desktop docs",
            url: "https://docs.devin.ai/desktop/cascade/mcp",
        }),
    },
    Client {
        id: "gemini-cli",
        name: "Gemini CLI",
        mark: ClientMark::Path {
            path: GEMINI_PATH,
            view_box: SQUARE_VIEW_BOX,
            class: "text-[#8E75B2]",
        },
        is_featured: false,
        steps: &[setting(
            "Add the server to `.gemini/settings.json` in your project.",
            ".gemini/settings.json",
            "json",
            SERVERS_JSON,
        )],
        note: None,
        source: Some(Source {
            label: "Gemini CLI docs",
            url: "https://geminicli.com/docs/tools/mcp-server/",
        }),
    },
    Client {
        id: "zed",
        name: "Zed",
        mark: ClientMark::Brand(BrandSlug::Zed),
        is_featured: false,
        steps: &[setting(
            "Add the server under `context_servers` in your Zed `settings.json`.",
            "settings.json",
            "json",
            ZED_JSON,
        )],
        note: Some(FOLDER_NOTE),
        source: Some(Source {
            label: "Zed docs",
            url: "https://zed.dev/docs/ai/mcp",
        }),
    },
    Client {
        id: "kiro",
        name: "Kiro",
        mark: ClientMark::Path {
            path: KIRO_PATH,
            view_box: "3.8 3.8 16.4 16.4",
            class: "text-[#9046FF]",
        },
        is_featured: false,
        steps: &[setting(
            "Add the server to `.kiro/settings/mcp.json` in your workspace.",
            ".kiro/settings/mcp.json",
            "json",
            SERVERS_JSON,
        )],
        note: None,
        source: Some(Source {
            label: "Kiro docs",
            url: "https://kiro.dev/docs/mcp/configuration/",
        }),
    },
    Client {
        id: "opencode",
        name: "OpenCode",
        mark: ClientMark::Path {
            path: OPENCODE_PATH,
            view_box: SQUARE_VIEW_BOX,
            class: "",
        },
        is_featured: false,
        steps: &[setting(
            "Add the server to `opencode.json` at the root of the project.",
            "opencode.json",
            "json",
            OPENCODE_JSON,
        )],
        note: None,
        source: Some(Source {
            label: "OpenCode docs",
            url: "https://opencode.ai/docs/mcp-servers/",
        }),
    },
    Client {
        id: "warp",
        name: "Warp",
        mark: ClientMark::Path {
            path: WARP_PATH,
            view_box: SQUARE_VIEW_BOX,
            class: "text-[#01A4FF]",
        },
        is_featured: false,
        steps: &[setting(
            "Open Settings, then Agents, then MCP servers. Choose Add and paste this configuration.",
            "MCP server",
            "json",
            SERVERS_JSON,
        )],
        note: Some(FOLDER_NOTE),
        source: Some(Source {
            label: "Warp docs",
            url: "https://docs.warp.dev/agent-platform/warp-agents/agent-context/mcp",
        }),
    },
    Client {
        id: OTHER_CLIENT_ID,
        name: "Other clients",
        mark: ClientMark::Brand(BrandSlug::Mcp),
        is_featured: false,
        steps: &[
            SetupStep {
                text: "Any client that starts local MCP servers takes these values.",
                snippet: None,
                shows_fields: true,
            },
            setting(
                "Most of them read a JSON file of this shape.",
                "Local server",
                "json",
                SERVERS_JSON,
            ),
        ],
        note: Some(FOLDER_NOTE),
        source: None,
    },
];

pub const OTHER_CLIENT_ID: &str = "other";

/// The client that the parameters of the address name, as in
/// `?client=cursor`, when it is one of the list.
pub fn requested_client_id(query: &str) -> Option<&'static str> {
    let parameters = query.trim_start_matches('?').split('&');
    let mut asked = parameters.filter_map(|parameter| parameter.strip_prefix(CLIENT_PARAMETER));
    let asked = asked.next()?;
    let mut listed = CLIENTS.iter().map(|client| client.id);
    listed.find(|id| *id == asked)
}

/// The address of the page, which opens on the steps of one client.
pub fn client_path_of(client_id: &str) -> String {
    format!("{MCP_PAGE_PATH}?{CLIENT_PARAMETER}{client_id}")
}

pub fn client_tab_id_of(client_id: &str) -> String {
    format!("mcp-client-{client_id}")
}

/// The parts of a sentence, and whether each stood between backticks.
pub fn inline_parts_of(text: &'static str) -> Vec<(bool, &'static str)> {
    let mut parts = Vec::new();
    for (index, part) in text.split('`').enumerate() {
        let is_code = index % 2 == 1;
        parts.push((is_code, part));
    }
    parts
}

pub struct Tool {
    pub name: &'static str,
    pub summary: &'static str,
    pub takes: &'static str,
    pub returns: &'static str,
}

pub const TOOLS: [Tool; 7] = [
    Tool {
        name: "search_items",
        summary: "Finds pieces by what they do, ranked the way the search on this site ranks them.",
        takes: "query, optional kind, limit and framework",
        returns: "name, title, kind, category and description of each match",
    },
    Tool {
        name: "list_items",
        summary: "Walks one shelf of the catalogue, narrowed to a category, a family or a group.",
        takes: "kind, optional category, offset, limit and framework",
        returns: "name, title, kind, category and description, with the total",
    },
    Tool {
        name: "get_item",
        summary: "Returns the source of every file, what it depends on and the command that installs it.",
        takes: "name, optional file and framework",
        returns: "files with source, dependencies, install command",
    },
    Tool {
        name: "get_install_command",
        summary: "Writes the cargo ndekoui command for several pieces at once.",
        takes: "names, optional framework",
        returns: "the command to run inside the project",
    },
    Tool {
        name: "get_theme",
        summary: "Lists the tokens for light and dark, the radius and easing scales and the utilities the theme adds.",
        takes: "optional framework",
        returns: "tokens, Tailwind names, utilities and keyframes",
    },
    Tool {
        name: "get_design_guidelines",
        summary: "Gives the agent the rules of the design system before it writes a line: radius, hairlines, materials, motion.",
        takes: "optional section",
        returns: "the key rules, or one section of the design system",
    },
    Tool {
        name: "list_categories",
        summary: "Draws the map of the catalogue: families, categories and groups, each with its count.",
        takes: "optional framework",
        returns: "every family, category and group with its count",
    },
];

/// A request the server ships ready to use.
pub struct Prompt {
    pub name: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub takes: &'static str,
}

pub const PROMPTS: [Prompt; 2] = [
    Prompt {
        name: "build_page",
        title: "Build a page with ndekoui",
        description: "Plans and builds a page from ndekoui blocks and components, following the design guidelines.",
        takes: "what the page is for",
    },
    Prompt {
        name: "rebuild_screen",
        title: "Rebuild a screen with ndekoui",
        description: "Replaces the hand-made parts of an existing screen with the matching ndekoui pieces, keeping its data and behaviour.",
        takes: "the screen, as a file path or a description",
    },
];

pub const EXAMPLE_PROMPTS: [&str; 5] = [
    "Use ndekoui to build the pricing page of a time tracking app, with a switch between monthly and yearly billing",
    "Find the ndekoui range calendar and put it in the booking step of our checkout",
    "Rebuild our team settings screen with ndekoui blocks and keep the current form logic",
    "Which ndekoui pieces animate a number that changes? Install the one that fits the cart quantity",
    "Read the ndekoui design guidelines, then review this card against them and fix what differs",
];

pub struct Question {
    pub id: &'static str,
    pub question: &'static str,
    pub answer: &'static str,
}

pub const QUESTIONS: [Question; 6] = [
    Question {
        id: "changes",
        question: "Can the server change my project?",
        answer: "No. Every tool reads the registry and answers with names, source and commands. Files change only when your agent runs the cargo ndekoui command it was given, and your client decides whether it asks you first.",
    },
    Question {
        id: "account",
        question: "Do I need an account or an API key?",
        answer: "No. The server runs on your machine and asks for no sign-in.",
    },
    Question {
        id: "framework",
        question: "How does it know whether I use Leptos or Dioxus?",
        answer: "It reads the Cargo.toml of the project it starts in. Every tool that reads the registry also takes the framework, so your agent can ask for the other one.",
    },
    Question {
        id: "fresh",
        question: "Does it know about the newest components?",
        answer: "It reads the same registry as cargo ndekoui add, so an item your agent can search is an item you can install.",
    },
    Question {
        id: "folder",
        question: "Can it read a registry from my disk?",
        answer: "Yes. Pass --registry with the folder to cargo ndekoui mcp init, and the setting it writes starts the server on that folder.",
    },
    Question {
        id: "not-used",
        question: "Why does my agent ignore it?",
        answer: "Name the library in your request, for example \"with ndekoui\", or start from one of the two prompts the server ships. Some clients also need the server switched on in their list of tools.",
    },
];
