pub mod carousel_controls;
pub mod data;
pub mod quote_slide;
pub mod use_slide_clock;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::QuoteIcon;
use ndekoui_gpui::motion::{
    InViewOptions, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_in_view_within, use_presence_list, use_row_presence,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;

use self::carousel_controls::CarouselControls;
use self::data::{SECTION, SLIDES};
use self::quote_slide::QuoteSlide;
use self::use_slide_clock::use_slide_clock;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Forward,
    Back,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rotation {
    Auto,
    On,
    Off,
}

const SLIDE_MS: f64 = 7000.0;

const STAGE_VIEW: InViewOptions = InViewOptions {
    margin: None,
    amount: 0.3,
    once: false,
};

const TRAVEL_PX: f64 = 24.0;

const BLURRED: f64 = 4.0;

const ENTER: Transition = Transition::tween(0.4, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const SHOWN: Target = Target {
    opacity: Some(1.0),
    x: Some(0.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const PLAYING_LINE: &str = "Quotes play again, a new one every 7 seconds";

fn stage_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_2xl)
        .p_6()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(672.0), |look| look.p_10())
        .dark(|look| look.bg(theme().foreground.opacity(0.04)))
}

fn sign_of(direction: Direction) -> f64 {
    match direction {
        Direction::Forward => 1.0,
        Direction::Back => -1.0,
    }
}

fn blurred_at(x: f64) -> Target {
    Target {
        opacity: Some(0.0),
        x: Some(x),
        blur: Some(BLURRED),
        ..Target::NONE
    }
}

fn slide_motion_of(direction: Direction) -> PresenceMotion {
    let sign = sign_of(direction);
    let entering_x = sign * TRAVEL_PX;
    let leaving_x = -entering_x;
    PresenceMotion {
        initial: blurred_at(entering_x),
        animate: SHOWN,
        exit: blurred_at(leaving_x),
        transition: ENTER,
        delay: 0.0,
        exit_transition: EXIT,
        exit_delay: 0.0,
    }
}

fn motion_of(should_reduce_motion: bool, direction: Direction) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_MOTION;
    }
    slide_motion_of(direction)
}

fn is_rotation_on(rotation: Rotation, should_reduce_motion: bool) -> bool {
    if rotation == Rotation::Auto {
        return !should_reduce_motion;
    }
    rotation == Rotation::On
}

fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % SLIDES.len()
}

fn index_before(index: usize) -> usize {
    let shifted = index + SLIDES.len();
    let previous = shifted - 1;
    previous % SLIDES.len()
}

fn direction_between(from: usize, to: usize) -> Direction {
    if to < from {
        return Direction::Back;
    }
    Direction::Forward
}

fn spoken_slide_of(index: usize) -> String {
    let person = &SLIDES[index].person;
    let position = index + 1;
    let count = SLIDES.len();
    format!(
        "Quote {position} of {count}, {}, {} at {}",
        person.name, person.role, person.company
    )
}

struct SlideLayer {
    key: Key,
    index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SlideLayer);

impl SlideLayer {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            presence,
            motion,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for SlideLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(QuoteSlide::new(&SLIDES[index]))
            .carried(presence)
    }
}

pub struct Testimonials02 {
    key: Key,
}

component!(Testimonials02);
ndekoui_gpui::default_new!(Testimonials02);

