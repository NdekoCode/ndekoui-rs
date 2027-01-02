mod client_choice;
mod client_guide;
pub mod client_mark;
#[path = "../../shared/mcp.rs"]
pub mod content;
mod editor_chip;
mod reference;
mod snippet_block;

use leptos::prelude::*;

use self::client_choice::{show_client, show_requested_client};
use self::client_guide::ClientGuide;
use self::client_mark::{app_tile_of, client_mark_of};
use self::content::{
    CLIENTS, Client, SERVER_ADDRESS, SERVER_COMMAND, SETUP_SECTION_ID, client_tab_id_of,
    featured_clients,
};
use self::editor_chip::EditorChip;
use self::reference::{ExamplesSection, McpFaq, ToolsSection, ValuePoints};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};
use crate::home::reveal::provide_reveal_watch;
use crate::home::section_heading::SectionHeading;
use crate::site::copy_field::CopyField;
use crate::site::page_heading::PageHeading;
use crate::site::tray_style::{TRAY, TRAY_CELL, TRAY_CELL_LINK};
use ndekoui_leptos::icons::ArrowRightIcon;
use ndekoui_leptos::{Orientation, cn, use_prefers_reduced_motion};

const PAGE_TITLE: &str = "MCP server for Leptos, Dioxus and GPUI components - ndekoui";

const HERO_CELLS: &str = "grid grid-cols-2 gap-1.5 lg:grid-cols-4";

const CLIENT_CELL: &str =
    "flex h-full min-h-36 w-full flex-col justify-between gap-8 p-5 text-start";

const SERVER_CELL: &str =
    "col-span-full flex flex-col justify-between gap-3 px-5 py-4 lg:col-span-2";

#[component]
fn ClientCells(chosen: RwSignal<String>) -> impl IntoView {
    let reduces_motion = use_prefers_reduced_motion();
    let cell_of = move |client: &'static Client| {
        let show = move |_| show_client(chosen, client.id, reduces_motion.get_untracked());
        let label = format!("Add to {}", client.name);
        view! {
            <li>
                <button
                    type="button"
                    on:click=show
                    class=cn(&[TRAY_CELL, TRAY_CELL_LINK, CLIENT_CELL])
                >
                    {app_tile_of(client.mark)}
                    <span class="flex items-center gap-1 text-sm font-medium">
                        {label}
                        <ArrowRightIcon class="size-3.5 transition-transform duration-150 group-hover:translate-x-0.5 max-sm:hidden" />
                    </span>
                </button>
            </li>
        }
    };
    let featured = featured_clients();
    featured.into_iter().map(cell_of).collect_view()
}

#[component]
fn ServerCell(
    lead: &'static str,
    text: &'static str,
    value: &'static str,
    copy_label: &'static str,
) -> impl IntoView {
    view! {
        <li class=cn(&[TRAY_CELL, SERVER_CELL])>
            <p class="text-muted-foreground text-sm text-pretty">
                <span class="text-foreground font-medium">{lead}</span>
                " "
                {text}
            </p>
            <CopyField value label=copy_label />
        </li>
    }
}

#[component]
fn McpHero(chosen: RwSignal<String>) -> impl IntoView {
    view! {
        <section class="flex flex-col gap-10">
            <PageHeading
                title="Connect ndekoui through MCP to"
                title_chip=|| view! { <EditorChip /> }
                lead="Give your coding agent the whole catalogue."
                description="It searches the primitives, components, blocks and templates, reads their source, installs them with one command and writes the code around them by the rules of the design system."
            />
            <ul class=cn(&[TRAY, HERO_CELLS])>
                <ClientCells chosen />
                <ServerCell
                    lead="Using an app that is not listed?"
                    text="Have it start this command as a local server, with no sign-in."
                    value=SERVER_COMMAND
                    copy_label="Copy the server command"
                />
                <ServerCell
                    lead="Or connect it to this address,"
                    text="with nothing to install."
                    value=SERVER_ADDRESS
                    copy_label="Copy the server address"
                />
            </ul>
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
            class=cn(
                &[
                    TRAY,
                    "gap-1.5 data-[orientation=vertical]:flex-col lg:items-start lg:data-[orientation=vertical]:flex-row",
                ],
            )
        >
            <TabsList
                variant=TabsListVariant::Segmented
                attr:aria-label="MCP clients"
                class="grid w-full grid-cols-2 bg-transparent sm:grid-cols-3 lg:flex lg:w-52 lg:shrink-0 lg:flex-col lg:items-stretch"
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
        <div class="flex flex-col gap-24 pb-16">
            <McpHero chosen />
            <section
                id=SETUP_SECTION_ID
                aria-labelledby="setup-title"
                class="flex scroll-mt-24 flex-col gap-10"
            >
                <SectionHeading
                    id="setup-title"
                    title="Add the server to your client"
                    lead="Every client starts the same command."
                    description="Only the file that names it changes, and each tab links the client's own documentation."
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
