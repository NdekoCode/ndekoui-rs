use leptos::prelude::*;
use ndekoui_leptos::cn;

use crate::components::lib::brand_logos::BrandSlug;
use crate::mcp::client_mark::app_tile_of;
use crate::mcp::content::{ClientMark, OTHER_CLIENT_ID, SERVER_COMMAND, client_path_of};
use crate::site::copy_button::CopyButton;
use crate::site::tray_style::{TRAY, TRAY_CELL};

const SETUP_COMMAND: &str = "ndekoui mcp init --client";

struct Client {
    name: &'static str,
    id: &'static str,
    guide_id: &'static str,
    mark: ClientMark,
}

const CLIENTS: [Client; 4] = [
    Client {
        name: "Claude Code",
        id: "claude",
        guide_id: "claude-code",
        mark: ClientMark::Brand(BrandSlug::ClaudeCode),
    },
    Client {
        name: "Codex",
        id: "codex",
        guide_id: "codex",
        mark: ClientMark::Brand(BrandSlug::Codex),
    },
    Client {
        name: "Cursor",
        id: "cursor",
        guide_id: "cursor",
        mark: ClientMark::Brand(BrandSlug::Cursor),
    },
    Client {
        name: "VS Code",
        id: "vscode",
        guide_id: "vs-code",
        mark: ClientMark::Neutral,
    },
];

#[component]
fn CommandLine(#[prop(into)] command: String, label: &'static str) -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.05] flex max-w-full items-center gap-1 rounded-lg py-1 ps-3 pe-1">
            <code class="min-w-0 flex-1 truncate font-mono text-[13px]">{command.clone()}</code>
            <CopyButton value=command label=label />
        </div>
    }
}

fn client_cell_of(client: &'static Client) -> impl IntoView {
    let command = format!("{SETUP_COMMAND} {}", client.id);
    let guide_path = client_path_of(client.guide_id);
    view! {
        <li class=cn(&[TRAY_CELL, "flex min-h-36 flex-col justify-between gap-8 p-5"])>
            {app_tile_of(client.mark)}
            <div class="flex flex-col gap-2">
                <a href=guide_path class="focus-visible:ring-ring/25 w-fit rounded-sm text-sm font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]">
                    {client.name}
                </a>
                <CommandLine command=command label="Copy the setup command" />
            </div>
        </li>
    }
}

#[component]
pub fn EditorGrid() -> impl IntoView {
    let other_path = client_path_of(OTHER_CLIENT_ID);
    let cells = CLIENTS.iter().map(client_cell_of);
    view! {
        <ul class=cn(&[TRAY, "grid grid-cols-1 gap-1.5 sm:grid-cols-2 lg:grid-cols-4"])>
            {cells.collect_view()}
            <li class=cn(&[TRAY_CELL, "col-span-full flex flex-wrap items-center justify-between gap-4 px-5 py-4"])>
                <p class="text-muted-foreground text-sm text-pretty">
                    "Using an app that is not listed? Have it start the server with this command, or "
                    <a href=other_path class="text-foreground focus-visible:ring-ring/25 rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px]">
                        "see the setup"
                    </a> "."
                </p>
                <CommandLine command=SERVER_COMMAND label="Copy the server command" />
            </li>
        </ul>
    }
}