#[allow(dead_code)]
impl Testimonials02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Testimonials02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active_index = use_signal(window, cx, || 0_usize);
        let direction = use_signal(window, cx, || Direction::Forward);
        let rotation = use_signal(window, cx, || Rotation::Auto);
        let is_hovered = use_signal(window, cx, || false);
        let is_focus_held = use_signal(window, cx, || false);
        let message = use_signal(window, cx, String::new);
        let stage_view = use_in_view_within(window, cx, STAGE_VIEW);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_tab_visible = use_document_visible(window, cx);
        let is_rotating = is_rotation_on(rotation(), should_reduce_motion());
        let is_on_screen = stage_view.is_in_view() && is_tab_visible();
        let is_held = is_hovered() || is_focus_held();
        let can_turn = is_rotating && is_on_screen;
        let is_clock_running = can_turn && !is_held;
        let index = active_index();
        let active_slide = &SLIDES[index];
        let motion = motion_of(should_reduce_motion(), direction());
        let layers = use_presence_list(
            window,
            cx,
            &[index],
            |index: &usize| *index,
            PresenceMode::Sync,
        );
        let layer_rows = layers.rows();

        let show = {
            let active_index = active_index.clone();
            move |index: usize, next_direction: Direction| {
                direction.set(next_direction);
                active_index.set(index);
            }
        };
        let turn = use_callback(window, cx, {
            let active_index = active_index.clone();
            let show = show.clone();
            move |_: ()| {
                let next = index_after(active_index());
                show(next, Direction::Forward);
            }
        });
        use_slide_clock(
            window,
            cx,
            active_slide.id,
            is_rotating,
            is_clock_running,
            SLIDE_MS,
            turn,
        );
        let show_by_person = {
            let message = message.clone();
            let rotation = rotation.clone();
            move |index: usize, next_direction: Direction| {
                rotation.set(Rotation::Off);
                show(index, next_direction);
                message.set(spoken_slide_of(index));
            }
        };
        let show_previous = {
            let active_index = active_index.clone();
            let show_by_person = show_by_person.clone();
            move |_: ()| {
                let previous = index_before(active_index());
                show_by_person(previous, Direction::Back);
            }
        };
        let show_next = {
            let active_index = active_index.clone();
            let show_by_person = show_by_person.clone();
            move |_: ()| {
                let next = index_after(active_index());
                show_by_person(next, Direction::Forward);
            }
        };
        let pick = move |slide_id: String| {
            let found = SLIDES.iter().position(|slide| slide.id == slide_id);
            let Some(index) = found else {
                return;
            };
            let current = active_index();
            if index == current {
                return;
            }
            show_by_person(index, direction_between(current, index));
        };
        let toggle_rotation = {
            let is_rotating = is_rotating.clone();
            let message = message.clone();
            let rotation = rotation.clone();
            move |_: ()| {
                if is_rotating {
                    rotation.set(Rotation::Off);
                    message.set("Quotes paused".to_string());
                    return;
                }
                rotation.set(Rotation::On);
                is_focus_held.set(false);
                message.set(PLAYING_LINE.to_string());
            }
        };

        let hold_on_keyboard_focus = move |_| {
            if page::is_focus_visible() {
                is_focus_held.set(true);
            }
        };

        html::tag()
            .look(Look::new().container())
            .role(Role::Region)
            .on_focus_in(hold_on_keyboard_focus)
            .on_focus_out(move |_| is_focus_held.set(false))
            .aria_label("Sample quotes from Fieldnote customers")
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().primary_ink)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(QuoteIcon::new().look(Look::new().size_4()))
                                    .child(SECTION.label),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_2xl()
                                            .line_height(rems(2.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .balance()
                                            .at_container(px(672.0), |look| {
                                                look.text_3xl().line_height(rems(2.25))
                                            }),
                                    )
                                    .child(SECTION.title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_base()
                                            .line_height(rems(1.5)),
                                    )
                                    .child(SECTION.lead),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_4())
                            .child(
                                html::tag()
                                    .look(stage_look())
                                    .on_pointer_enter(move |_| is_hovered.set(true))
                                    .on_pointer_leave(move |_| is_hovered.set(false))
                                    .on_pointer_down(move |_| rotation.set(Rotation::Off))
                                    .child(
                                        div()
                                            .look(Look::new().grid().grid_cols(1).children_look(
                                                |look| look.col_start(1).row_start(1),
                                            ))
                                            .role(Role::TabPanel)
                                            .children(SLIDES.iter().map(|slide| {
                                                div()
                                                    .id(slide.id)
                                                    .look(Look::new().invisible())
                                                    .child(QuoteSlide::new(slide))
                                            }))
                                            .children(layer_rows.into_iter().map(|row| {
                                                SlideLayer::new(row.presence, motion)
                                                    .key(format!("layer-{}", row.key))
                                                    .index(row.item)
                                            })),
                                    )
                                    .child(stage_view.probe()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .justify_between()
                                            .gap_3(),
                                    )
                                    .child(
                                        CarouselControls::new()
                                            .active_id(active_slide.id)
                                            .is_rotating(is_rotating)
                                            .is_clock_running(is_clock_running)
                                            .seconds(SLIDE_MS / 1000.0)
                                            .on_pick(pick)
                                            .on_previous(show_previous)
                                            .on_next(show_next)
                                            .on_toggle_rotation(toggle_rotation),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Sample quotes"),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message()))
    }
}
