//! One cell per editor `cargo ndekoui mcp init` sets up, each with its app
//! tile and the command that connects it, and the server's own command for
//! the rest, as `app/_home/editor-grid.tsx` lays them out. ndekoui's cells
//! link to its hosted server's install links; this server runs on the
//! reader's machine, so a command takes their place, and the name of the
//! editor leads to its steps.

use leptos::prelude::*;
use ndekoui_leptos::icons::CodeIcon;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};
use crate::mcp::content::{OTHER_CLIENT_ID, SERVER_COMMAND, client_path_of};
use crate::site::copy_button::CopyButton;

const SETUP_COMMAND: &str = "cargo ndekoui mcp init --client";

/// The tile of an editor the registry has no mark for.
const NEUTRAL_TILE: &str = "#27272a";

struct Client {
    name: &'static str,
    /// What `--client` takes.
    id: &'static str,
    /// Its tab on the page of the MCP server.
    guide_id: &'static str,
    mark: Option<BrandSlug>,
}

const CLIENTS: [Client; 4] = [
    Client {
        name: "Claude Code",
        id: "claude",
        guide_id: "claude-code",
        mark: Some(BrandSlug::ClaudeCode),
    },
    Client {
        name: "Codex",
        id: "codex",
        guide_id: "codex",
        mark: Some(BrandSlug::Codex),
    },
    Client {
        name: "Cursor",
        id: "cursor",
        guide_id: "cursor",
        mark: Some(BrandSlug::Cursor),
    },
    Client {
        name: "VS Code",
        id: "vscode",
        guide_id: "vs-code",
        mark: None,
    },
];

fn tile_colour_of(mark: Option<BrandSlug>) -> &'static str {
    let Some(mark) = mark else {
        return NEUTRAL_TILE;
    };
    mark.brand().hex
}

fn mark_view_of(mark: Option<BrandSlug>) -> AnyView {
    let Some(mark) = mark else {
        return view! { <CodeIcon class="size-5 text-white" /> }.into_any();
    };
    view! { <BrandLogo brand=mark class="size-5 text-white dark:text-white" /> }.into_any()
}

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
    let tile_style = format!("--tile:{}", tile_colour_of(client.mark));
    let command = format!("{SETUP_COMMAND} {}", client.id);
    let guide_path = client_path_of(client.guide_id);
    view! {
        <li class="bg-background flex min-h-36 min-w-0 flex-col justify-between gap-8 p-5">
            <span
                style=tile_style
                class="flex size-10 items-center justify-center rounded-[0.7rem] bg-[linear-gradient(to_bottom,color-mix(in_oklab,var(--tile)_80%,white),var(--tile))] text-white shadow-[inset_0_1px_0_rgb(255_255_255/0.22),inset_0_0_0_1px_rgb(255_255_255/0.08),0_1px_2px_rgb(0_0_0/0.3)]"
            >
                {mark_view_of(client.mark)}
            </span>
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
        <div class="hairline-ring ring-border overflow-hidden rounded-2xl">
            <ul class="bg-border grid grid-cols-1 gap-(--hairline) sm:grid-cols-2 lg:grid-cols-4">
                {cells.collect_view()}
                <li class="bg-background col-span-full flex flex-wrap items-center justify-between gap-4 p-5">
                    <p class="text-muted-foreground text-sm text-pretty">
                        "Using an app that is not listed? Have it start the server with this command, or "
                        <a href=other_path class="text-foreground focus-visible:ring-ring/25 rounded-sm underline underline-offset-4 outline-none focus-visible:ring-[3px]">
                            "see the setup"
                        </a> "."
                    </p>
                    <CommandLine command=SERVER_COMMAND label="Copy the server command" />
                </li>
            </ul>
        </div>
    }
}
