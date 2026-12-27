use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, HeartIcon, Icon, SmileIcon, ThumbsUpIcon};

use crate::components::ui::avatar::Avatar;

use super::data::PEOPLE;
use super::model::{Presence, Reaction, presence_name_of};
use super::store::Store;

pub fn reaction_icon_of(reaction: Reaction) -> Icon {
    match reaction {
        Reaction::Like => ThumbsUpIcon,
        Reaction::Love => HeartIcon,
        Reaction::Smile => SmileIcon,
        Reaction::Done => CheckIcon,
    }
}

pub fn presence_tone_of(presence: Presence) -> &'static str {
    match presence {
        Presence::Active => "bg-success",
        Presence::Away => "bg-warning",
        Presence::Busy => "bg-destructive",
        Presence::Offline => "bg-muted-foreground/50",
    }
}

#[component]
pub fn Face(store: Store, person: usize, class: &'static str) -> Element {
    let presence = store.read().presence_of(person);
    rsx! {
        span { class: "relative h-fit shrink-0",
            Avatar { seed: PEOPLE[person].name, class }
            span { class: cn(&["ring-background absolute -end-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 transition-colors duration-150", presence_tone_of(presence)]),
                span { class: "sr-only", {presence_name_of(presence)} }
            }
        }
    }
}

#[component]
pub fn TypingNote(name: Option<&'static str>) -> Element {
    rsx! {
        p { role: "status", class: "text-muted-foreground h-5 px-1 text-xs",
            if let Some(name) = name {
                span { class: "transition-opacity duration-150 starting:opacity-0", "{name} is typing" }
            }
        }
    }
}
