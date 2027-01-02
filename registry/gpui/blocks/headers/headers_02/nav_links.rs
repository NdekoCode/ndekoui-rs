use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    EASE_IN_OUT, PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel,
    use_travel_group,
};
use ndekoui_gpui::prelude::*;

use super::data::NavLink;

const HIGHLIGHT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const FADE_TRANSITION: Transition = Transition::tween(0.15, EASE_IN_OUT);

fn link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .h_8()
        .items_center()
        .rounded_full()
        .px_3()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .when_data("aria-current=page", |look| {
            look.text_color(theme().foreground)
        })
}

fn highlight_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.05))
        .absolute()
        .inset_0()
        .rounded_full()
}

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

struct Highlight {
    key: Key,
    probes: Vec<AnyElement>,
    group: TravelGroup,
    round: u32,
    transition: Transition,
    look: Look,
}

component!(Highlight);

impl Highlight {
    #[track_caller]
    pub fn new(group: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            probes: Vec::new(),
            group,
            round: 0,
            transition,
            look: Look::new(),
        }
    }

    /// What measures or watches the element for its caller.
    pub fn probe(mut self, probe: impl IntoElement) -> Self {
        self.probes.push(probe.into_any_element());
        self
    }

    pub fn round(mut self, round: u32) -> Self {
        self.round = round;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Highlight {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            probes,
            group,
            round,
            transition,
            look,
            ..
        } = self;

        let round_key = round.to_string();
        let round_group = group.part(&round_key);
        let travel = use_travel(window, cx, round_group, transition);
        html::tag()
            .look(cn([highlight_look(), look]))
            .data("aria-hidden", true)
            .children(probes)
            .carried(travel)
    }
}

pub struct NavLinks {
    key: Key,
    links: &'static [NavLink],
    current_id: &'static str,
    on_navigate: EventHandler<&'static str>,
}

component!(NavLinks);

#[allow(dead_code)]
impl NavLinks {
    #[track_caller]
    pub fn new(links: &'static [NavLink]) -> Self {
        Self {
            key: Key::here(),
            links,
            current_id: "",
            on_navigate: Callback::new(|_| {}),
        }
    }

    pub fn current_id(mut self, current_id: &'static str) -> Self {
        self.current_id = current_id;
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(&'static str) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }
}

impl RenderOnce for NavLinks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            links,
            current_id,
            on_navigate,
            ..
        } = self;

        let hovered = use_signal(window, cx, || None::<&'static str>);
        let drawn = use_signal(window, cx, || None::<&'static str>);
        let round = use_signal(window, cx, || 0_u32);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_still = should_reduce_motion();
        let is_hovering = hovered().is_some();
        let presence = use_presence(window, cx, is_hovering, highlight_motion_of(is_still));
        let layout_transition = layout_transition_of(is_still);
        let group = use_travel_group(window, cx);
        let highlight = {
            let drawn = drawn.clone();
            let hovered = hovered.clone();
            let presence = presence.clone();
            let round = round.clone();
            move |id: &'static str| {
                let is_shown = presence.is_mounted();
                if !is_shown {
                    *round.write() += 1;
                }
                drawn.set(Some(id));
                hovered.set(Some(id));
            }
        };
        let is_shown = presence.is_mounted();
        let drawn_id = drawn();
        let current_round = round();
        div()
            .look(Look::new().hidden().md(|look| look.block()))
            .role(Role::Navigation)
            .aria_label("Main")
            .child(
                html::tag()
                    .look(Look::new().flex().items_center())
                    .role(Role::List)
                    .on_pointer_leave({
                        let hovered = hovered.clone();
                        move |_| hovered.set(None)
                    })
                    .children(links.iter().map(|link| {
                        div().id(link.id).child(
                            html::anchor()
                                .look(link_look())
                                .href(link.href)
                                .when_some(
                                    current_attribute_of(current_id == link.id),
                                    |parent, text| parent.aria_current(text),
                                )
                                .on_pointer_enter({
                                    let highlight = highlight.clone();
                                    let link = link.clone();
                                    move |_| highlight(link.id)
                                })
                                .on_focus({
                                    let highlight = highlight.clone();
                                    let link = link.clone();
                                    move |_| highlight(link.id)
                                })
                                .on_blur({
                                    let hovered = hovered.clone();
                                    move |_| hovered.set(None)
                                })
                                .on_click({
                                    let link = link.clone();
                                    let on_navigate = on_navigate.clone();
                                    move |_| on_navigate.call(link.id)
                                })
                                .when(is_shown && is_drawn_in(drawn_id, link.id), |parent| {
                                    parent.child(
                                        Highlight::new(group, layout_transition)
                                            .look(presence.look())
                                            .round(current_round)
                                            .probe(presence.probe()),
                                    )
                                })
                                .child(div().look(Look::new().relative()).child(link.label)),
                        )
                    })),
            )
    }
}
