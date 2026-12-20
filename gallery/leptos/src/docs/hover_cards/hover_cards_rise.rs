//! Two projects whose due dates rise over their pictures.

use leptos::prelude::*;
use ndekoui_leptos::icons::CalendarIcon;

use crate::components::core::hover_cards::{HoverEffect, HoverEffectCard, HoverEffectCardImage};

struct Project {
    title: &'static str,
    description: &'static str,
    open_tasks: u32,
    due: &'static str,
    image_src: &'static str,
    image_alt: &'static str,
}

const PROJECTS: [Project; 2] = [
    Project {
        title: "Harbour app redesign",
        description: "Design team",
        open_tasks: 14,
        due: "Due 18 Nov",
        image_src: "/images/scenes/scene-01.svg",
        image_alt: "Flat illustration of indigo hills under a yellow sun",
    },
    Project {
        title: "Billing migration",
        description: "Platform team",
        open_tasks: 1,
        due: "Due 2 Dec",
        image_src: "/images/scenes/scene-07.svg",
        image_alt: "Flat illustration of dark hills under the moon at night",
    },
];

fn open_tasks_label(count: u32) -> String {
    if count == 1 {
        return "1 open task".to_string();
    }
    format!("{count} open tasks")
}

#[component]
pub fn HoverCardsRise() -> impl IntoView {
    let cards = PROJECTS.map(|project| {
        let image = HoverEffectCardImage {
            src: project.image_src.to_string(),
            alt: project.image_alt.to_string(),
        };
        let meta = move || {
            view! {
                <span class="text-foreground font-medium tabular-nums">
                    {open_tasks_label(project.open_tasks)}
                </span>
                <span class="text-muted-foreground ms-auto flex items-center gap-1">
                    <CalendarIcon class="size-3.5" />
                    {project.due}
                </span>
            }
        };
        view! {
            <HoverEffectCard
                effect=HoverEffect::Rise
                href="#"
                title=project.title
                description=project.description
                image=image
                meta=meta
            />
        }
    });

    view! { <div class="grid w-full max-w-xl gap-4 sm:grid-cols-2">{cards}</div> }
}
