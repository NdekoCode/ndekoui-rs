use gpui::Role;
use ndekoui_gpui::dnd::use_draggable;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    CubicBezier, LayoutSlide, PresenceMotion, SpringOptions, Target, Transition, TravelGroup,
    use_position_travel, use_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::{Card, LaneId};
use super::session::{column_of, lane_name_of, person_of};

fn card_surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_lg)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn card_grip_look() -> Look {
    Look::new()
        .cursor_grab()
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.cursor_grabbing())
}

fn empty_seat_look() -> Look {
    Look::new()
        .border_color(theme().foreground.opacity(0.25))
        .size_5()
        .flex_shrink_0()
        .rounded_full()
        .border_1()
        .border_dashed()
}

pub const OPACITY_DEFAULT: Transition =
    Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const POSITION_DEFAULT: Transition = Transition::Spring(SpringOptions::physical(500.0, 25.0, 1.0));

const ARRIVAL: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        opacity_transition: Some(OPACITY_DEFAULT),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    transition: POSITION_DEFAULT,
    delay: 0.0,
    exit_transition: POSITION_DEFAULT,
    exit_delay: 0.0,
};

const ARRIVAL_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    ..ARRIVAL
};

const LIFT: Transition = Transition::spring(0.25, 0.0);

const AT_REST: Target = Target {
    scale: Some(1.0),
    ..Target::NONE
};

const LIFTED: PresenceMotion = PresenceMotion {
    initial: AT_REST,
    animate: Target {
        scale: Some(1.02),
        ..Target::NONE
    },
    exit: AT_REST,
    transition: LIFT,
    delay: 0.0,
    exit_transition: LIFT,
    exit_delay: 0.0,
};

const STILL: PresenceMotion = PresenceMotion {
    animate: AT_REST,
    transition: Transition::Instant,
    exit_transition: Transition::Instant,
    ..LIFTED
};

#[derive(Clone, Copy, PartialEq)]
pub struct CardMotion {
    pub group: TravelGroup,
    pub slide: LayoutSlide,
    pub travel: Transition,
}

fn first_name_of(name: &str) -> &str {
    let mut words = name.split(' ');
    words.next().unwrap_or_default()
}

fn card_label_of(card: &Card) -> String {
    let column = column_of(card.column).name;
    let holder = lane_name_of(card.assignee);
    format!("{} {}, {holder}, in {column}", card.number, card.title)
}

fn arrival_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ARRIVAL_FADE;
    }
    ARRIVAL
}

fn lift_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return STILL;
    }
    LIFTED
}

fn dragging_look_of(is_dragging: bool) -> Look {
    if is_dragging {
        return Look::new().opacity(0.4);
    }
    Look::new()
}

#[track_caller]
fn use_shown_after_mount(window: &mut Window, cx: &mut App, enters: bool) -> bool {
    let is_shown = use_signal(window, cx, move || !enters);
    use_effect(window, cx, {
        let is_shown = is_shown.clone();
        move || is_shown.set(true)
    });
    is_shown()
}

pub struct LaneMark {
    key: Key,
    lane: LaneId,
}

component!(LaneMark);
ndekoui_gpui::default_new!(LaneMark);

#[allow(dead_code)]
impl LaneMark {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            lane: None,
        }
    }

    pub fn lane(mut self, lane: LaneId) -> Self {
        self.lane = lane;
        self
    }
}

impl RenderOnce for LaneMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { lane, .. } = self;

        let Some(person) = person_of(lane) else {
            return div()
                .look(empty_seat_look())
                .data("aria-hidden", true)
                .into_any_element();
        };
        Avatar::new()
            .look(Look::new().size_5())
            .seed(person.name)
            .into_any_element()
    }
}

struct CardBody {
    key: Key,
    card: Card,
}

component!(CardBody);

impl CardBody {
    #[track_caller]
    pub fn new(card: Card) -> Self {
        Self {
            key: Key::here(),
            card,
        }
    }
}

impl RenderOnce for CardBody {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card, .. } = self;

        let holder = lane_name_of(card.assignee);
        let first_name = first_name_of(holder);
        div()
            .look(Look::new().flex().flex_col().gap_2().p_2p5())
            .child(
                div()
                    .look(
                        Look::new()
                            .line_clamp(2)
                            .text_size(px(13.0))
                            .line_height(relative(1.375))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(card.title.clone()),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_family(MONO)
                                    .text_size(px(11.0))
                                    .tabular(),
                            )
                            .child(card.number.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .ml_auto()
                                    .flex()
                                    .min_w_0()
                                    .items_center()
                                    .gap_1p5(),
                            )
                            .child(LaneMark::new().lane(card.assignee))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(first_name.to_string()),
                            ),
                    ),
            )
    }
}

pub struct TaskCard {
    key: Key,
    card: Card,
    is_fresh: bool,
    motion: CardMotion,
}

component!(TaskCard);

#[allow(dead_code)]
impl TaskCard {
    #[track_caller]
    pub fn new(card: Card, motion: CardMotion) -> Self {
        Self {
            key: Key::here(),
            card,
            is_fresh: false,
            motion,
        }
    }

    pub fn is_fresh(mut self, is_fresh: bool) -> Self {
        self.is_fresh = is_fresh;
        self
    }
}

impl RenderOnce for TaskCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            card,
            is_fresh,
            motion,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let draggable = use_draggable(window, cx, card.id.clone());
        let layout_id = format!("{}:{}", card.id, card.drops);
        let group = motion.group.part(&layout_id);
        let moved = use_position_travel(window, cx, group, motion.travel);
        let arrival = arrival_of(should_reduce_motion());
        let is_shown = use_shown_after_mount(window, cx, is_fresh);
        let presence = use_presence(window, cx, is_shown, arrival);
        let label = card_label_of(&card);
        let is_dragging = draggable.is_dragging();
        let dragging_look = dragging_look_of(is_dragging);
        let look = cn([card_surface_look(), card_grip_look(), dragging_look]);
        div()
            .look(presence.look())
            .child(
                html::tag()
                    .look(look)
                    .role(Role::Button)
                    .tabindex(0)
                    .aria_disabled(false)
                    .aria_pressed(draggable.aria_pressed())
                    .aria_label(label)
                    .child(CardBody::new(card))
                    .carried(draggable.handle())
                    .carried(draggable),
            )
            .carried(moved)
            .carried(presence)
    }
}

pub struct OverlayCard {
    key: Key,
    card: Card,
}

component!(OverlayCard);

#[allow(dead_code)]
impl OverlayCard {
    #[track_caller]
    pub fn new(card: Card) -> Self {
        Self {
            key: Key::here(),
            card,
        }
    }
}

impl RenderOnce for OverlayCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { card, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let lift = lift_of(should_reduce_motion());
        let is_lifted = use_shown_after_mount(window, cx, true);
        let presence = use_presence(window, cx, is_lifted, lift);
        div()
            .look(cn([
                presence.look(),
                Look::new()
                    .surface_raised()
                    .cursor_grabbing()
                    .rounded(theme().radius_lg),
            ]))
            .child(CardBody::new(card))
            .carried(presence)
    }
}
