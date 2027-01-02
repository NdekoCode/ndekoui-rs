use ndekoui_gpui::aria_interactions::use_focus_ring;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::avatar::Avatar;

use super::parts::follower::{Follower, use_follower};
use super::parts::rounded::hundredths_of;
use super::parts::use_hover::use_hover;

const DEPTH_PX: f64 = 12.0;

const SURFACE_SHARE: f64 = 0.25;

const TEXT_SHARE: f64 = 0.25;

const PICTURE_SHARE: f64 = 0.75;

const LIFT_SCALE: f64 = 0.02;

const POINTER_STIFFNESS: f64 = 420.0;

const DEMO_STIFFNESS: f64 = 90.0;

const PRECISION: f64 = 0.004;

/// Where the card leans, from -0.5 to 0.5 each way, and how far it is lifted, from 0 to 1.
#[derive(Clone, Copy)]
struct ParallaxCardHandle {
    follower: Follower<3>,
    /// The keyboard is on the card: it stays lifted when the pointer leaves.
    focus_lift: CopyValue<f64>,
}

fn within_card(share: f64) -> f64 {
    share.clamp(-0.5, 0.5)
}

impl ParallaxCardHandle {
    fn lean_to(&self, across: f64, down: f64, stiffness: f64) {
        let goals = [within_card(across), within_card(down), 1.0];
        self.follower.follow(goals, stiffness);
    }

    fn lean_towards(&self, across: f64, down: f64) {
        self.lean_to(across, down, DEMO_STIFFNESS);
    }

    fn settle(&self, stiffness: f64) {
        let lift = self.focus_lift.get();
        self.follower.follow([0.0, 0.0, lift], stiffness);
    }

    fn rest(&self) {
        self.settle(DEMO_STIFFNESS);
    }

    fn set_focus_lift(&self, lift: f64) {
        self.focus_lift.set(lift);
        self.settle(POINTER_STIFFNESS);
    }
}

#[track_caller]
fn use_parallax_card(window: &mut Window, cx: &mut App) -> ParallaxCardHandle {
    let follower = use_follower(window, cx, POINTER_STIFFNESS, PRECISION);
    let focus_lift = use_hook(window, cx, || CopyValue::new(0.0));
    ParallaxCardHandle {
        follower,
        focus_lift,
    }
}

fn shifted(away_x: f64, away_y: f64, share: f64) -> Look {
    let across = hundredths_of(away_x * DEPTH_PX * share);
    let down = hundredths_of(away_y * DEPTH_PX * share);
    Look::new().translate(px(across as f32), px(down as f32))
}

/// The picture is larger than its frame, so that its edges stay out of sight when it moves.
fn picture_look(picture: &'static str) -> Look {
    let travel = (DEPTH_PX * PICTURE_SHARE).ceil();
    let bleed = travel + 2.0;
    let inset = px(-bleed as f32);
    Look::new()
        .absolute()
        .top(inset)
        .right(inset)
        .bottom(inset)
        .left(inset)
        .picture(picture)
        .object_fit(ObjectFit::Cover)
}

struct ParallaxCard {
    key: Key,
    handle: ParallaxCardHandle,
    href: &'static str,
    title: &'static str,
    kicker: &'static str,
    picture: &'static str,
    author: &'static str,
}

component!(ParallaxCard);

impl ParallaxCard {
    #[track_caller]
    fn new(handle: ParallaxCardHandle) -> Self {
        Self {
            key: Key::here(),
            handle,
            href: "",
            title: "",
            kicker: "",
            picture: "",
            author: "",
        }
    }

    fn href(mut self, href: &'static str) -> Self {
        self.href = href;
        self
    }

    fn title(mut self, title: &'static str) -> Self {
        self.title = title;
        self
    }

    fn kicker(mut self, kicker: &'static str) -> Self {
        self.kicker = kicker;
        self
    }

    fn picture(mut self, picture: &'static str) -> Self {
        self.picture = picture;
        self
    }

    fn author(mut self, author: &'static str) -> Self {
        self.author = author;
        self
    }
}

