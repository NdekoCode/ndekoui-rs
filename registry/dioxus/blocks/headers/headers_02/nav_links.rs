use dioxus::prelude::*;
use ndekoui_dioxus::motion::{
    EASE_IN_OUT, PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel,
    use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn is_drawn_in(drawn: Option<&'static str>, id: &'static str) -> bool {
    drawn == Some(id)
}

/// The soft highlight behind the hovered link. It travels from where the
/// last one stood while the highlight still shows; once it has faded out,
/// a new round starts and the next one fades in where it is drawn. Its
/// look and its mark come from the presence the links share.
#[component]
fn Highlight(
    group: TravelGroup,
    round: u32,
    transition: Transition,
    style: String,
    presence_mark: Option<String>,
    on_mounted: EventHandler<MountedEvent>,
) -> Element {
    let round_key = round.to_string();
    let round_group = group.part(&round_key);
    let travel = use_travel(round_group, transition);
    rsx! {
        span {
            "aria-hidden": "true",
            class: HIGHLIGHT,
            style,
            "data-ndekoui-presence": presence_mark,
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event: MountedEvent| {
                on_mounted.call(event.clone());
                travel.on_mounted(event);
            },
        }
    }
}

/// The links of the bar on wide screens: a soft highlight follows the
/// pointer or the keyboard from link to link, and the current page's link
/// keeps the strong ink.
#[component]
pub fn NavLinks(
    links: &'static [NavLink],
    current_id: &'static str,
    on_navigate: EventHandler<&'static str>,
) -> Element {
    let mut hovered = use_signal(|| None::<&'static str>);
    // The link that draws the highlight: the hovered one, and the last one
    // while the highlight fades out.
    let mut drawn = use_signal(|| None::<&'static str>);
    let mut round = use_signal(|| 0_u32);
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let is_hovering = hovered().is_some();
    let presence = use_presence(is_hovering, highlight_motion_of(is_still));
    let layout_transition = layout_transition_of(is_still);
    let group = use_travel_group();
    let mut highlight = move |id: &'static str| {
        let is_shown = presence.is_mounted();
        if !is_shown {
            round += 1;
        }
        drawn.set(Some(id));
        hovered.set(Some(id));
    };
    let is_shown = presence.is_mounted();
    let drawn_id = drawn();
    let current_round = round();
    rsx! {
        nav { "aria-label": "Main", class: "hidden md:block",
            ul {
                class: "flex items-center",
                onpointerleave: move |_| hovered.set(None),
                for link in links.iter() {
                    li { key: "{link.id}",
                        a {
                            href: link.href,
                            "aria-current": current_attribute_of(current_id == link.id),
                            onpointerenter: move |_| highlight(link.id),
                            onfocus: move |_| highlight(link.id),
                            onblur: move |_| hovered.set(None),
                            onclick: move |_| on_navigate.call(link.id),
                            class: LINK,
                            if is_shown && is_drawn_in(drawn_id, link.id) {
                                Highlight {
                                    group,
                                    round: current_round,
                                    transition: layout_transition,
                                    style: presence.style(),
                                    presence_mark: presence.mark(),
                                    on_mounted: move |event| presence.on_mounted(event),
                                }
                            }
                            span { class: "relative", "{link.label}" }
                        }
                    }
                }
            }
        }
    }
}
