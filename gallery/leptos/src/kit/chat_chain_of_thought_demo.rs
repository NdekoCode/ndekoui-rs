//! The demo of `chat-chain-of-thought`, as `app/kit/_demos/chat-demos.tsx`
//! draws it in ndekoui.

use leptos::prelude::*;
use ndekoui_leptos::icons::{FileTextIcon, PencilIcon, SearchIcon};

use crate::components::ui::chat_chain_of_thought::{
    ChainOfThought, ChainOfThoughtContent, ChainOfThoughtItem, ChainOfThoughtStep,
    ChainOfThoughtTrigger,
};

/// Three steps of reading the docs, the first one open.
#[component]
pub fn ChainOfThoughtDemo() -> impl IntoView {
    view! {
        <ChainOfThought class="w-full max-w-xs">
            <ChainOfThoughtStep default_open=true>
                <ChainOfThoughtTrigger left_icon=|| view! { <SearchIcon /> }>
                    "Searched the changelog"
                </ChainOfThoughtTrigger>
                <ChainOfThoughtContent>
                    <ChainOfThoughtItem>"Found the 2.4 entry, from March 18"</ChainOfThoughtItem>
                    <ChainOfThoughtItem>"Three changes touch the public API"</ChainOfThoughtItem>
                </ChainOfThoughtContent>
            </ChainOfThoughtStep>
            <ChainOfThoughtStep>
                <ChainOfThoughtTrigger left_icon=|| view! { <FileTextIcon /> }>
                    "Read the API reference"
                </ChainOfThoughtTrigger>
                <ChainOfThoughtContent>
                    <ChainOfThoughtItem>
                        "Pagination still documents the page parameter"
                    </ChainOfThoughtItem>
                </ChainOfThoughtContent>
            </ChainOfThoughtStep>
            <ChainOfThoughtStep>
                <ChainOfThoughtTrigger left_icon=|| view! { <PencilIcon /> }>
                    "Drafted the edits"
                </ChainOfThoughtTrigger>
                <ChainOfThoughtContent>
                    <ChainOfThoughtItem>"Two suggestions are ready to review"</ChainOfThoughtItem>
                </ChainOfThoughtContent>
            </ChainOfThoughtStep>
        </ChainOfThought>
    }
}

/// Draws the demo on its tile and its full page.
pub fn render() -> AnyView {
    view! { <ChainOfThoughtDemo /> }.into_any()
}
