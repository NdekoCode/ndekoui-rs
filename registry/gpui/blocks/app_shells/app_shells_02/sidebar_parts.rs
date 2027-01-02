use ndekoui_gpui::css::css_color;
use ndekoui_gpui::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_gpui::position::Side;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

use super::data::{Entity, NavItem, PageId, Person};

fn nav_row_look() -> Look {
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

pub const MORPH_SPRING: Transition = Transition::spring(0.3, 0.0);

fn count_dot_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .ring(px(2.0), theme().sidebar)
        .absolute()
        .top_neg_0p5()
        .right_neg_0p5()
        .size_1p5()
        .rounded_full()
}

fn tile_xs_look() -> Look {
    Look::new().size_4().rounded(px(4.0))
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    INDICATOR_TRAVEL
}

fn label_look_of(is_collapsed: bool) -> Look {
    if is_collapsed {
        return Look::new()
            .relative()
            .min_w_0()
            .flex_1()
            .truncate()
            .sr_only();
    }
    Look::new().relative().min_w_0().flex_1().truncate()
}

fn aria_current_of(is_active: bool) -> Option<&'static str> {
    if is_active {
        return Some("page");
    }
    None
}

struct ActiveRowIndicator {
    key: Key,
    group: TravelGroup,
}

component!(ActiveRowIndicator);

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
            .look(cn([
                Look::new().rounded(px(6.0)),
                Look::new()
                    .bg(theme().foreground.opacity(0.07))
                    .absolute()
                    .inset_0(),
            ]))
            .data("aria-hidden", true)
            .carried(indicator)
    }
}

pub struct EntityTile {
    key: Key,
    entity: &'static Entity,
}

component!(EntityTile);

#[allow(dead_code)]
impl EntityTile {
    #[track_caller]
    pub fn new(entity: &'static Entity) -> Self {
        Self {
            key: Key::here(),
            entity,
        }
    }
}

impl RenderOnce for EntityTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entity, .. } = self;

        MeshTile::new()
            .look(tile_xs_look())
            .seed(entity.name)
            .color(css_color(entity.color))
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

pub struct NavRow {
    key: Key,
    item: &'static NavItem,
    is_active: bool,
    is_collapsed: bool,
    indicator: TravelGroup,
    count: usize,
    on_select: EventHandler<PageId>,
}

component!(NavRow);

#[allow(dead_code)]
impl NavRow {
    #[track_caller]
    pub fn new(item: &'static NavItem, indicator: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            item,
            is_active: false,
            is_collapsed: false,
            indicator,
            count: 0,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_collapsed(mut self, is_collapsed: bool) -> Self {
        self.is_collapsed = is_collapsed;
        self
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(PageId) + 'static) -> Self {
        self.on_select = Callback::new(on_select);
        self
    }
}

impl RenderOnce for NavRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            item,
            is_active,
            is_collapsed,
            indicator,
            count,
            on_select,
            ..
        } = self;

        let has_count = count > 0;
        let shows_count = has_count && !is_collapsed;
        let shows_count_dot = has_count && is_collapsed;
        let count_value = count as f64;
        let label_look = label_look_of(is_collapsed);
        div().child(
            Tooltip::new()
                .disabled(!is_collapsed)
                .child(
                    TooltipTrigger::new()
                        .look(nav_row_look())
                        .plain(true)
                        .when_some(aria_current_of(is_active), |parent, text| {
                            parent.aria_current(text)
                        })
                        .on_click({
                            let item = item;
                            move |_| on_select.call(item.id)
                        })
                        .when(is_active, |parent| {
                            parent.child(ActiveRowIndicator::new(indicator))
                        })
                        .child(
                            div()
                                .look(Look::new().relative().flex())
                                .child((item.icon).draw().into_any_element())
                                .when(shows_count_dot, |parent| {
                                    parent.child(div().look(count_dot_look()))
                                }),
                        )
                        .child(
                            div()
                                .look(label_look)
                                .child(item.label)
                                .when(shows_count_dot, |parent| {
                                    parent.child(div().child(format!(", {count}")))
                                }),
                        )
                        .when(shows_count, |parent| {
                            parent.child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .font_weight(FontWeight::NORMAL),
                                    )
                                    .value(count_value),
                            )
                        }),
                )
                .child(
                    TooltipContent::new()
                        .look(Look::new().flex().items_center().gap_2())
                        .side(Side::Right)
                        .child(item.label)
                        .when(has_count, |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).tabular(),
                                    )
                                    .child(count.to_string()),
                            )
                        }),
                ),
        )
    }
}
