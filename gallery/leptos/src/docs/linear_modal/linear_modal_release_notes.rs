//! Two release notes, each opening into its full text.

use leptos::prelude::*;

use crate::components::core::linear_modal::{LinearModal, LinearModalFeature, LinearModalImage};

fn releases() -> Vec<LinearModalFeature> {
    vec![
        LinearModalFeature {
            id: "release-4-2".to_string(),
            title: "Offline drafts".to_string(),
            summary: "Version 4.2, 28 October".to_string(),
            description: "Issues you write on a train or a plane are kept on your device and sent when the connection comes back. A small mark on the issue shows it is still waiting.".to_string(),
            image: LinearModalImage {
                src: "/images/scenes/scene-07.svg".to_string(),
                alt: "Flat illustration of dark hills under the moon at night".to_string(),
            },
            points: Vec::new(),
        },
        LinearModalFeature {
            id: "release-4-1".to_string(),
            title: "Faster search".to_string(),
            summary: "Version 4.1, 9 October".to_string(),
            description: "Search now starts with the issues you opened last and narrows as you type, even in the largest workspaces.".to_string(),
            image: LinearModalImage {
                src: "/images/scenes/scene-04.svg".to_string(),
                alt: "Flat illustration of grey blue hills under a pale sun".to_string(),
            },
            points: Vec::new(),
        },
    ]
}

#[component]
pub fn LinearModalReleaseNotes() -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.035] w-full max-w-sm rounded-2xl p-3">
            <LinearModal
                features=releases()
                close_label="Close release note"
                class="sm:grid-cols-1"
            />
        </div>
    }
}
