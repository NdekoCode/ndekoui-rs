pub mod activity_card;
pub mod dashboard_card;
pub mod data;
pub mod motion_parts;
pub mod people;
pub mod working_cards;

use dioxus::prelude::*;

use self::activity_card::ActivityCard;
use self::working_cards::{OpenTasksCard, TeamCard};

/// A weekly dashboard where one card failed to load: that card says so in
/// its own place and offers a retry, while the other cards stay usable.
#[component]
pub fn EmptyStates03() -> Element {
    rsx! {
        div { class: "bg-background text-foreground @container min-h-svh px-4 py-8 sm:px-8 sm:py-10",
            div { class: "mx-auto max-w-4xl",
                h1 { class: "text-sm font-semibold", "This week" }
                p { class: "text-muted-foreground text-xs", "Mossline Web · Nov 2 to Nov 8" }
                div { class: "mt-5 grid gap-4 @3xl:grid-cols-2",
                    OpenTasksCard {}
                    TeamCard {}
                    ActivityCard { class: "@3xl:col-span-2" }
                }
            }
        }
    }
}
