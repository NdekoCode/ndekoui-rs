use gpui::Role;
use ndekoui_gpui::css::css_length;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

use super::parts::use_scene_frames::{SceneFrame, use_scene_frames};
use super::parts::use_scene_play::use_scene_play;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverloadWindow {
    pub id: &'static str,
    pub title: &'static str,
    pub brand: BrandSlug,
    pub tab_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Slot {
    left: &'static str,
    top: &'static str,
}

const SLOTS: [Slot; 5] = [
    Slot {
        left: "4%",
        top: "8%",
    },
    Slot {
        left: "30%",
        top: "4%",
    },
    Slot {
        left: "14%",
        top: "26%",
    },
    Slot {
        left: "46%",
        top: "24%",
    },
    Slot {
        left: "26%",
        top: "44%",
    },
];

const TOUR: [usize; 5] = [4, 1, 3, 0, 2];

const WANDER_MS: u64 = 1800;

const MAX_STUB_TABS: usize = 6;

const DOT_COUNT: usize = 3;

fn pile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .aspect_ratio(4.0 / 3.0)
        .w_full()
        .max_w(rems(22.0))
        .rounded(theme().radius_xl)
}

fn window_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .h(relative(0.46))
        .w(relative(0.48))
        .rounded(theme().radius_lg)
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .when_data("lit=true", |look| look.translate_y(rems(-0.375)))
}

fn lit_ring_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().primary_ink)
        .absolute()
        .inset_0()
        .rounded_inherit()
        .opacity(0.0)
        .shadow_css(&[
            BoxShadow::new(px(0.0), px(4.0), black().opacity(0.06))
                .blur_radius(px(8.0))
                .spread_radius(px(-2.0)),
            BoxShadow::new(px(0.0), px(12.0), black().opacity(0.1))
                .blur_radius(px(32.0))
                .spread_radius(px(-4.0)),
        ])
        .transition(Moves::OPACITY, 300, Curve::OutStrong)
        .when_data("lit=true", |look| look.opacity(1.0))
}

fn tour_of(window_count: usize) -> Vec<SceneFrame<usize>> {
    let frames: Vec<SceneFrame<usize>> = TOUR
        .iter()
        .filter(|slot| **slot < window_count)
        .map(|slot| SceneFrame {
            state: *slot,
            hold_ms: WANDER_MS,
        })
        .collect();
    if frames.is_empty() {
        let only = SceneFrame {
            state: 0,
            hold_ms: WANDER_MS,
        };
        return vec![only];
    }
    frames
}

fn stub_count_of(tab_count: usize) -> usize {
    tab_count.min(MAX_STUB_TABS)
}

fn label_of(windows: &[OverloadWindow]) -> String {
    let titles: Vec<&str> = windows.iter().map(|site| site.title).collect();
    let list = titles.join(", ");
    let count = windows.len();
    format!("{count} browser windows piled on each other: {list}")
}

struct BrowserWindow {
    key: Key,
    site: OverloadWindow,
    place: Slot,
    is_lit: bool,
    on_point: EventHandler<()>,
}

component!(BrowserWindow);

impl BrowserWindow {
    #[track_caller]
    pub fn new(site: OverloadWindow, place: Slot) -> Self {
        Self {
            key: Key::here(),
            site,
            place,
            is_lit: false,
            on_point: Callback::new(|_| {}),
        }
    }

    pub fn is_lit(mut self, is_lit: bool) -> Self {
        self.is_lit = is_lit;
        self
    }

    pub fn on_point(mut self, on_point: impl Fn(()) + 'static) -> Self {
        self.on_point = Callback::new(on_point);
        self
    }
}

