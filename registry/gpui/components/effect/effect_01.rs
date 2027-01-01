use gpui::Role;
use ndekoui_gpui::aria_interactions::use_focus_ring;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

const DEFAULT_SPREAD_DEG: f64 = 20.0;

const DEFAULT_GAP_PX: f64 = 10.0;

const STAGGER_MS: usize = 35;

const PIVOT: (f32, f32) = (0.5, 1.9);

const REST_LEAN_DEG: f64 = 2.0;

const TOUCH: &str = "touch";

const MOUSE: &str = "mouse";

fn stack_look() -> Look {
    Look::new()
        .grid()
        .w_fit()
        .rounded(theme().radius_xl)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(4.0), theme().background)
        })
}

fn card_slot_look() -> Look {
    Look::new()
        .col_start(1)
        .row_start(1)
        .transition(Moves::MOVE, 500, Curve::OutStrong)
}

#[derive(Clone, Copy)]
struct FanPlace {
    angle: f64,
    offset: f64,
}

fn alternating_sign_of(index: usize) -> f64 {
    let is_even = index.is_multiple_of(2);
    if is_even {
        return 1.0;
    }
    -1.0
}

fn rest_angle_of(index: usize) -> f64 {
    if index == 0 {
        return 0.0;
    }
    let sign = alternating_sign_of(index);
    let root = (index as f64).sqrt();
    let fading = 1.0 / root;
    sign * REST_LEAN_DEG * fading
}

fn fan_place_of(index: usize, count: usize, spread: f64, gap: f64) -> FanPlace {
    let has_one_card_at_most = count < 2;
    if has_one_card_at_most {
        return FanPlace {
            angle: 0.0,
            offset: 0.0,
        };
    }
    let steps = (count - 1) as f64;
    let slot = steps - index as f64;
    let share = slot / steps - 0.5;
    let from_middle = slot - steps / 2.0;
    FanPlace {
        angle: share * spread,
        offset: from_middle * gap,
    }
}

fn delay_of(index: usize, count: usize, is_fanned_out: bool) -> usize {
    if is_fanned_out {
        return index * STAGGER_MS;
    }
    let from_back = count - 1 - index;
    from_back * STAGGER_MS
}

fn place_of(index: usize, count: usize, is_fanned_out: bool, spread: f64, gap: f64) -> FanPlace {
    if is_fanned_out {
        return fan_place_of(index, count, spread, gap);
    }
    FanPlace {
        angle: rest_angle_of(index),
        offset: 0.0,
    }
}

fn pose_style_of(index: usize, count: usize, is_fanned_out: bool, spread: f64, gap: f64) -> Look {
    let place = place_of(index, count, is_fanned_out, spread, gap);
    let offset = hundredths_of(place.offset);
    let angle = hundredths_of(place.angle);
    let delay = delay_of(index, count, is_fanned_out);
    let z_index = count - index;
    cn([
        Look::new()
            .translate_x(px(offset as f32))
            .rotate(angle as f32),
        Look::new().origin(PIVOT.0, PIVOT.1),
        Look::new().transition_delay(delay as u64).z(z_index as i32),
    ])
}

struct FanStack {
    key: Key,
    cards: Vec<AnyElement>,
    label: String,
    spread: f64,
    gap: f64,
    is_fanned: bool,
    look: Option<Look>,
}

component!(FanStack);

