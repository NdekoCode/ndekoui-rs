//! Four features of an issue tracker, each opening into its details.

use leptos::prelude::*;
use ndekoui_leptos::icons::{
    BellIcon, CalendarCheckIcon, ChartLineIcon, FilterIcon, GitMergeIcon, HistoryIcon, Icon,
    InboxIcon, LayersIcon, UsersIcon,
};

use crate::components::core::linear_modal::{
    LinearModal, LinearModalFeature, LinearModalImage, LinearModalPoint,
};

fn point_of(title: &str, description: &str, icon: Icon) -> LinearModalPoint {
    LinearModalPoint {
        title: title.to_string(),
        description: description.to_string(),
        icon: Some(icon),
    }
}

fn features() -> Vec<LinearModalFeature> {
    vec![
        LinearModalFeature {
            id: "cycles".to_string(),
            title: "Cycles".to_string(),
            summary: "Two-week rhythms that close on time".to_string(),
            description: "A cycle collects the work your team commits to for the next two weeks. What is not finished rolls into the next one, so nothing is lost and the board starts clean.".to_string(),
            image: LinearModalImage {
                src: "/images/scenes/scene-01.svg".to_string(),
                alt: "Flat illustration of indigo hills under a yellow sun".to_string(),
            },
            points: vec![
                point_of("Automatic roll-over", "Unfinished issues move to the next cycle at midnight", HistoryIcon),
                point_of("Cooldown weeks", "Leave a gap between cycles for fixes and planning", CalendarCheckIcon),
            ],
        },
        LinearModalFeature {
            id: "triage".to_string(),
            title: "Triage".to_string(),
            summary: "One inbox for every new report".to_string(),
            description: "Bug reports, requests from support and ideas from the team land in one queue. Someone on rotation accepts, merges or declines each one before it reaches a cycle.".to_string(),
            image: LinearModalImage {
                src: "/images/scenes/scene-03.svg".to_string(),
                alt: "Flat illustration of warm hills under a coral sun".to_string(),
            },
            points: vec![
                point_of("Shared queue", "Reports from every channel arrive in the same list", InboxIcon),
                point_of("Duplicate merging", "Fold a report into an existing issue and keep its votes", GitMergeIcon),
                point_of("Rotation", "A weekly owner, with a reminder the day before", BellIcon),
            ],
        },
        LinearModalFeature {
            id: "roadmaps".to_string(),
            title: "Roadmaps".to_string(),
            summary: "Projects on one timeline".to_string(),
            description: "Line up projects by quarter and see which ones share people. Dragging a project changes its dates everywhere it appears.".to_string(),
            image: LinearModalImage {
                src: "/images/scenes/scene-05.svg".to_string(),
                alt: "Flat illustration of pink hills under a soft sun".to_string(),
            },
            points: vec![
                point_of("Shared people", "Spot two projects that count on the same designer", UsersIcon),
                point_of("Grouped by initiative", "Fold projects under the goal they serve", LayersIcon),
            ],
        },
        LinearModalFeature {
            id: "insights".to_string(),
            title: "Insights".to_string(),
            summary: "Charts built from your own issues".to_string(),
            description: "Ask how long bugs stay open or how much of each cycle goes to unplanned work. Every chart can be filtered and saved to a team page.".to_string(),
            image: LinearModalImage {
                src: "/images/scenes/scene-08.svg".to_string(),
                alt: "Flat illustration of blue hills under a yellow sun".to_string(),
            },
            points: vec![
                point_of("Cycle time", "From started to done, by team and by label", ChartLineIcon),
                point_of("Saved filters", "Keep a view and share it with a link", FilterIcon),
            ],
        },
    ]
}

#[component]
pub fn LinearModalFeatures() -> impl IntoView {
    view! {
        <div class="bg-foreground/[0.035] w-full max-w-2xl rounded-2xl p-3 sm:p-4">
            <LinearModal features=features() />
        </div>
    }
}
