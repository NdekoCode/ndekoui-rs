//! The page that connects an editor to the MCP server, as
//! `app/mcp/connect/page.tsx` lays it out: the clients to pick, the steps of
//! the chosen one, the tools the server gives, examples and questions.

mod client_choice;
mod client_guide;
mod client_mark;
#[path = "../../shared/mcp.rs"]
pub mod content;
mod reference;
mod snippet_block;

use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;

use self::client_choice::{show_client, use_requested_client};
use self::client_guide::client_guide_of;
use self::client_mark::client_mark_of;
use self::content::{CLIENTS, Client, SERVER_COMMAND, SETUP_SECTION_ID, client_tab_id_of};
use self::reference::{ExamplesSection, McpFaq, ToolsSection, ValuePoints};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::home::reveal::use_reveal_watch;
use crate::home::section_heading::SectionHeading;
use crate::site::copy_field::CopyField;

const PAGE_TITLE: &str = "MCP server for Leptos and Dioxus components - ndekoui";

/// The buttons that pick a client and bring its steps into view.
#[component]
fn HeroActions(chosen: Signal<&'static str>) -> Element {
    let featured = CLIENTS.iter().filter(|client| client.is_featured);
    rsx! {
        div { class: "flex flex-wrap gap-2",
            for client in featured {
                Button {
                    key: "{client.id}",
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Lg,
                    onclick: move |_| show_client(chosen, client.id),
                    {client_mark_of(client.mark)}
                    "Add to {client.name}"
                }
            }
        }
    }
}

#[component]
fn McpHero(chosen: Signal<&'static str>) -> Element {
    rsx! {
        section { class: "grid gap-8 md:grid-cols-2 md:items-start",
            div { class: "flex flex-col gap-3",
                p { class: "text-primary-ink text-xs font-medium", "MCP server" }
                h1 { class: "text-3xl font-semibold text-balance sm:text-4xl",
                    "Connect Claude Code, Cursor and Codex to ndekoui with MCP"
                }
            }
            div { class: "flex flex-col gap-5",
                p { class: "text-muted-foreground max-w-md text-sm text-pretty",
                    "Give your coding agent the whole catalogue. It searches the primitives, components, blocks and templates, reads their source, installs them with cargo ndekoui and writes the code around them by the rules of the design system."
                }
                HeroActions { chosen }
                div { class: "flex flex-col gap-2",
                    p { class: "text-sm font-medium", "Using an app that is not listed?" }
                    div { class: "max-w-sm",
                        CopyField { value: SERVER_COMMAND, label: "Copy the server command" }
                    }
                    p { class: "text-muted-foreground text-xs",
                        "Have it start this command as a local server, with no sign-in."
                    }
                }
            }
        }
    }
}

fn client_tab_of(client: &'static Client) -> Element {
    let name = client.name;
    rsx! {
        TabsTab {
            key: "{client.id}",
            id: client_tab_id_of(client.id),
            value: client.id,
            class: "justify-start",
            {client_mark_of(client.mark)}
            "{name}"
        }
    }
}

fn client_panel_of(client: &'static Client) -> Element {
    rsx! {
        TabsPanel { key: "{client.id}", value: client.id,
            {client_guide_of(client)}
        }
    }
}

/// The client list on one side and the steps of the chosen client on the
/// other; the steps resize in place.
#[component]
fn SetupTabs(chosen: Signal<&'static str>) -> Element {
    let mut chosen = chosen;
    let select_client = move |value: String| {
        let picked = CLIENTS.iter().find(|client| client.id == value);
        if let Some(picked) = picked {
            chosen.set(picked.id);
        }
    };
    rsx! {
        Tabs {
            value: chosen(),
            on_value_change: select_client,
            orientation: Orientation::Vertical,
            class: "gap-6 data-[orientation=vertical]:flex-col lg:items-start lg:data-[orientation=vertical]:flex-row",
            TabsList {
                variant: TabsListVariant::Segmented,
                aria_label: "MCP clients",
                class: "grid w-full grid-cols-2 sm:grid-cols-3 lg:flex lg:w-52 lg:shrink-0 lg:flex-col lg:items-stretch",
                {CLIENTS.iter().map(client_tab_of)}
            }
            AnimatedSize { class: "w-full min-w-0 lg:flex-1",
                {CLIENTS.iter().map(client_panel_of)}
            }
        }
    }
}

#[component]
pub fn McpPage() -> Element {
    let chosen = use_signal(|| CLIENTS[0].id);
    use_requested_client(chosen);
    use_reveal_watch();
    rsx! {
        document::Title { "{PAGE_TITLE}" }
        div { class: "flex flex-col gap-24 pt-4 pb-16 md:pt-8",
            McpHero { chosen }
            section {
                id: SETUP_SECTION_ID,
                aria_labelledby: "setup-title",
                class: "flex scroll-mt-20 flex-col gap-8",
                SectionHeading {
                    id: "setup-title",
                    eyebrow: "Setup",
                    title: "Add the server to your client",
                    description: "Every client starts the same command. Only the file that names it changes, and each tab links the client's own documentation.",
                }
                SetupTabs { chosen }
            }
            ToolsSection {}
            ValuePoints {}
            ExamplesSection {}
            McpFaq {}
        }
    }
}
