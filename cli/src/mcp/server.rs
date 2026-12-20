//! The server as an MCP client sees it: its name, its instructions, its
//! tools and its prompts, with the titles and descriptions of ndekoui's hosted server where
//! they apply to Rust.

use std::sync::Arc;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolResult, ContentBlock, Implementation, PromptMessage, ServerCapabilities, ServerConfig,
};
use rmcp::{
    ErrorData, ServerHandler, prompt, prompt_handler, prompt_router, tool, tool_handler,
    tool_router,
};
use tokio::task;

use super::Sources;
use super::categories::{self, CategoriesArguments};
use super::guidelines::{self, GuidelinesArguments};
use super::install::{self, InstallArguments};
use super::item::{self, ItemArguments};
use super::list::{self, ListArguments};
use super::prompts::{self, BuildPageArguments, RebuildScreenArguments};
use super::search::{self, SearchArguments};
use super::theme::{self, ThemeArguments};

/// The hosted server is `ndeko-ui`; this one serves the Rust registry.
pub const NAME: &str = "ndeko-ui-rs";
const TITLE: &str = "ndekoui for Rust";
const INSTRUCTIONS: &str = concat!(
    "ndekoui for Rust brings ndekoui, an open-source component library on Tailwind CSS 4, to Leptos and Dioxus. Its pieces share one theme and install with cargo ndekoui.\n",
    "Find pieces with search_items, or browse with list_categories and list_items. Before writing UI around them, read get_design_guidelines once. Read one with get_item, then install with the command from get_install_command. Each tool reads the framework of the project the server runs in, unless the call names one.\n",
    "The server is read-only: it returns data and commands, and never changes a project.",
);

#[derive(Clone)]
pub struct Server {
    sources: Arc<Sources>,
}

#[tool_router]
impl Server {
    pub fn new(sources: Sources) -> Self {
        let sources = Arc::new(sources);
        Self { sources }
    }