impl RenderOnce for ParallaxCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            handle,
            href,
            title,
            kicker,
            picture,
            author,
            ..
        } = self;

        let is_still = prefers_reduced_motion(cx);
        let place = use_box(window, cx);
        let ring = use_focus_ring(window, cx);
        let mut lean = handle.follower.values(window);
        if is_still {
            lean = [0.0; 3];
        }
        let [across, down, lift] = lean;
        let away_x = -across * 2.0;
        let away_y = -down * 2.0;
        let scale = 1.0 + lift * LIFT_SCALE;

        let card = Look::new()
            .relative()
            .block()
            .w_full()
            .max_w(rems(18.0))
            .rounded(theme().radius_xl)
            .transition(Moves::MOVE, 150, Curve::OutStrong)
            .focus_visible(|look| {
                look.ring_offset(px(4.0), theme().background)
                    .ring(px(3.0), theme().ring.opacity(0.25))
            })
            .active(|look| look.scale(0.98));
        let surface = Look::new()
            .bg(theme().card)
            .ring(theme().hairline, theme().border)
            .flex()
            .flex_col()
            .gap_3()
            .rounded(theme().radius_xl)
            .p_1p5()
            .shadow_css(&[
                BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
            ]);
        let surface_lean = shifted(away_x, away_y, SURFACE_SHARE).scale(scale as f32);
        let media = Look::new()
            .relative()
            .block()
            .aspect_ratio(1.6)
            .overflow_hidden()
            .rounded(theme().radius_xl + px(-6.0));
        let author_line = div()
            .look(Look::new().flex().min_w_0().items_center().gap_2().pt_2())
            .child(Avatar::new().seed(author).look(Look::new().size_5()))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .truncate()
                            .text_xs(),
                    )
                    .child(author),
            );

        html::anchor()
            .href(href)
            .look(card)
            .on_pointer_move(move |event: PointerEvent| {
                let Some(bounds) = place.get() else {
                    return;
                };
                if is_still || bounds.is_empty() {
                    return;
                }
                let spot = event.element_coordinates();
                let across = spot.x / f64::from(bounds.size.width) - 0.5;
                let down = spot.y / f64::from(bounds.size.height) - 0.5;
                handle.lean_to(across, down, POINTER_STIFFNESS);
            })
            .on_pointer_leave(move |_| handle.settle(POINTER_STIFFNESS))
            .on_focus(move |()| {
                ring.focus();
                if ring.is_focus_visible() {
                    handle.set_focus_lift(1.0);
                }
            })
            .on_blur(move |()| {
                ring.blur();
                handle.set_focus_lift(0.0);
            })
            .child(place.probe())
            .child(
                div()
                    .look(cn([surface, surface_lean]))
                    .child(
                        div().look(media).child(
                            div()
                                .look(cn([
                                    picture_look(picture),
                                    shifted(away_x, away_y, PICTURE_SHARE),
                                ]))
                                .data("aria-hidden", true),
                        ),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().flex().flex_col().gap_1().px_2().pb_2(),
                                shifted(away_x, away_y, TEXT_SHARE),
                            ]))
                            .child(
                                div()
                                    .look(
                                        Look::new().text_color(theme().muted_foreground).text_xs(),
                                    )
                                    .child(kicker),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(relative(1.375))
                                            .font_weight(FontWeight::MEDIUM)
                                            .balance(),
                                    )
                                    .child(title),
                            )
                            .child(author_line),
                    ),
            )
    }
}

pub struct Effect02 {
    key: Key,
}

component!(Effect02);
ndekoui_gpui::default_new!(Effect02);

impl Effect02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Effect02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let card = use_parallax_card(window, cx);
        let hover = use_hover(window, cx);
        let is_hovered = hover.is_hovered();
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(1100.0, move || card.lean_towards(-0.44, -0.38)),
                AutoplayStep::new(1300.0, move || card.lean_towards(0.42, -0.22)),
                AutoplayStep::new(1200.0, move || card.lean_towards(0.3, 0.4)),
                AutoplayStep::new(1200.0, move || card.rest()),
            ],
            AutoplayOptions::new()
                .loop_after(1600.0)
                .on_reset(move || card.rest())
                .enabled(!is_hovered),
        );
        let is_demo_stopped = !autoplay.is_autoplaying() && !is_hovered;
        use_reactive_effect(window, cx, is_demo_stopped, move |is_demo_stopped| {
            if is_demo_stopped {
                card.rest();
            }
        });

        html::tag()
            .look(Look::new().relative().flex().w_full().justify_center())
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                ParallaxCard::new(card)
                    .href("#")
                    .kicker("Travel journal · 6 min read")
                    .title("Walking the coast road at first light")
                    .picture("/images/scenes/scene-08.svg")
                    .author("Mara Lindqvist"),
            )
            .child(autoplay.probe())
    }
}