impl FanStack {
    #[track_caller]
    pub fn new(cards: Vec<AnyElement>) -> Self {
        Self {
            key: Key::here(),
            cards,
            label: String::new(),
            spread: DEFAULT_SPREAD_DEG,
            gap: DEFAULT_GAP_PX,
            is_fanned: false,
            look: None,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn spread(mut self, spread: f64) -> Self {
        self.spread = spread;
        self
    }

    pub fn gap(mut self, gap: f64) -> Self {
        self.gap = gap;
        self
    }

    pub fn is_fanned(mut self, is_fanned: bool) -> Self {
        self.is_fanned = is_fanned;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for FanStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            cards,
            label,
            spread,
            gap,
            is_fanned,
            look,
            ..
        } = self;

        let count = cards.len();
        let hover = use_hover(window, cx);
        let ring = use_focus_ring(window, cx);
        let is_focused = use_signal(window, cx, || false);
        let is_tapped = use_signal(window, cx, || false);
        let last_pointer = use_signal(window, cx, || String::from(MOUSE));
        let is_hovered = hover.is_hovered();
        let focused = is_focused();
        let tapped = is_tapped();
        let is_fanned_out = is_fanned || is_hovered || focused || tapped;
        let caller_looks = look.unwrap_or_default();
        let looks = cn([stack_look(), caller_looks]);

        html::tag()
            .look(looks)
            .role(Role::Group)
            .aria_label(label)
            .tabindex(0)
            .on_pointer_down({
                let last_pointer = last_pointer.clone();
                move |event: PointerEvent| last_pointer.set(event.pointer_type())
            })
            .on_click({
                let is_tapped = is_tapped.clone();
                move |_| {
                    let is_touch = last_pointer() == TOUCH;
                    if is_touch {
                        let tapped = is_tapped();
                        is_tapped.set(!tapped);
                    }
                }
            })
            .on_focus_in({
                let is_focused = is_focused.clone();
                let ring = ring.clone();
                move |_| {
                    ring.focus();
                    let is_keyboard_focus = ring.is_focus_visible();
                    if is_keyboard_focus {
                        is_focused.set(true);
                    }
                }
            })
            .on_focus_out(move |_| {
                ring.blur();
                is_focused.set(false);
                is_tapped.set(false);
            })
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .children(cards.into_iter().enumerate().map(|(index, card)| {
                div()
                    .id(index)
                    .look(cn([
                        pose_style_of(index, count, is_fanned_out, spread, gap),
                        card_slot_look(),
                    ]))
                    .child(card)
            }))
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Wallpaper {
    name: &'static str,
    detail: &'static str,
    picture: &'static str,
}

const WALLPAPERS: [Wallpaper; 4] = [
    Wallpaper {
        name: "Dawn",
        detail: "Indigo hills",
        picture: "/images/scenes/scene-01.svg",
    },
    Wallpaper {
        name: "Lagoon",
        detail: "Teal valley",
        picture: "/images/scenes/scene-02.svg",
    },
    Wallpaper {
        name: "Ember",
        detail: "Clay ridge",
        picture: "/images/scenes/scene-03.svg",
    },
    Wallpaper {
        name: "Nightfall",
        detail: "Moonlit ridge",
        picture: "/images/scenes/scene-07.svg",
    },
];

struct WallpaperCard {
    key: Key,
    wallpaper: Wallpaper,
}

component!(WallpaperCard);

impl WallpaperCard {
    #[track_caller]
    pub fn new(wallpaper: Wallpaper) -> Self {
        Self {
            key: Key::here(),
            wallpaper,
        }
    }
}

impl RenderOnce for WallpaperCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { wallpaper, .. } = self;

        let picture = Look::new().picture(wallpaper.picture);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .w_32()
                    .flex_col()
                    .gap_2()
                    .rounded(theme().radius_xl)
                    .p_1p5()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(cn([
                        picture,
                        Look::new()
                            .block()
                            .aspect_ratio(4.0 / 5.0)
                            .rounded(theme().radius_xl + px(-6.0))
                            .object_fit(ObjectFit::Cover),
                    ]))
                    .data("aria-hidden", true),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().px_1().pb_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(wallpaper.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(wallpaper.detail),
                    ),
            )
    }
}

pub struct Effect01 {
    key: Key,
}

component!(Effect01);
ndekoui_gpui::default_new!(Effect01);

#[allow(dead_code)]
impl Effect01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Effect01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_fanned = use_signal(window, cx, || false);
        let hover = use_hover(window, cx);
        let steps = vec![
            AutoplayStep::new(1200.0, {
                let is_fanned = is_fanned.clone();
                move || is_fanned.set(true)
            }),
            AutoplayStep::new(2400.0, {
                let is_fanned = is_fanned.clone();
                move || is_fanned.set(false)
            }),
        ];
        let options = AutoplayOptions::new()
            .loop_after(1500.0)
            .on_reset({
                let is_fanned = is_fanned.clone();
                move || is_fanned.set(false)
            })
            .enabled(!hover.is_hovered());
        let autoplay = use_autoplay(window, cx, steps, options);
        use_effect(window, cx, {
            let autoplay = autoplay.clone();
            let hover = hover.clone();
            let is_fanned = is_fanned.clone();
            move || {
                let is_autoplaying = autoplay.is_autoplaying();
                let is_hovered = hover.is_hovered();
                let fanned = is_fanned();
                let is_demo_stopped = !is_autoplaying && !is_hovered;
                if is_demo_stopped && fanned {
                    is_fanned.set(false);
                }
            }
        });
        let cards: Vec<AnyElement> = WALLPAPERS
            .iter()
            .map(|wallpaper| WallpaperCard::new(*wallpaper).into_any_element())
            .collect();

        html::tag()
            .look(Look::new().flex().w_full().justify_center().py_2())
            .on_pointer_enter({
                let hover = hover.clone();
                move |event| hover.starts(event)
            })
            .on_pointer_leave(move |_| hover.ends())
            .child(
                FanStack::new(cards)
                    .label("Four wallpapers")
                    .is_fanned(is_fanned()),
            )
            .child(autoplay.probe())
    }
}