    #[tool(
        title = "Search items",
        description = "Search the ndekoui registry by words, ranked like the search on ui.ndekocode.dev: titles first, then names, groups and descriptions. Use it before list_items when you know what you need (\"pricing\", \"date range\", \"kanban\"). Filter by kind: primitive, component, block, template, motion or lib.",
        annotations(
            title = "Search items",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn search_items(
        &self,
        Parameters(arguments): Parameters<SearchArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let sources = Arc::clone(&self.sources);
        let work = move || search::answer(&sources, &arguments);
        answer_off_thread(work).await
    }

    #[tool(
        title = "List items",
        description = "List ndekoui registry items of one kind. Kinds: primitive (building blocks such as button or dialog), component (ready compositions such as accordion-01), block (product sections such as heroes-01), template (whole pages), motion (animation components) and lib (theme, utilities, icons, sample images, hooks). Narrow with category: a category or group slug such as accordion, heroes or application, or a component family such as forms or overlays. Paged with offset and limit.",
        annotations(
            title = "List items",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_items(
        &self,
        Parameters(arguments): Parameters<ListArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let sources = Arc::clone(&self.sources);
        let work = move || list::answer(&sources, &arguments);
        answer_off_thread(work).await
    }

    #[tool(
        title = "Get item",
        description = "Get one ndekoui item by name: the full source of its files, its crate dependencies, the registry items it pulls in, the cargo ndekoui command that installs it and its page on ui.ndekocode.dev. Large templates return the source of their first files and list the rest; pass file with a path from that list to read one file.",
        annotations(
            title = "Get item",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_item(
        &self,
        Parameters(arguments): Parameters<ItemArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let sources = Arc::clone(&self.sources);
        let work = move || item::answer(&sources, &arguments);
        answer_off_thread(work).await
    }

    #[tool(
        title = "Get install command",
        description = "Build the cargo ndekoui command that installs one or more ndekoui items into the project, with the theme and the other items they need. Run it inside the project.",
        annotations(
            title = "Get install command",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_install_command(
        &self,
        Parameters(arguments): Parameters<InstallArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let sources = Arc::clone(&self.sources);
        let work = move || install::answer(&sources, &arguments);
        answer_off_thread(work).await
    }

    #[tool(
        title = "Get theme",
        description = "Summarise the theme item every ndekoui piece depends on: the colour tokens with their light and dark values, the radius and easing tokens, and the utilities it adds (hairlines, chip-3d, keycap-3d, gem-plate, surface-raised, surface-brand). Read it before changing colours or writing new styles.",
        annotations(
            title = "Get theme",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_theme(
        &self,
        Parameters(arguments): Parameters<ThemeArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let sources = Arc::clone(&self.sources);
        let work = move || theme::answer(&sources, &arguments);
        answer_off_thread(work).await
    }

    #[tool(
        title = "Get design guidelines",
        description = "The rules for writing UI that looks and moves like ndekoui: surfaces and hairlines, radius, colour, type, how to compose the primitives in Rust, the motion signatures and their timing, and what to avoid. Call it once before writing UI. Pass section with a number or a title (\"7\", \"motion\") to read one section of the design system in full, or \"all\" for the whole document.",
        annotations(
            title = "Get design guidelines",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn get_design_guidelines(
        &self,
        Parameters(arguments): Parameters<GuidelinesArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let work = move || guidelines::answer(&arguments);
        answer_off_thread(work).await
    }

    #[tool(
        title = "List categories",
        description = "The map of the ndekoui catalogue with counts: primitive groups, component families and their categories, block groups, template groups, motion groups and library items. Use the slugs it returns as the category of list_items.",
        annotations(
            title = "List categories",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn list_categories(
        &self,
        Parameters(arguments): Parameters<CategoriesArguments>,
    ) -> Result<CallToolResult, ErrorData> {
        let sources = Arc::clone(&self.sources);
        let work = move || categories::answer(&sources, &arguments);
        answer_off_thread(work).await
    }
}

#[prompt_router]
impl Server {
    #[prompt(
        title = "Build a page with ndekoui",
        description = "Plans and builds a page from ndekoui blocks and components, following the design guidelines."
    )]
    async fn build_page(
        &self,
        Parameters(arguments): Parameters<BuildPageArguments>,
    ) -> Result<Vec<PromptMessage>, ErrorData> {
        prompts::build_page(&arguments).map_err(refused_request)
    }

    #[prompt(
        title = "Rebuild a screen with ndekoui",
        description = "Replaces the hand-made parts of an existing screen with the matching ndekoui pieces, keeping its data and behaviour."
    )]
    async fn rebuild_screen(
        &self,
        Parameters(arguments): Parameters<RebuildScreenArguments>,
    ) -> Result<Vec<PromptMessage>, ErrorData> {
        prompts::rebuild_screen(&arguments).map_err(refused_request)
    }
}

#[tool_handler]
#[prompt_handler]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let builder = ServerCapabilities::builder();
        let with_tools = builder.enable_tools();
        let with_prompts = with_tools.enable_prompts();
        let capabilities = with_prompts.build();
        let version = env!("CARGO_PKG_VERSION");
        let identity = Implementation::new(NAME, version);
        let titled = identity.with_title(TITLE);
        let config = ServerConfig::new(capabilities);
        let named = config.with_server_info(titled);
        named.with_instructions(INSTRUCTIONS)
    }
}

/// Runs a tool's work on a thread that may block, since reading the registry
/// can wait on the network. A refusal reaches the model as the tool's answer,
/// as the hosted server sends it.
async fn answer_off_thread<F>(work: F) -> Result<CallToolResult, ErrorData>
where
    F: FnOnce() -> Result<CallToolResult, String> + Send + 'static,
{
    let running = task::spawn_blocking(work);
    let outcome = running
        .await
        .map_err(|error| ErrorData::internal_error(error.to_string(), None))?;
    let answer = outcome.unwrap_or_else(refusal);
    Ok(answer)
}

fn refused_request(message: String) -> ErrorData {
    ErrorData::invalid_params(message, None)
}

fn refusal(message: String) -> CallToolResult {
    let block = ContentBlock::text(message);
    CallToolResult::error(vec![block])
}
