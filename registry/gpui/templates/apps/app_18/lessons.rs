use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ListChecksIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::audio_player::{MediaOptions, MediaPlayer};

use super::data::LESSONS;
use super::dom::show_video;
use super::model::{Course, Standing, clock_of, standing_text_of};

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_3()
        .rounded(theme().radius_lg)
        .px_2p5()
        .py_2p5()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn mark_look() -> Look {
    Look::new()
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .transition(Moves::COLORS, 200, Curve::Default)
        .svg_look(|look| look.size_3p5())
}

fn row_look_of(is_current: bool) -> Look {
    if is_current {
        return Look::new().bg(theme().foreground.opacity(0.07));
    }
    Look::new().hover(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn mark_look_of(standing: Standing) -> Look {
    match standing {
        Standing::Fresh => Look::new()
            .bg(theme().foreground.opacity(0.05))
            .text_color(theme().muted_foreground),
        Standing::Watched => Look::new()
            .bg(theme().warning.opacity(0.1))
            .text_color(theme().warning_foreground),
        Standing::Done => Look::new()
            .bg(theme().success.opacity(0.1))
            .text_color(theme().success_foreground),
    }
}

fn current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("step");
    }
    None
}

pub fn open_lesson(course: Signal<Course>, player: MediaPlayer, lesson: usize) {
    let left_at = player.position();
    course.write().open(lesson, left_at);
    let position = course.peek().position();
    let options = MediaOptions::simulated(LESSONS[lesson].duration);
    player.load(options.starting_at(position));
    show_video();
}

struct LessonRow {
    key: Key,
    index: usize,
    course: Signal<Course>,
    player: MediaPlayer,
}

component!(LessonRow);

impl LessonRow {
    #[track_caller]
    pub fn new(course: Signal<Course>, player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            index: 0,
            course,
            player,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for LessonRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            course,
            player,
            ..
        } = self;

        let lesson = LESSONS[index];
        let standing = course.read().standing(index);
        let is_current = course.read().current == index;
        let length = clock_of(lesson.duration);
        div().child(
            html::button()
                .look(cn([row_look(), row_look_of(is_current)]))
                .when_some(current_of(is_current), |parent, text| {
                    parent.aria_current(text)
                })
                .on_click(move |_| open_lesson(course, player, index))
                .child(
                    div()
                        .look(cn([mark_look(), mark_look_of(standing)]))
                        .data("aria-hidden", true)
                        .child(match standing {
                            Standing::Fresh => PlayIcon::new().into_any_element(),
                            Standing::Watched => ListChecksIcon::new().into_any_element(),
                            Standing::Done => CheckIcon::new().into_any_element(),
                        }),
                )
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1())
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .block()
                                        .truncate()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(lesson.title),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .block()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(standing_text_of(standing)),
                        ),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0))
                                .tabular(),
                        )
                        .child(length),
                ),
        )
    }
}

pub struct Lessons {
    key: Key,
    course: Signal<Course>,
    player: MediaPlayer,
}

component!(Lessons);

#[allow(dead_code)]
impl Lessons {
    #[track_caller]
    pub fn new(course: Signal<Course>, player: MediaPlayer) -> Self {
        Self {
            key: Key::here(),
            course,
            player,
        }
    }
}

impl RenderOnce for Lessons {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { course, player, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_px())
            .role(Role::List)
            .aria_label("Lessons")
            .children(
                (0..LESSONS.len())
                    .map(|index| LessonRow::new(course, player).key(index).index(index)),
            )
    }
}
