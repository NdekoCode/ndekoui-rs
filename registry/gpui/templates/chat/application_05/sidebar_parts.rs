use ndekoui_gpui::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::Person;

pub fn nav_row_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .h_7()
        .w_full()
        .min_w_0()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().foreground)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .svg_look(|look| look.pointer_events_none().relative().flex_shrink_0())
        .svg_default(|look| look.size_4().text_color(theme().muted_foreground))
}

const INDICATOR_TRAVEL: Transition =
    Transition::tween(0.25, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const INSTANT: Transition = Transition::Instant;

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    INDICATOR_TRAVEL
}

pub fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

pub struct ActiveRowIndicator {
    key: Key,
    group: TravelGroup,
}

component!(ActiveRowIndicator);

#[allow(dead_code)]
impl ActiveRowIndicator {
    #[track_caller]
    pub fn new(group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            group,
        }
    }
}

impl RenderOnce for ActiveRowIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { group, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = travel_of(should_reduce_motion());
        let indicator = use_travel(window, cx, group, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.07))
                    .absolute()
                    .inset_0()
                    .rounded(theme().radius_md),
            )
            .data("aria-hidden", true)
            .carried(indicator)
    }
}

pub struct PersonAvatar {
    key: Key,
    person: &'static Person,
    look: Look,
}

component!(PersonAvatar);

#[allow(dead_code)]
impl PersonAvatar {
    #[track_caller]
    pub fn new(person: &'static Person) -> Self {
        Self {
            key: Key::here(),
            person,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, look, .. } = self;

        Avatar::new().look(look).seed(person.name)
    }
}
