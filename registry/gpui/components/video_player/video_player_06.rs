use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CircleCheckIcon, LockIcon, PlayIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::media_clock::format_clock;
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::ui::button::Button;
use crate::components::ui::progress::Progress;
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};

use super::parts::control_row::{ControlRow, card_look};
use super::parts::scene::{Scene, SceneKind};

const LESSON_COUNT: usize = 5;

const LAST: usize = LESSON_COUNT - 1;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Lesson {
    title: &'static str,
    duration: f64,
    scene: SceneKind,
}

type Progression = [bool; LESSON_COUNT];

const LESSONS: [Lesson; LESSON_COUNT] = [
    Lesson {
        title: "What a tide table tells you",
        duration: 42_000.0,
        scene: SceneKind::Coast,
    },
    Lesson {
        title: "Reading heights and hours",
        duration: 36_000.0,
        scene: SceneKind::Lesson,
    },
    Lesson {
        title: "Wind against tide",
        duration: 51_000.0,
        scene: SceneKind::Balloon,
    },
    Lesson {
        title: "Entering a harbour at night",
        duration: 47_000.0,
        scene: SceneKind::Harbour,
    },
    Lesson {
        title: "Plan your own crossing",
        duration: 64_000.0,
        scene: SceneKind::Lesson,
    },
];

const STARTING_PROGRESS: Progression = [true, false, false, false, false];

fn root_look() -> Look {
    Look::new().container().w_full().max_w(rems(56.0)).p_3()
}

fn grid_look() -> Look {
    Look::new().grid().gap_4().at_container(px(672.0), |look| {
        look.grid_columns(&[Track::Fr(1.0), Track::Rem(17.0)])
    })
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_center()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .px_2()
        .py_2()
        .text_left()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .enabled(|look| look.hover(|look| look.bg(theme().foreground.opacity(0.04))))
        .disabled(|look| look.opacity(0.5))
}

fn current_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .font_weight(FontWeight::MEDIUM)
        .enabled(|look| look.hover(|look| look.bg(theme().primary.opacity(0.1))))
}

fn row_look_of(is_current: bool) -> Look {
    if is_current {
        return current_row_look();
    }
    Look::new()
}

fn is_locked(index: usize, done: Progression) -> bool {
    let is_last = index == LAST;
    let earlier = done.iter().take(LAST);
    let has_done_rest = earlier.copied().all(|is_done| is_done);
    is_last && !has_done_rest
}

fn done_count_of(done: Progression) -> usize {
    done.into_iter().filter(|is_done| *is_done).count()
}

fn with_done(mut done: Progression, index: usize) -> Progression {
    if let Some(slot) = done.get_mut(index) {
        *slot = true;
    }
    done
}

fn next_lesson_of(done: Progression) -> Option<usize> {
    done.iter().position(|is_done| !is_done)
}

fn options_of(index: usize) -> MediaOptions {
    MediaOptions::simulated(LESSONS[index].duration)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowState {
    Done,
    Open,
    Locked,
}

fn row_state_of(index: usize, done: Progression) -> RowState {
    if done[index] {
        return RowState::Done;
    }
    if is_locked(index, done) {
        return RowState::Locked;
    }
    RowState::Open
}

fn state_words_of(state: RowState) -> &'static str {
    match state {
        RowState::Done => "Finished",
        RowState::Open => "Not finished",
        RowState::Locked => "Opens after the other lessons",
    }
}

fn row_glyph_of(state: RowState) -> AnyElement {
    match state {
        RowState::Done => CircleCheckIcon::new()
            .look(
                Look::new()
                    .text_color(theme().success_foreground)
                    .size_4()
                    .flex_shrink_0(),
            )
            .into_any_element(),
        RowState::Open => PlayIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .flex_shrink_0(),
            )
            .into_any_element(),
        RowState::Locked => LockIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .flex_shrink_0(),
            )
            .into_any_element(),
    }
}

pub struct VideoPlayer06 {
    key: Key,
}

component!(VideoPlayer06);
ndekoui_gpui::default_new!(VideoPlayer06);

