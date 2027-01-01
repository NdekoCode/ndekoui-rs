use gpui::{Bounds, ClickEvent, Pixels, Point, Size};
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::icons::{CheckIcon, Icon, UserRoundPlusIcon};
use ndekoui_gpui::look::parent_radius;
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_moving_value,
    use_row_presence, use_swap,
};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

struct FollowLabel {
    icon: Icon,
    label: &'static str,
}

fn fill_layer_look() -> Look {
    Look::new()
        .text_color(theme().primary_foreground)
        .pointer_events_none()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .px_3p5()
}

fn fill_fades_look() -> Look {
    Look::new().transition(Moves::OPACITY, 150, Curve::Default)
}

fn content_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
}

fn kept_width_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .invisible()
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const GROWS: Transition = Transition::tween(0.3, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const SHRINKS: Transition = Transition::tween(0.15, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// The radius of the whole fill, in lengths of the button.
const FILL_REACH: f64 = 1.5;

const FOLLOWING: FollowLabel = FollowLabel {
    icon: CheckIcon,
    label: "Following",
};

const FOLLOW: FollowLabel = FollowLabel {
    icon: UserRoundPlusIcon,
    label: "Follow",
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn content_of(is_following: bool) -> &'static FollowLabel {
    if is_following {
        return &FOLLOWING;
    }
    &FOLLOW
}

fn fill_motion_of(is_following: bool) -> Transition {
    if is_following {
        return GROWS;
    }
    SHRINKS
}

/// A disc of the main colour, cut by the corners of the button.
fn disc_svg(size: Size<Pixels>, disc: Disc, corner: Pixels) -> String {
    let width = f32::from(size.width);
    let height = f32::from(size.height);
    let corner = f32::from(corner).min(height / 2.0);
    let color = paint::hex(theme().primary);
    let Disc { x, y, radius } = disc;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><clipPath id="button"><rect width="{width}" height="{height}" rx="{corner}"/></clipPath><circle cx="{x}" cy="{y}" r="{radius}" fill="{color}" clip-path="url(#button)"/></svg>"##
    )
}

/// The part of the button the fill covers, from the place of the press.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Disc {
    x: f32,
    y: f32,
    radius: f32,
}

impl Disc {
    fn new(area: Bounds<Pixels>, pressed_at: Option<Point<Pixels>>, share: f64) -> Self {
        let pressed_at = pressed_at.unwrap_or(area.center());
        let place = pressed_at - area.origin;
        let width = f32::from(area.size.width);
        let height = f32::from(area.size.height);
        // What a share of a radius counts for in a box that is not square.
        let length = width.hypot(height) / std::f32::consts::SQRT_2;
        Self {
            x: f32::from(place.x),
            y: f32::from(place.y),
            radius: length * share as f32,
        }
    }

    /// Shows what is under the disc. At the height of one line, its edge is a straight cut.
    fn cut(self, area: Bounds<Pixels>) -> Look {
        let width = f32::from(area.size.width).max(1.0);
        let middle = f32::from(area.size.height) / 2.0;
        let down = middle - self.y;
        let half_squared = self.radius * self.radius - down * down;
        let half = half_squared.max(0.0).sqrt();
        let left = (self.x - half) / width;
        let right = (self.x + half) / width;
        let from_left = left.clamp(0.0, 1.0);
        let from_right = (1.0 - right).clamp(0.0, 1.0);
        Look::new().clip(0.0, from_right, 0.0, from_left)
    }
}

/// Where a pointer pressed. A key presses the middle.
fn press_place_of(event: &ClickEvent) -> Option<Point<Pixels>> {
    match event {
        ClickEvent::Keyboard(_) => None,
        _ => Some(event.position()),
    }
}

struct FollowContent {
    key: Key,
    is_following: bool,
    variants: PresenceMotion,
}

component!(FollowContent);

impl FollowContent {
    #[track_caller]
    pub fn new(variants: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_following: false,
            variants,
        }
    }

    pub fn is_following(mut self, is_following: bool) -> Self {
        self.is_following = is_following;
        self
    }
}

impl RenderOnce for FollowContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_following,
            variants,
            ..
        } = self;

        let swap = use_swap(window, cx, &is_following, |is_following: &bool| {
            *is_following
        });
        let swap_rows = swap.rows();
        div()
            .look(Look::new().grid())
            .child(
                div()
                    .look(kept_width_look())
                    .child(CheckIcon::new())
                    .child("Following"),
            )
            .children(swap_rows.into_iter().map(|row| {
                SwapContent::new(row.presence, variants)
                    .key(row.key.to_string())
                    .is_following(row.item)
            }))
    }
}

struct SwapContent {
    key: Key,
    is_following: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapContent);

impl SwapContent {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_following: false,
            presence,
            motion,
        }
    }

    pub fn is_following(mut self, is_following: bool) -> Self {
        self.is_following = is_following;
        self
    }
}

impl RenderOnce for SwapContent {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_following,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let content = content_of(is_following);
        let glyph = (content.icon).draw().into_any_element();
        div()
            .look(cn([content_look(), presence.look()]))
            .child(glyph)
            .child(content.label)
            .carried(presence)
    }
}

/// The content of the button in the colours of the fill, over the button.
struct FollowFill {
    key: Key,
    is_following: bool,
    pressed_at: Option<Point<Pixels>>,
    area: Bounds<Pixels>,
}

component!(FollowFill);

impl RenderOnce for FollowFill {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = prefers_reduced_motion(cx);
        let variants = swap_variants_of(should_reduce_motion);
        let is_following = self.is_following;
        let target = if is_following { FILL_REACH } else { 0.0 };
        let motion = fill_motion_of(is_following);
        let share = use_moving_value(window, cx, target, &motion, 0.0);
        let content = FollowContent::new(variants).is_following(is_following);
        let corner = parent_radius();
        if should_reduce_motion {
            let opacity = f32::from(u8::from(is_following));
            let faded = Look::new()
                .bg(theme().primary)
                .rounded(corner)
                .opacity(opacity);
            return div()
                .look(cn([fill_layer_look(), fill_fades_look(), faded]))
                .child(content);
        }
        let disc = Disc::new(self.area, self.pressed_at, share);
        div()
            .look(fill_layer_look().px_0())
            .child(
                paint::picture(move |size, _| disc_svg(size, disc, corner))
                    .absolute()
                    .inset_0(),
            )
            .child(
                div()
                    .look(cn([fill_layer_look(), disc.cut(self.area)]))
                    .child(content),
            )
    }
}

pub struct Button59 {
    key: Key,
}

component!(Button59);
ndekoui_gpui::default_new!(Button59);

#[allow(dead_code)]
impl Button59 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button59 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_following = use_signal(window, cx, || false);
        let pressed_at = use_signal(window, cx, || None::<Point<Pixels>>);
        let place = use_box(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let toggle_follow = move |event: ClickEvent| {
            pressed_at.set(press_place_of(&event));
            is_following.toggle();
        };
        Button::new()
            .variant(ButtonVariant::Outline)
            .aria_label("Follow Mira Okafor")
            .aria_pressed(is_following())
            .on_click(toggle_follow)
            .child(FollowContent::new(swap_variants).is_following(is_following()))
            .child(FollowFill {
                key: Key::here(),
                is_following: is_following(),
                pressed_at: pressed_at(),
                area: place.get().unwrap_or_default(),
            })
            .child(place.probe())
    }
}
