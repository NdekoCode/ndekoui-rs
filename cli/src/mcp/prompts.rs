//! The two requests the server ships ready to use, as ndekoui's hosted
//! server words them, with the commands of the Rust registry.

use rmcp::model::{PromptMessage, Role};
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;

use super::check_length;

const MAX_REQUEST_LENGTH: usize = 500;

const BUILD_PAGE_STEPS: &str = "\
1. Call get_design_guidelines once and follow its rules for everything you write around the installed pieces.
2. Call list_categories, then search_items for each section the page needs. Prefer a block or a template over assembling components by hand.
3. Read each candidate with get_item, to pick the one that fits.
4. Install everything in one command from get_install_command. If the project does not have the theme yet, run cargo ndekoui init first.
5. Compose the page from the installed files. Replace the sample data with this project's data, keep the installed files as they are, and keep loading, empty and error states.
6. List what you installed and what you wrote yourself.";

const REBUILD_SCREEN_STEPS: &str = "\
1. Read the screen and list its parts: layout, controls, lists, overlays, feedback.
2. Call get_design_guidelines, then search_items for each part to find the matching primitive, component or block.
3. Install the matches with the command from get_install_command.
4. Swap each hand-made part for its ndekoui piece. Keep the data, the handlers and the behaviour of the screen; change only how it is drawn.
5. Remove the styles the swap made unused, and list every part you replaced and every part you kept.";

#[derive(Deserialize, JsonSchema)]
pub struct BuildPageArguments {
    /// What the page is for, such as "pricing page for a time tracker" or "settings for a team workspace"
    #[schemars(length(min = 1, max = MAX_REQUEST_LENGTH))]
    page: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct RebuildScreenArguments {
    /// The screen to rebuild: a file path or a short description
    #[schemars(length(min = 1, max = MAX_REQUEST_LENGTH))]
    screen: String,
}

pub fn build_page(arguments: &BuildPageArguments) -> Result<Vec<PromptMessage>, String> {
    let page = &arguments.page;
    check_length("page", page, 1, MAX_REQUEST_LENGTH)?;
    let text = format!("Build this page with ndekoui: {page}.\n\n{BUILD_PAGE_STEPS}");
    Ok(user_message(text))
}

pub fn rebuild_screen(arguments: &RebuildScreenArguments) -> Result<Vec<PromptMessage>, String> {
    let screen = &arguments.screen;
    check_length("screen", screen, 1, MAX_REQUEST_LENGTH)?;
    let text = format!("Rebuild this screen with ndekoui: {screen}.\n\n{REBUILD_SCREEN_STEPS}");
    Ok(user_message(text))
}

fn user_message(text: String) -> Vec<PromptMessage> {
    let message = PromptMessage::new_text(Role::User, text);
    vec![message]
}
