mod client_choice;
mod client_guide;
pub mod client_mark;
#[path = "../../shared/mcp.rs"]
pub mod content;
mod editor_chip;
mod reference;
mod snippet_block;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightIcon;
use ndekoui_dioxus::{Orientation, cn};

use self::client_choice::{show_client, use_requested_client};
use self::client_guide::client_guide_of;
use self::client_mark::{app_tile_of, client_mark_of};
use self::content::{
    CLIENTS, Client, SERVER_ADDRESS, SERVER_COMMAND, SETUP_SECTION_ID, client_tab_id_of,
    featured_clients,
};
use self::editor_chip::EditorChip;
use self::reference::{ExamplesSection, McpFaq, ToolsSection, ValuePoints};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::home::reveal::use_reveal_watch;
use crate::home::section_heading::SectionHeading;
use crate::site::copy_field::CopyField;
use crate::site::page_heading::PageHeading;
use crate::site::tray_style::{TRAY, TRAY_CELL, TRAY_CELL_LINK};

const PAGE_TITLE: &str = "MCP server for Leptos, Dioxus and GPUI components - ndekoui";

const HERO_CELLS: &str = "grid grid-cols-2 gap-1.5 lg:grid-cols-4";

const CLIENT_CELL: &str =
    "flex h-full min-h-36 w-full flex-col justify-between gap-8 p-5 text-start";

const SERVER_CELL: &str =
    "col-span-full flex flex-col justify-between gap-3 px-5 py-4 lg:col-span-2";

fn client_cell_of(client: &'static Client, chosen: Signal<&'static str>) -> Element {
    let name = client.name;
    let cell_class = cn(&[TRAY_CELL, TRAY_CELL_LINK, CLIENT_CELL]);
    rsx! {
        li { key: "{client.id}",
            button {
                r#type: "button",
                onclick: move |_| show_client(chosen, client.id),
                class: cell_class,
                {app_tile_of(client.mark)}
                span { class: "flex items-center gap-1 text-sm font-medium",
                    "Add to {name}"
                    ArrowRightIcon { class: "size-3.5 transition-transform duration-150 group-hover:translate-x-0.5 max-sm:hidden" }
                }
            }
        }
    }
}

#[component]
fn ServerCell(
    lead: &'static str,
    text: &'static str,
    value: &'static str,
    copy_label: &'static str,
) -> Element {
    let cell_class = cn(&[TRAY_CELL, SERVER_CELL]);
    rsx! {
        li { class: cell_class,
            p { class: "text-muted-foreground text-sm text-pretty",
                span { class: "text-foreground font-medium", "{lead}" }
                " {text}"
            }
            CopyField { value, label: copy_label }
        }
    }
}

#[component]
fn McpHero(chosen: Signal<&'static str>) -> Element {
    let tray_class = cn(&[TRAY, HERO_CELLS]);
    let featured = featured_clients();
    rsx! {
        section { class: "flex flex-col gap-10",
            PageHeading {
                title: "Connect ndekoui through MCP to",
                title_chip: rsx! {
                    EditorChip {}
                },
                lead: "Give your coding agent the whole catalogue.",
                description: "It searches the primitives, components, blocks and templates, reads their source, installs them with one command and writes the code around them by the rules of the design system.",
            }
            ul { class: tray_class,
                {featured.into_iter().map(|client| client_cell_of(client, chosen))}
                ServerCell {
                    lead: "Using an app that is not listed?",
                    text: "Have it start this command as a local server, with no sign-in.",
                    value: SERVER_COMMAND,
                    copy_label: "Copy the server command",
                }
                ServerCell {
                    lead: "Or connect it to this address,",
                    text: "with nothing to install.",
                    value: SERVER_ADDRESS,
                    copy_label: "Copy the server address",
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

#[component]
fn SetupTabs(chosen: Signal<&'static str>) -> Element {
    let mut chosen = chosen;
    let select_client = move |value: String| {
        let picked = CLIENTS.iter().find(|client| client.id == value);
        if let Some(picked) = picked {
            chosen.set(picked.id);
        }
    };
    let tabs_class = cn(&[
        TRAY,
        "gap-1.5 data-[orientation=vertical]:flex-col lg:items-start lg:data-[orientation=vertical]:flex-row",
    ]);
    rsx! {
        Tabs {
            value: chosen(),
            on_value_change: select_client,
            orientation: Orientation::Vertical,
            class: tabs_class,
            TabsList {
                variant: TabsListVariant::Segmented,
                aria_label: "MCP clients",
                class: "grid w-full grid-cols-2 bg-transparent sm:grid-cols-3 lg:flex lg:w-52 lg:shrink-0 lg:flex-col lg:items-stretch",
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
        div { class: "flex flex-col gap-24 pb-16",
            McpHero { chosen }
            section {
                id: SETUP_SECTION_ID,
                aria_labelledby: "setup-title",
                class: "flex scroll-mt-24 flex-col gap-10",
                SectionHeading {
                    id: "setup-title",
                    title: "Add the server to your client",
                    lead: "Every client starts the same command.",
                    description: "Only the file that names it changes, and each tab links the client's own documentation.",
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
