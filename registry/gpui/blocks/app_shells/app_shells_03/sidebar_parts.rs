use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, Transition, TravelGroup, use_travel};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::mesh_tile::MeshTile;

use super::data::{NavItem, PageId, Person};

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

fn tile_xs_look() -> Look {
    Look::new().size_4().rounded(px(4.0))
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    INDICATOR_TRAVEL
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

pub struct EntityTile {
    key: Key,
    name: String,
    color: &'static str,
}

component!(EntityTile);
ndekoui_gpui::default_new!(EntityTile);

#[allow(dead_code)]
impl EntityTile {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: String::new(),
            color: "",
        }
    }

    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    pub fn color(mut self, color: &'static str) -> Self {
        self.color = color;
        self
    }
}

impl RenderOnce for EntityTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, color, .. } = self;

        MeshTile::new()
            .look(tile_xs_look())
            .seed(name)
            .color(css_color(color))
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
            indicator,
            count: 0,
            on_select: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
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
            indicator,
            count,
            on_select,
            ..
        } = self;

        let has_count = count > 0;
        let count_value = count as f64;
        div().child(
            html::button()
                .look(nav_row_look())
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
                .child((item.icon).draw().into_any_element())
                .child(
                    div()
                        .look(Look::new().relative().min_w_0().flex_1().truncate())
                        .child(item.label),
                )
                .when(has_count, |parent| {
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
    }
}