#[allow(dead_code)]
impl VideoPlayer06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, options_of(1));
        let current = use_signal(window, cx, || 1_usize);
        let done = use_signal(window, cx, || STARTING_PROGRESS);
        let lesson = LESSONS[current()];
        let count = done_count_of(done());
        let open_lesson = {
            let current = current.clone();
            let player = player.clone();
            move |index: usize| {
                current.set(index);
                player.load(options_of(index));
                player.play();
            }
        };
        use_effect(window, cx, {
            let current = current.clone();
            let done = done.clone();
            let player = player.clone();
            move || {
                if player.has_ended() {
                    let index = *current.peek();
                    let next = with_done(*done.peek(), index);
                    done.set(next);
                }
            }
        });
        div().look(cn([card_look(), root_look()])).child(
            div()
                .look(grid_look())
                .child(
                    div()
                        .look(Look::new().min_w_0())
                        .child(
                            VideoPlayer::new()
                                .look(Look::new().rounded(theme().radius_lg))
                                .player(player)
                                .label(lesson.title)
                                .child(
                                    VideoStage::new()
                                        .player(player)
                                        .child(Scene::new(lesson.scene).time(player.position())),
                                )
                                .child(
                                    VideoControls::new()
                                        .player(player)
                                        .child(
                                            MediaSeekBar::new()
                                                .player(player)
                                                .label("Seek in the lesson"),
                                        )
                                        .child(
                                            ControlRow::new(player)
                                                .child(SpeedButton::new().player(player)),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .min_h_12()
                                        .flex_wrap()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .pt_3(),
                                )
                                .child(
                                    div()
                                        .look(Look::new().min_w_0())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .truncate()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child(lesson.title),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(format!(
                                                    "Lesson {} of {LESSON_COUNT}",
                                                    current() + 1
                                                )),
                                        ),
                                )
                                .when(player.has_ended(), |parent| {
                                    parent.map(|parent| {
                                        if let Some(next) = next_lesson_of(done()) {
                                            return parent.child(
                                                Button::new()
                                                    .r#type("button")
                                                    .on_click(move |_| open_lesson(next))
                                                    .child("Start the next lesson"),
                                            );
                                        }
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().success_foreground)
                                                        .text_size(px(13.0))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Course finished"),
                                        )
                                    })
                                }),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_col().gap_3())
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_2().px_2())
                                .child(
                                    div()
                                        .look(Look::new().flex().items_baseline().justify_between())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_sm()
                                                        .line_height(rems(1.25))
                                                        .font_weight(FontWeight::MEDIUM),
                                                )
                                                .child("Tides for beginners"),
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
                                                .child(format!(
                                                    "{count} of {LESSON_COUNT} finished"
                                                )),
                                        ),
                                )
                                .child(
                                    Progress::new()
                                        .value(count as f64)
                                        .max(LESSON_COUNT as f64)
                                        .aria_label("Lessons finished"),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().flex_col().gap_0p5())
                                .role(Role::List)
                                .children(LESSONS.into_iter().enumerate().map(|(index, item)| {
                                    div().id(item.title).child(
                                        html::button()
                                            .look(cn([row_look(), row_look_of(index == current())]))
                                            .disabled(is_locked(index, done()))
                                            .when(index == current(), |parent| {
                                                parent.aria_current("true")
                                            })
                                            .on_click({
                                                let index = index.clone();
                                                let open_lesson = open_lesson.clone();
                                                move |_| open_lesson(index)
                                            })
                                            .child(row_glyph_of(row_state_of(index, done())))
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1().truncate())
                                                    .child(item.title),
                                            )
                                            .child(
                                                div().look(Look::new().sr_only()).child(
                                                    state_words_of(row_state_of(index, done())),
                                                ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .font_weight(FontWeight::NORMAL)
                                                            .tabular(),
                                                    )
                                                    .child(format_clock(item.duration)),
                                            ),
                                    )
                                })),
                        )
                        .when(is_locked(LAST, done()), |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("The last lesson opens once the others are finished"),
                            )
                        }),
                ),
        )
    }
}
