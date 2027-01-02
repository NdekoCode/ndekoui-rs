pub mod data;
pub mod person_tabs;
pub mod portrait_stack;
pub mod story_quote;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::{ChevronLeftIcon, ChevronRightIcon, QuoteIcon, StoreIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use self::data::{SECTION, STORIES};
use self::person_tabs::PersonTabs;
use self::portrait_stack::PortraitStack;
use self::story_quote::StoryQuote;

const STORY_MS: f64 = 6500.0;

const ENTER: Transition = Transition::tween(0.45, EASE_OUT_STRONG);

const EXIT: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const QUOTE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(8.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-6.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

const FADE_MOTION: PresenceMotion = PresenceMotion {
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
    transition: ENTER,
    delay: 0.0,
    exit_transition: EXIT,
    exit_delay: 0.0,
};

fn motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_MOTION;
    }
    QUOTE_MOTION
}

fn index_after(index: usize) -> usize {
    let next = index + 1;
    next % STORIES.len()
}

fn index_before(index: usize) -> usize {
    let shifted = index + STORIES.len();
    let previous = shifted - 1;
    previous % STORIES.len()
}

fn spoken_story_of(index: usize) -> String {
    let person = &STORIES[index].person;
    format!("{}, {} at {}", person.name, person.role, person.company)
}

fn rotation_steps_of(active_index: Signal<usize>) -> Vec<AutoplayStep> {
    let mut steps = Vec::new();
    for index in 0..STORIES.len() {
        let next = index_after(index);
        steps.push(AutoplayStep::new(STORY_MS, {
            let active_index = active_index.clone();
            move || active_index.set(next)
        }));
    }
    steps
}

struct QuoteLayer {
    key: Key,
    index: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(QuoteLayer);

impl QuoteLayer {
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

impl RenderOnce for QuoteLayer {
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
            .child(StoryQuote::new(&STORIES[index]))
            .carried(presence)
    }
}

pub struct Testimonials04 {
    key: Key,
    autoplay: bool,
}

component!(Testimonials04);
ndekoui_gpui::default_new!(Testimonials04);

#[allow(dead_code)]
impl Testimonials04 {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            autoplay: true,
        }
    }

    pub fn autoplay(mut self, autoplay: bool) -> Self {
        self.autoplay = autoplay;
        self
    }
}

impl RenderOnce for Testimonials04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { autoplay, .. } = self;

        let active_index = use_signal(window, cx, || 0_usize);
        let is_hovered = use_signal(window, cx, || false);
        let message = use_signal(window, cx, String::new);
        let id_base = use_id(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let index = active_index();
        let active_story = &STORIES[index];
        let panel_id = format!("{id_base}-panel");
        let motion = motion_of(should_reduce_motion());
        let is_free = !is_hovered();
        let is_rotation_enabled = autoplay && is_free;
        let options = AutoplayOptions::new()
            .loop_after(0.0)
            .enabled(is_rotation_enabled);
        let rotation = use_autoplay(window, cx, rotation_steps_of(active_index), options);
        let layers = use_presence_list(
            window,
            cx,
            &[index],
            |index: &usize| *index,
            PresenceMode::Sync,
        );
        let layer_rows = layers.rows();

        let show_by_person = {
            let active_index = active_index.clone();
            let message = message.clone();
            move |index: usize| {
                active_index.set(index);
                message.set(spoken_story_of(index));
            }
        };
        let pick = {
            let show_by_person = show_by_person.clone();
            move |story_id: String| {
                let found = STORIES.iter().position(|story| story.id == story_id);
                if let Some(index) = found {
                    show_by_person(index);
                }
            }
        };
        let show_previous = {
            let active_index = active_index.clone();
            let show_by_person = show_by_person.clone();
            move |_: ClickEvent| {
                let previous = index_before(active_index());
                show_by_person(previous);
            }
        };
        let show_next = move |_: ClickEvent| {
            let next = index_after(active_index());
            show_by_person(next);
        };
        let hold_under_pointer = {
            let is_hovered = is_hovered.clone();
            move |event: PointerEvent| {
                if event.pointer_type() == "mouse" {
                    is_hovered.set(true);
                }
            }
        };

        html::tag()
            .look(Look::new().container())
            .on_pointer_enter(hold_under_pointer)
            .on_pointer_leave(move |_| is_hovered.set(false))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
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
                                    .child(StoreIcon::new().look(Look::new().size_4()))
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
                            .look(Look::new().grid().gap_6().at_container(px(768.0), |look| {
                                look.grid_columns(&[Track::Fr(2.0), Track::Fr(3.0)])
                                    .gap_12()
                            }))
                            .child(PortraitStack::new().active_id(active_story.id))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .gap_8()
                                            .at_container(px(768.0), |look| {
                                                look.justify_between().py_2()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_center()
                                                            .justify_between()
                                                            .gap_3(),
                                                    )
                                                    .child(
                                                        QuoteIcon::new().look(
                                                            Look::new()
                                                                .text_color(theme().primary_ink)
                                                                .size_7(),
                                                        ),
                                                    )
                                                    .child(
                                                        Badge::new()
                                                            .variant(BadgeVariant::Secondary)
                                                            .child("Sample quotes"),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().grid().children_look(
                                                        |look| look.col_start(1).row_start(1),
                                                    ))
                                                    .role(Role::TabPanel)
                                                    .children(STORIES.iter().map(|story| {
                                                        div()
                                                            .id(story.id)
                                                            .look(Look::new().invisible())
                                                            .data("aria-hidden", true)
                                                            .child(StoryQuote::new(story))
                                                    }))
                                                    .children(layer_rows.into_iter().map(|row| {
                                                        QuoteLayer::new(row.presence, motion)
                                                            .key(format!("layer-{}", row.key))
                                                            .index(row.item)
                                                    })),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_end().gap_3())
                                            .child(
                                                PersonTabs::new()
                                                    .look(Look::new().min_w_0().flex_1())
                                                    .active_id(active_story.id)
                                                    .tab_id_base(id_base.clone())
                                                    .panel_id(panel_id.clone())
                                                    .on_pick(pick),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .flex_shrink_0()
                                                            .items_center()
                                                            .gap_1()
                                                            .pb_1(),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .r#type("button")
                                                            .variant(ButtonVariant::Outline)
                                                            .size(ButtonSize::IconSm)
                                                            .aria_label("Show the previous story")
                                                            .on_click(show_previous)
                                                            .child(ChevronLeftIcon::new()),
                                                    )
                                                    .child(
                                                        Button::new()
                                                            .r#type("button")
                                                            .variant(ButtonVariant::Outline)
                                                            .size(ButtonSize::IconSm)
                                                            .aria_label("Show the next story")
                                                            .on_click(show_next)
                                                            .child(ChevronRightIcon::new()),
                                                    ),
                                            ),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message()))
            .child(rotation.probe())
    }
}
