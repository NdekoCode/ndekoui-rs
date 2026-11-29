//! The demo of `chat-steps`, as `app/kit/_demos/chat-demos.tsx` draws it
//! in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::SearchIcon;

use crate::components::ui::chat_steps::{Steps, StepsContent, StepsItem, StepsTrigger};

/// The three sources the assistant searched, open.
#[component]
pub fn StepsDemo() -> impl IntoView {
    view! {
        <Steps class="w-full max-w-xs">
            <StepsTrigger left_icon=|| view! { <SearchIcon /> }>"Searched 3 sources"</StepsTrigger>
            <StepsContent>
                <StepsItem>"The API reference, pagination section"</StepsItem>
                <StepsItem>"The 2.4 entry of the changelog"</StepsItem>
                <StepsItem>"An issue about cursor pagination"</StepsItem>
            </StepsContent>
        </Steps>
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> AnyView {
    view! { <StepsDemo /> }.into_any()
}
