use leptos::prelude::*;
use ndekoui_leptos::motion::{
    BothNodes, EASE_IN_OUT, Presence, PresenceMotion, Target, Transition, TravelGroup,
    use_presence, use_travel, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::data::NavLink;

const HIGHLIGHT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

/// Under reduced motion the highlight jumps between links and only fades.
const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

const LINK: &str = "text-muted-foreground hover:text-foreground aria-[current=page]:text-foreground focus-visible:ring-ring/25 relative inline-flex h-8 items-center rounded-full px-3 text-[13px] font-medium transition-colors outline-none focus-visible:ring-[3px]";

const HIGHLIGHT: &str = "bg-foreground/5 absolute inset-0 rounded-full";

fn layout_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    HIGHLIGHT_TRANSITION
}

fn fade_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return FADE_TRANSITION;
    }
    HIGHLIGHT_TRANSITION
}

fn highlight_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let transition = fade_transition_of(should_reduce_motion);
    PresenceMotion {
        initial: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        animate: Target {
            opacity: Some(1.0),
            ..Target::NONE
        },
        exit: Target {
            opacity: Some(0.0),
            ..Target::NONE
        },
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
}

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

/// The soft highlight behind the hovered link. It travels from where the
/// last one stood while the highlight still shows; once it has faded out,
/// a new round starts and the next one fades in where it is drawn.
#[component]
fn Highlight(
    group: TravelGroup,
    round: u32,
    presence: Presence,
    transition: Signal<Transition>,
) -> impl IntoView {
    let round_key = round.to_string();
    let round_group = group.part(&round_key);
    let travel = use_travel(round_group, transition);
    let nodes = BothNodes(travel.node(), presence.node());
    view! {
        <span
            aria-hidden="true"
            class=HIGHLIGHT
            style=move || presence.style()
            node_ref=nodes
        />
    }
}

/// The links of the bar on wide screens: a soft highlight follows the
/// pointer or the keyboard from link to link, and the current page's link
/// keeps the strong ink.
#[component]
pub fn NavLinks(
    links: &'static [NavLink],
    current_id: Signal<&'static str>,
    #[prop(into)] on_navigate: Callback<&'static str>,
) -> impl IntoView {
    let hovered = RwSignal::new(None::<&'static str>);
    // The link that draws the highlight: the hovered one, and the last one
    // while the highlight fades out.
    let drawn = RwSignal::new(None::<&'static str>);
    let round = RwSignal::new(0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_hovering = Signal::derive(move || hovered.with(Option::is_some));
    let motion = Signal::derive(move || highlight_motion_of(should_reduce_motion.get()));
    let presence = use_presence(is_hovering, motion);
    let layout_transition =
        Signal::derive(move || layout_transition_of(should_reduce_motion.get()));
    let group = use_travel_group();
    let clear_hover = move || hovered.set(None);
    let highlight = move |id: &'static str| {
        let is_shown = presence.is_mounted();
        if !is_shown {
            round.update(|count| *count += 1);
        }
        drawn.set(Some(id));
        hovered.set(Some(id));
    };
    let link_of = move |link: &'static NavLink| {
        let id = link.id;
        let is_current = move || current_id.get() == id;
        let is_drawn_here = move || {
            let is_shown = presence.is_mounted();
            let is_here = drawn.get() == Some(id);
            is_shown && is_here
        };
        view! {
            <li>
                <a
                    href=link.href
                    aria-current=move || current_attribute_of(is_current())
                    on:pointerenter=move |_| highlight(id)
                    on:focus=move |_| highlight(id)
                    on:blur=move |_| clear_hover()
                    on:click=move |_| on_navigate.run(id)
                    class=LINK
                >
                    <Show when=is_drawn_here>
                        <Highlight
                            group=group
                            round=round.get_untracked()
                            presence=presence
                            transition=layout_transition
                        />
                    </Show>
                    <span class="relative">{link.label}</span>
                </a>
            </li>
        }
    };
    let items = links.iter().map(link_of);
    let items = items.collect_view();
    view! {
        <nav aria-label="Main" class="hidden md:block">
            <ul class="flex items-center" on:pointerleave=move |_| clear_hover()>
                {items}
            </ul>
        </nav>
    }
}
