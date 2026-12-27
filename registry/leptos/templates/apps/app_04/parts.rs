use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, HeartIcon, Icon, SmileIcon, ThumbsUpIcon};

use crate::components::ui::avatar::Avatar;

use super::data::PEOPLE;
use super::model::{Place, Presence, Reaction, presence_name_of};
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
pub fn Face(store: Store, person: usize, class: &'static str) -> impl IntoView {
    let presence = Memo::new(move |_| store.with(|chat| chat.presence_of(person)));
    let dot = move || {
        cn(&[
            "ring-background absolute -end-0.5 -bottom-0.5 size-2.5 rounded-full ring-2 transition-colors duration-150",
            presence_tone_of(presence.get()),
        ])
    };
    view! {
        <span class="relative h-fit shrink-0">
            <Avatar seed=PEOPLE[person].name class=class />
            <span class=dot>
                <span class="sr-only">{move || presence_name_of(presence.get())}</span>
            </span>
        </span>
    }
}

#[component]
pub fn TypingNote(store: Store, place: Place) -> impl IntoView {
    let name = Memo::new(move |_| {
        let person = store.with(|chat| chat.is_typing(place));
        person.map(|person| person.name)
    });
    let note = move || {
        let name = name.get()?;
        Some(view! {
            <span class="transition-opacity duration-150 starting:opacity-0">
                {format!("{name} is typing")}
            </span>
        })
    };
    view! {
        <p role="status" class="text-muted-foreground h-5 px-1 text-xs">
            {note}
        </p>
    }
}
