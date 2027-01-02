use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_gpui::prelude::*;

use crate::components::lib::demonstration::pressed_quiet_of;

use super::data::{DIRECTIONS, Direction, DirectionId};
use super::direction_art::DirectionArt;

pub fn art_style_look() -> Look {
    Look::new().rounded(px(10.0))
}

pub const ART_TRAVEL: Transition = Transition::tween(0.45, CubicBezier::new(0.4, 0.0, 0.1, 1.0));

fn tile_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_2()
        .text_left()
        .transition(
            Moves::COLORS | Moves::OPACITY | Moves::MOVE,
            200,
            Curve::OutStrong,
        )
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn tone_of(is_picked: bool, is_stepped_back: bool) -> Look {
    if is_picked {
        return Look::new().bg(theme().foreground.opacity(0.08));
    }
    if is_stepped_back {
        return Look::new()
            .bg(theme().foreground.opacity(0.03))
            .opacity(0.6)
            .scale(0.97)
            .hover(|look| look.opacity(1.0));
    }
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
}

fn flag_of(is_on: bool) -> &'static str {
    if is_on {
        return "true";
    }
    "false"
}

struct TileArt {
    key: Key,
    direction: &'static Direction,
    group: TravelGroup,
}

component!(TileArt);

impl TileArt {
    #[track_caller]
    pub fn new(direction: &'static Direction, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            direction,
            group,
        }
    }
}

impl RenderOnce for TileArt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            direction, group, ..
        } = self;

        let part = group.part(direction.id.key());
        let travel = use_travel(window, cx, part, ART_TRAVEL);
        div()
            .look(cn([
                art_style_look(),
                Look::new().block().overflow_hidden(),
            ]))
            .child(DirectionArt::new(direction))
            .carried(travel)
    }
}

struct DirectionTile {
    key: Key,
    direction: &'static Direction,
    is_picked: bool,
    is_stepped_back: bool,
    is_pressed: bool,
    group: TravelGroup,
    on_pick: EventHandler<DirectionId>,
}

component!(DirectionTile);

impl DirectionTile {
    #[track_caller]
    pub fn new(direction: &'static Direction, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            direction,
            is_picked: false,
            is_stepped_back: false,
            is_pressed: false,
            group,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn is_picked(mut self, is_picked: bool) -> Self {
        self.is_picked = is_picked;
        self
    }

    pub fn is_stepped_back(mut self, is_stepped_back: bool) -> Self {
        self.is_stepped_back = is_stepped_back;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(DirectionId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for DirectionTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            direction,
            is_picked,
            is_stepped_back,
            is_pressed,
            group,
            on_pick,
            ..
        } = self;

        let id = direction.id;
        let tone = tone_of(is_picked, is_stepped_back);
        let press = pressed_quiet_of(is_pressed);
        let looks = cn([tile_look(), tone, press]);
        html::button()
            .look(looks)
            .data("direction-tile", true)
            .aria_pressed(flag_of(is_picked) == "true")
            .on_click(move |_| on_pick.call(id))
            .child(
                div()
                    .look(Look::new().block().overflow_hidden().rounded(px(10.0)))
                    .when(!is_picked, |parent| {
                        parent.child(TileArt::new(direction, group))
                    })
                    .when(is_picked, |parent| {
                        parent.child(
                            div().look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.06))
                                    .block()
                                    .aspect_ratio(4.0 / 3.0)
                                    .w_full(),
                            ),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .px_1()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(direction.name),
            )
    }
}

pub struct DirectionTiles {
    key: Key,
    picked_id: Option<DirectionId>,
    pressed: Option<&'static str>,
    group: TravelGroup,
    on_pick: EventHandler<DirectionId>,
}

component!(DirectionTiles);

#[allow(dead_code)]
impl DirectionTiles {
    #[track_caller]
    pub fn new(group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            picked_id: None,
            pressed: None,
            group,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn picked_id(mut self, picked_id: Option<DirectionId>) -> Self {
        self.picked_id = picked_id;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(DirectionId) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for DirectionTiles {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            picked_id,
            pressed,
            group,
            on_pick,
            ..
        } = self;

        let has_picked = picked_id.is_some();
        div()
            .look(Look::new().grid().grid_cols(2).gap_3())
            .role(Role::List)
            .aria_label("Visual directions")
            .children(DIRECTIONS.iter().map(|direction| {
                div().id(direction.name).child(
                    DirectionTile::new(direction, group)
                        .is_picked(picked_id == Some(direction.id))
                        .is_stepped_back(has_picked && picked_id != Some(direction.id))
                        .is_pressed(pressed == Some(direction.id.press()))
                        .on_pick({
                            let on_pick = on_pick.clone();
                            move |event| on_pick.call(event)
                        }),
                )
            }))
    }
}
