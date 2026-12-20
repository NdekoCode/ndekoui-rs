//! Two guides that a line outlines under the pointer.

use leptos::prelude::*;
use ndekoui_leptos::icons::BookOpenIcon;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard};

struct Guide {
    title: &'static str,
    description: &'static str,
    pages: u32,
}

const GUIDES: [Guide; 2] = [
    Guide {
        title: "Invite your team",
        description: "Send invitations, pick roles and set who can see billing",
        pages: 4,
    },
    Guide {
        title: "Connect a calendar",
        description: "Show meetings beside your tasks and block focus time",
        pages: 1,
    },
];

fn pages_label(count: u32) -> String {
    if count == 1 {
        return "1 page".to_string();
    }
    format!("{count} pages")
}

#[component]
pub fn HoverCardsTrace() -> impl IntoView {
    let cards = GUIDES.map(|guide| {
        let meta = move || {
            view! {
                <BookOpenIcon class="size-3.5" />
                <span class="tabular-nums">{pages_label(guide.pages)}</span>
            }
        };
        view! {
            <HoverEffectCard
                effect=HoverEffect::Trace
                href="#"
                title=guide.title
                description=guide.description
                meta=meta
            />
        }
    });

    view! { <div class="grid w-full max-w-xl gap-4 sm:grid-cols-2">{cards}</div> }
}
