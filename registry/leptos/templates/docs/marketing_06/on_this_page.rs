use leptos::ev::MouseEvent;
use leptos::prelude::*;
use ndekoui_leptos::motion::{Transition, TravelGroup, use_travel};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::spring_of;
use crate::components::lib::recipes::FOCUS_RING;

use super::heading_id_of;
use super::pages::Section;

const LINK: &str = "text-muted-foreground hover:text-foreground block rounded-sm py-1.5 ps-3 text-[13px] transition-colors duration-150";

const MARKER: &str = "bg-primary absolute inset-y-1.5 -start-px w-0.5 rounded-full";

fn current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("location");
    }
    None
}

fn active_look_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    ""
}

/// The line on the rail, travelling to the heading being read, as a `layoutId` does.
#[component]
fn Marker(travel: TravelGroup, transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() class=MARKER></span> }
}

fn row_of(
    section: &'static Section,
    href: String,
    active_id: Signal<&'static str>,
    on_jump: Callback<&'static str>,
    marker: TravelGroup,
    transition: Signal<Transition>,
) -> impl IntoView {
    let is_active = Signal::derive(move || active_id.get() == section.id);
    let marker_view = move || {
        let is_shown = is_active.get();
        is_shown.then(|| view! { <Marker travel=marker transition=transition /> })
    };
    let classes = move || {
        let active_look = active_look_of(is_active.get());
        cn(&[LINK, active_look, FOCUS_RING])
    };
    let jump = move |event: MouseEvent| {
        event.prevent_default();
        on_jump.run(section.id);
    };
    view! {
        <li class="relative">
            {marker_view}
            <a
                href=href
                aria-current=move || current_of(is_active.get())
                on:click=jump
                class=classes
            >
                {section.title}
            </a>
        </li>
    }
}

/// The headings of the page beside it, a marker on the one being read; a link scrolls to its
/// heading. The marker's group outlives the page, so the marker travels from one page to the next.
#[component]
pub fn OnThisPage(
    sections: &'static [Section],
    #[prop(into)] active_id: Signal<&'static str>,
    base_id: String,
    on_jump: Callback<&'static str>,
    marker: TravelGroup,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let rows = sections.iter().map(|section| {
        let heading_id = heading_id_of(&base_id, section.id);
        let href = format!("#{heading_id}");
        row_of(section, href, active_id, on_jump, marker, transition)
    });
    let rows = rows.collect_view();
    view! {
        <nav aria-label="On this page" class="flex flex-col gap-3">
            <p class="text-muted-foreground text-xs font-medium">"On this page"</p>
            <ol class="hairline-l border-border flex flex-col">{rows}</ol>
        </nav>
    }
}