impl RenderOnce for BrowserWindow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            site,
            place,
            is_lit,
            on_point,
            ..
        } = self;

        let stub_count = stub_count_of(site.tab_count);
        html::tag()
            .look(cn([
                Look::new()
                    .left(css_length(place.left))
                    .top(css_length(place.top)),
                window_look(),
            ]))
            .data("lit", is_lit)
            .data("lit=true", is_lit)
            .on_pointer_enter(move |_| on_point.call(()))
            .child(
                div().look(
                    Look::new()
                        .ring(theme().hairline, theme().border)
                        .absolute()
                        .inset_0()
                        .rounded_inherit()
                        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06))
                            .blur_radius(px(2.0))]),
                ),
            )
            .child(
                html::tag()
                    .look(lit_ring_look())
                    .data("lit", is_lit)
                    .data("lit=true", is_lit),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .h_full()
                            .flex_col()
                            .overflow_hidden()
                            .rounded_inherit(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.04))
                                    .flex()
                                    .h_6()
                                    .flex_shrink_0()
                                    .items_center()
                                    .gap_1p5()
                                    .px_2(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_shrink_0().gap_1())
                                    .children((0..DOT_COUNT).map(|dot| {
                                        div().id(dot).look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.15))
                                                .size_1p5()
                                                .rounded_full(),
                                        )
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().card)
                                            .flex()
                                            .h_4()
                                            .max_w(relative(0.7))
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_1()
                                            .rounded(px(5.0))
                                            .px_1p5(),
                                    )
                                    .child(
                                        BrandLogo::new()
                                            .look(Look::new().size_2p5().flex_shrink_0())
                                            .brand(site.brand),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(10.0))
                                                    .line_height(relative(1.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(site.title),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().gap_1p5().overflow_hidden())
                                    .children((0..stub_count).map(|stub| {
                                        div().id(stub).look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.07))
                                                .h_2p5()
                                                .w_4()
                                                .flex_shrink_0()
                                                .rounded(px(3.0)),
                                        )
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_0()
                                    .flex_1()
                                    .flex_col()
                                    .gap_1p5()
                                    .p_2(),
                            )
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.09))
                                        .h_1p5()
                                        .w_3_5()
                                        .flex_shrink_0()
                                        .rounded_full(),
                                ),
                            )
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.05))
                                        .h_1p5()
                                        .w_full()
                                        .flex_shrink_0()
                                        .rounded_full(),
                                ),
                            )
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.05))
                                        .h_1p5()
                                        .w_4_5()
                                        .flex_shrink_0()
                                        .rounded_full(),
                                ),
                            )
                            .child(
                                div().look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.04))
                                        .mt_0p5()
                                        .min_h_0()
                                        .flex_1()
                                        .rounded(theme().radius_md),
                                ),
                            ),
                    ),
            )
    }
}

struct TabOverload {
    key: Key,
    windows: &'static [OverloadWindow],
    look: Option<Look>,
}

component!(TabOverload);

impl TabOverload {
    #[track_caller]
    pub fn new(windows: &'static [OverloadWindow]) -> Self {
        Self {
            key: Key::here(),
            windows,
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for TabOverload {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { windows, look, .. } = self;

        let play = use_scene_play(window, cx);
        let pointed = use_signal(window, cx, || None::<usize>);
        let pile_count = windows.len().min(SLOTS.len());
        let pile = &windows[..pile_count];
        let tour = use_hook(window, cx, || tour_of(pile_count));
        let is_free = pointed().is_none();
        let is_wandering = play.is_playing && is_free;
        let wandering = use_scene_frames(window, cx, &tour, is_wandering, play.is_still);
        let pointed_at = pointed();
        let lit = pointed_at.unwrap_or(wandering);
        let caller_look = look.unwrap_or_default();
        let own_pile_look = cn([pile_look(), caller_look]);
        html::tag()
            .look(own_pile_look)
            .role(Role::Image)
            .aria_label(label_of(pile))
            .on_pointer_leave({
                let pointed = pointed.clone();
                move |_| pointed.set(None)
            })
            .children(
                pile.iter()
                    .zip(SLOTS)
                    .enumerate()
                    .map(|(index, (site, slot))| {
                        BrowserWindow::new(*site, slot)
                            .key(site.id)
                            .is_lit(index == lit)
                            .on_point({
                                let pointed = pointed.clone();
                                move |()| pointed.set(Some(index))
                            })
                    }),
            )
            .child(play.probe())
    }
}

const WINDOWS: [OverloadWindow; 5] = [
    OverloadWindow {
        id: "linear",
        title: "Linear",
        brand: BrandSlug::Linear,
        tab_count: 5,
    },
    OverloadWindow {
        id: "github",
        title: "GitHub",
        brand: BrandSlug::GitHub,
        tab_count: 3,
    },
    OverloadWindow {
        id: "notion",
        title: "Notion",
        brand: BrandSlug::Notion,
        tab_count: 6,
    },
    OverloadWindow {
        id: "figma",
        title: "Figma",
        brand: BrandSlug::Figma,
        tab_count: 4,
    },
    OverloadWindow {
        id: "gmail",
        title: "Gmail",
        brand: BrandSlug::Gmail,
        tab_count: 6,
    },
];

pub struct Illustration05 {
    key: Key,
}

component!(Illustration05);
ndekoui_gpui::default_new!(Illustration05);

#[allow(dead_code)]
impl Illustration05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Illustration05 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TabOverload::new(&WINDOWS)
    }
}
