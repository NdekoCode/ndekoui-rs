use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    EASE_IN_OUT, PresenceMotion, Target, Transition, TravelGroup, use_presence, use_travel,
    use_travel_group,
};
use ndekoui_gpui::prelude::*;

use super::data::NavLink;
use super::section_link::follow_section;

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

fn is_drawn_in(drawn: Option<&'static str>, id: &'static str) -> bool {
    drawn == Some(id)
}

struct Highlight {
    key: Key,
    probes: Vec<AnyElement>,
    group: TravelGroup,
    round: u32,
    transition: Transition,
    style: Look,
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
            style: Look::new(),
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

    pub fn style(mut self, style: Look) -> Self {
        self.style = style;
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
            style,
            ..
        } = self;

        let round_key = round.to_string();
        let round_group = group.part(&round_key);
        let travel = use_travel(window, cx, round_group, transition);
        html::tag()
            .look(cn([highlight_look(), style]))
            .children(probes)
            .carried(travel)
    }
}

pub struct NavLinks {
    key: Key,
    links: &'static [NavLink],
}

component!(NavLinks);

#[allow(dead_code)]
impl NavLinks {
    #[track_caller]
    pub fn new(links: &'static [NavLink]) -> Self {
        Self {
            key: Key::here(),
            links,
        }
    }
}

impl RenderOnce for NavLinks {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { links, .. } = self;

        let hovered = use_signal(window, cx, || None::<&'static str>);
        let drawn = use_signal(window, cx, || None::<&'static str>);
        let round = use_signal(window, cx, || 0_u32);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_still = should_reduce_motion();
        let is_hovering = hovered().is_some();
        let presence = use_presence(window, cx, is_hovering, highlight_motion_of(is_still));
        let layout_transition = layout_transition_of(is_still);
        let group = use_travel_group(window, cx);
        let highlight = move |id: &'static str| {
            let is_shown = presence.is_mounted();
            if !is_shown {
                *round.write() += 1;
            }
            drawn.set(Some(id));
            hovered.set(Some(id));
        };
        let is_shown = presence.is_mounted();
        let drawn_id = drawn();
        let current_round = round();
        html::tag().role(Role::Navigation).aria_label("Main").child(
            html::tag()
                .look(Look::new().flex().items_center())
                .role(Role::List)
                .on_pointer_leave(move |_| hovered.set(None))
                .children(links.iter().map(|link| {
                    div().id(link.id).child(
                        html::anchor()
                            .look(link_look())
                            .href(link.href)
                            .on_click(move |_| follow_section(link.href))
                            .on_pointer_enter({
                                let highlight = highlight.clone();
                                move |_| highlight(link.id)
                            })
                            .on_focus({
                                let highlight = highlight.clone();
                                move |_| highlight(link.id)
                            })
                            .on_blur(move |_| hovered.set(None))
                            .when(is_shown && is_drawn_in(drawn_id, link.id), |parent| {
                                parent.child(
                                    Highlight::new(group, layout_transition)
                                        .style(presence.look())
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
