pub mod data;
pub mod dom;
pub mod drawing;
pub mod lessons;
pub mod model;
pub mod notes;
pub mod quiz;
pub mod scene;
pub mod theatre;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{MediaOptions, MediaPlayer, use_media_player};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use self::data::LESSONS;
use self::lessons::{Lessons, open_lesson};
use self::model::{COUNT, Course, share_of};
use self::notes::Notes;
use self::quiz::Quiz;
use self::theatre::Theatre;

fn first_media() -> MediaOptions {
    let course = Course::new();
    let options = MediaOptions::simulated(course.lesson().duration);
    options.starting_at(course.position())
}

fn act_on_key(event: &KeyDownEvent, course: Signal<Course>, player: MediaPlayer) {
    let current = course.peek().current;
    let key = html::key_of(&event).to_string();
    let lesson = match key.as_str() {
        "[" => current.checked_sub(1),
        "]" => course.peek().next(),
        _ => None,
    };
    if let Some(lesson) = lesson {
        open_lesson(course, player, lesson);
    }
}

struct Headline {
    key: Key,
    course: Signal<Course>,
}

component!(Headline);

impl Headline {
    #[track_caller]
    pub fn new(course: Signal<Course>) -> Self {
        Self {
            key: Key::here(),
            course,
        }
    }
}

impl RenderOnce for Headline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { course, .. } = self;

        let done = course.read().done_count();
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_4()
                    .px_4()
                    .py_3()
                    .at_container(px(768.0), |look| look.px_5()),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .truncate()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child("Paper and thread"),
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
                            .child("A first book by hand, with Wilma Aster"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(format!("{done} of {COUNT} done")),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .hidden()
                                    .h_1p5()
                                    .w_32()
                                    .overflow_hidden()
                                    .rounded_full()
                                    .at_container(px(512.0), |look| look.block()),
                            )
                            .data("aria-hidden", true)
                            .child(
                                div().look(cn([
                                    Look::new()
                                        .bg(theme().primary)
                                        .block()
                                        .h_full()
                                        .origin(0.0, 0.5)
                                        .rounded_full()
                                        .transition(Moves::MOVE, 300, Curve::OutStrong)
                                        .motion_reduce(|look| look.no_transition()),
                                    share_of(done),
                                ])),
                            ),
                    ),
            )
    }
}

pub struct App18 {
    key: Key,
}

component!(App18);
ndekoui_gpui::default_new!(App18);

#[allow(dead_code)]
impl App18 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App18 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let course = use_signal(window, cx, Course::new);
        let player = use_media_player(window, cx, first_media());
        use_effect(window, cx, move || {
            if player.has_ended() {
                course.write().mark_watched();
            }
        });
        let lesson = course.read().lesson();
        let number = course.read().current + 1;
        let side = course.read().side.clone();
        let is_notes = side == "notes";
        let message = course.read().spoken.clone();
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .flex_col()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_key_down(move |event: KeyDownEvent| act_on_key(&event, course, player))
            .child(Headline::new(course))
            .child(
                html::tag()
                    .data("course-page", true)
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .flex_col()
                            .gap_4()
                            .overflow_y_scroll()
                            .px_3()
                            .pb_4()
                            .at_container(px(896.0), |look| {
                                look.flex_row().overflow_hidden().px_5()
                            }),
                    )
                    .child(
                        html::tag()
                            .data("course-main", true)
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_shrink_0()
                                    .flex_col()
                                    .gap_4()
                                    .overflow_y_scroll()
                                    .at_container(px(896.0), |look| look.min_h_0().flex_1()),
                            )
                            .role(Role::Main)
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .w_full()
                                            .flex_shrink_0()
                                            .at_container(px(896.0), |look| {
                                                look.mx_auto().max_w((vh(56.0) * 16.0) * 0.1111)
                                            }),
                                    )
                                    .data("course-video", true)
                                    .child(Theatre::new(course, player)),
                            )
                            .child(
                                div()
                                    .look(Look::new().px_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(format!("Lesson {number} of {}", LESSONS.len())),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child(lesson.title),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .max_w(rems(35.0))
                                                    .text_size(px(13.0)),
                                            )
                                            .child(lesson.about),
                                    ),
                            )
                            .child(Quiz::new(course, player)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .flex_shrink_0()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(theme().radius_xl)
                                    .p_2()
                                    .shadow_css(&[BoxShadow::new(
                                        px(0.0),
                                        px(1.0),
                                        black().opacity(0.04),
                                    )
                                    .blur_radius(px(2.0))])
                                    .at_container(px(896.0), |look| look.w_80()),
                            )
                            .role(Role::Complementary)
                            .aria_label("Course")
                            .child(
                                Segments::new()
                                    .look(Look::new().w_full())
                                    .label("Side panel")
                                    .value(side)
                                    .segments(vec![
                                        Segment::new("lessons", "Lessons"),
                                        Segment::new("notes", "Notes"),
                                    ])
                                    .on_value_change(move |side: String| {
                                        course.write().side = side
                                    }),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_h_0()
                                            .flex_1()
                                            .at_container(px(896.0), |look| {
                                                look.overflow_y_scroll()
                                            }),
                                    )
                                    .map(|parent| {
                                        if is_notes {
                                            return parent.child(Notes::new(course, player));
                                        }
                                        parent.child(Lessons::new(course, player))
                                    }),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
    }
}
