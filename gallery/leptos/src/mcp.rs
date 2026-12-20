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

use leptos::prelude::*;

use self::client_choice::{show_client, show_requested_client};
use self::client_guide::ClientGuide;
use self::client_mark::client_mark_of;
use self::content::{CLIENTS, Client, SERVER_COMMAND, SETUP_SECTION_ID, client_tab_id_of};
use self::reference::{ExamplesSection, McpFaq, ToolsSection, ValuePoints};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::home::reveal::provide_reveal_watch;
use crate::home::section_heading::SectionHeading;
use crate::site::copy_field::CopyField;
use ndekoui_leptos::{Orientation, use_prefers_reduced_motion};

const PAGE_TITLE: &str = "MCP server for Leptos and Dioxus components - ndekoui";

/// The buttons that pick a client and bring its steps into view.
#[component]
fn HeroActions(chosen: RwSignal<String>) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let button_of = move |client: &'static Client| {
        let show = move |_| show_client(chosen, client.id, reduces_motion.get_untracked());
        let label = format!("Add to {}", client.name);
        view! {
            <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=show>
                {client_mark_of(client.mark)}
                {label}
            </Button>
        }
    };
    let featured = CLIENTS.iter().filter(|client| client.is_featured);
    let buttons = featured.map(button_of).collect_view();
    view! { <div class="flex flex-wrap gap-2">{buttons}</div> }
}

#[component]
fn McpHero(chosen: RwSignal<String>) -> impl IntoView {
    view! {
        <section class="grid gap-8 md:grid-cols-2 md:items-start">
            <div class="flex flex-col gap-3">
                <p class="text-primary-ink text-xs font-medium">"MCP server"</p>
                <h1 class="text-3xl font-semibold text-balance sm:text-4xl">
                    "Connect Claude Code, Cursor and Codex to ndekoui with MCP"
                </h1>
            </div>
            <div class="flex flex-col gap-5">
                <p class="text-muted-foreground max-w-md text-sm text-pretty">
                    "Give your coding agent the whole catalogue. It searches the primitives, components, blocks and templates, reads their source, installs them with cargo ndekoui and writes the code around them by the rules of the design system."
                </p>
                <HeroActions chosen />
                <div class="flex flex-col gap-2">
                    <p class="text-sm font-medium">"Using an app that is not listed?"</p>
                    <div class="max-w-sm">
                        <CopyField value=SERVER_COMMAND label="Copy the server command" />
                    </div>
                    <p class="text-muted-foreground text-xs">
                        "Have it start this command as a local server, with no sign-in."
                    </p>
                </div>
            </div>
        </section>
    }
}

fn client_tab_of(client: &'static Client) -> impl IntoView {
    let id = client_tab_id_of(client.id);
    view! {
        <TabsTab id=id value=client.id class="justify-start">
            {client_mark_of(client.mark)}
            {client.name}
        </TabsTab>
    }
}

fn client_panel_of(client: &'static Client) -> impl IntoView {
    view! {
        <TabsPanel value=client.id>
            <ClientGuide client />
        </TabsPanel>
    }
}

/// The client list on one side and the steps of the chosen client on the
/// other; the steps resize in place.
#[component]
fn SetupTabs(chosen: RwSignal<String>) -> impl IntoView {
    let select_client = move |value: String| chosen.set(value);
    let tabs = || CLIENTS.iter().map(client_tab_of).collect_view();
    let panels = || CLIENTS.iter().map(client_panel_of).collect_view();
    view! {
        <Tabs
            value=chosen
            on_value_change=select_client
            orientation=Orientation::Vertical
            class="gap-6 data-[orientation=vertical]:flex-col lg:items-start lg:data-[orientation=vertical]:flex-row"
        >
            <TabsList
                variant=TabsListVariant::Segmented
                attr:aria-label="MCP clients"
                class="grid w-full grid-cols-2 sm:grid-cols-3 lg:flex lg:w-52 lg:shrink-0 lg:flex-col lg:items-stretch"
            >
                {tabs()}
            </TabsList>
            <AnimatedSize class="w-full min-w-0 lg:flex-1">{panels()}</AnimatedSize>
        </Tabs>
    }
}

#[component]
pub fn McpPage() -> impl IntoView {
    document().set_title(PAGE_TITLE);
    provide_reveal_watch();
    let first_client = CLIENTS[0].id.to_string();
    let chosen = RwSignal::new(first_client);
    show_requested_client(chosen);
    view! {
        <div class="flex flex-col gap-24 pt-4 pb-16 md:pt-8">
            <McpHero chosen />
            <section
                id=SETUP_SECTION_ID
                aria-labelledby="setup-title"
                class="flex scroll-mt-20 flex-col gap-8"
            >
                <SectionHeading
                    id="setup-title"
                    eyebrow="Setup"
                    title="Add the server to your client"
                    description="Every client starts the same command. Only the file that names it changes, and each tab links the client's own documentation."
                />
                <SetupTabs chosen />
            </section>
            <ToolsSection />
            <ValuePoints />
            <ExamplesSection />
            <McpFaq />
        </div>
    }
}
