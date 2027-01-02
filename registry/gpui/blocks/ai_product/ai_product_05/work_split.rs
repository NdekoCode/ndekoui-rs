use gpui::Role;
use ndekoui_gpui::icons::UsersRoundIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::progress::number_text;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::replay_button::ReplayButton;

use super::data::{
    BLOCK_SHARE, BLOCKS, BUSYWORK_AFTER, BUSYWORK_BEFORE, CAPTION_WORDS, FLIP_COUNT, FLIPS_START,
    SECTION, WORDS_END, flip_rank_of,
};

const TICK_COUNT: i32 = 40;

const TICK_MS: i32 = 110;

const FIRST_TICK_MS: i32 = 1000;

const LOOP_AFTER_MS: i32 = 3800;

const ROUNDING_GUARD: f64 = 0.0001;

fn clamped(value: f64) -> f64 {
    let at_least_none = f64::from(0).max(value);
    f64::from(1).min(at_least_none)
}

fn tick_after_of(index: i32) -> i32 {
    if index == 0 {
        return FIRST_TICK_MS;
    }
    TICK_MS
}

const TICK_VALUES: [usize; 40] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40,
];

fn lit_words_of(progress: f64) -> f64 {
    let share = clamped(progress / WORDS_END);
    let words = share * (CAPTION_WORDS.len() as f64);
    (words + 0.5).floor()
}

fn flipped_of(progress: f64) -> f64 {
    let span = f64::from(1) - FLIPS_START;
    let since_start = progress - FLIPS_START;
    let share = clamped(since_start / span);
    let blocks = share * f64::from(FLIP_COUNT);
    (blocks + ROUNDING_GUARD).floor()
}

fn is_judgment(block_index: i32, flipped: f64) -> bool {
    if block_index >= BUSYWORK_BEFORE {
        return true;
    }
    let rank = flip_rank_of(block_index);
    let Some(rank) = rank else {
        return false;
    };
    f64::from(rank) < flipped
}

fn block_tone_of(is_judgment_block: bool) -> Look {
    if is_judgment_block {
        return Look::new().bg(theme().primary).scale_y(1.0);
    }
    Look::new()
        .bg(theme().foreground.opacity(0.16))
        .scale_y(0.7)
}

fn word_tone_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().text_color(theme().foreground);
    }
    Look::new().text_color(theme().foreground.opacity(0.25))
}

fn phase_of(flipped: f64) -> &'static str {
    if flipped == f64::from(0) {
        return "Before the agent";
    }
    if flipped >= f64::from(FLIP_COUNT) {
        return "With the agent";
    }
    "The agent takes over"
}

fn percent_label(blocks: f64) -> String {
    let share = blocks * f64::from(BLOCK_SHARE);
    let percent = (share + 0.5).floor();
    format!("{}%", number_text(percent))
}

fn shown_of(progress: Option<f64>, is_autoplaying: bool, tick: i32) -> f64 {
    if let Some(progress) = progress {
        return clamped(progress);
    }
    if is_autoplaying {
        return f64::from(tick) / f64::from(TICK_COUNT);
    }
    f64::from(1)
}

pub struct WorkSplit {
    key: Key,
    progress: Option<f64>,
    look: Option<Look>,
}

component!(WorkSplit);
ndekoui_gpui::default_new!(WorkSplit);

#[allow(dead_code)]
impl WorkSplit {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            progress: None,
            look: None,
        }
    }

    pub fn progress(mut self, progress: f64) -> Self {
        self.progress = Some(progress);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for WorkSplit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { progress, look, .. } = self;

        let caller_looks = look.unwrap_or_default();
        let tick = use_signal(window, cx, || 0);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let is_controlled = progress.is_some();
        let autoplay = use_autoplay(
            window,
            cx,
            (0..)
                .zip(TICK_VALUES.iter())
                .map(|(index, &value)| {
                    AutoplayStep::new(f64::from(tick_after_of(index)), {
                        let tick = tick.clone();
                        move || tick.set(value as i32)
                    })
                })
                .collect::<Vec<_>>(),
            AutoplayOptions::new()
                .loop_after(f64::from(LOOP_AFTER_MS))
                .on_reset({
                    let tick = tick.clone();
                    move || tick.set(0)
                })
                .enabled(!is_controlled),
        );
        let is_autoplaying = use_memo(window, cx, {
            let autoplay = autoplay.clone();
            move || autoplay.is_autoplaying()
        });
        let restart = {
            let autoplay = autoplay.clone();
            move || autoplay.restart()
        };
        let shown = shown_of(progress, is_autoplaying(), tick());
        let lit_words = lit_words_of(shown);
        let flipped = flipped_of(shown);
        let busy_blocks = f64::from(BUSYWORK_BEFORE) - flipped;
        let judgment_blocks = (BLOCKS.len() as f64) - busy_blocks;
        let phase = phase_of(flipped);
        let plays_itself = !is_controlled;
        let has_ended = !is_autoplaying();
        let can_play = !should_reduce_motion();
        let can_replay = plays_itself && has_ended && can_play;
        let before_share = percent_label(f64::from(BUSYWORK_BEFORE));
        let after_share = percent_label(f64::from(BUSYWORK_AFTER));
        let summary = format!(
            "Before the agent, {before_share} of the week is busywork. With the agent, {after_share}."
        );
        let look = cn([Look::new().container(), caller_looks]);
        let text = percent_label(busy_blocks);
        let text_2 = percent_label(judgment_blocks);
        div()
            .look(look)
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_8()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_2(),
                            )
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
                                    .child(UsersRoundIcon::new().look(Look::new().size_4()))
                                    .child(SECTION.label),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay(move |_| restart())
                                            .label("Replay"),
                                    )
                                    .child(
                                        Badge::new()
                                            .variant(BadgeVariant::Secondary)
                                            .child("Illustrative"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance()
                                    .at_container(px(672.0), |look| {
                                        look.text_3xl().line_height(rems(2.25))
                                    }),
                            )
                            .child("")
                            .children((0..).zip(CAPTION_WORDS.iter().copied()).map(
                                |(index, word)| {
                                    div()
                                        .look(cn([
                                            Look::new().transition(
                                                Moves::COLORS,
                                                300,
                                                Curve::OutStrong,
                                            ),
                                            word_tone_of(f64::from(index) < lit_words),
                                        ]))
                                        .child(format!("{word} "))
                                },
                            )),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0)),
                                    )
                                    .child(Swap::new().swap_key(phase).content(move || phase)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().h_12().gap(px(3.0)))
                                    .role(Role::Image)
                                    .aria_label(summary)
                                    .children(BLOCKS.iter().copied().map(|block_index| {
                                        div()
                                            .id(block_index)
                                            .look(cn([
                                                Look::new()
                                                    .flex_1()
                                                    .origin(0.5, 1.0)
                                                    .rounded(px(3.0))
                                                    .transition(
                                                        Moves::COLORS | Moves::MOVE,
                                                        300,
                                                        Curve::OutStrong,
                                                    ),
                                                block_tone_of(is_judgment(
                                                    block_index as i32,
                                                    flipped,
                                                )),
                                            ]))
                                            .data("aria-hidden", true)
                                    })),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().grid().grid_cols(2).gap_4().text_size(px(13.0)),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_0p5())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_2(),
                                                    )
                                                    .child(
                                                        div().look(
                                                            Look::new()
                                                                .bg(theme()
                                                                    .foreground
                                                                    .opacity(0.16))
                                                                .size_2()
                                                                .rounded(px(2.0)),
                                                        ),
                                                    )
                                                    .child("Busywork"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .w_12()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .tabular()
                                                            .whitespace_nowrap(),
                                                    )
                                                    .child(text),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .items_end()
                                                    .gap_0p5()
                                                    .text_right(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_2(),
                                                    )
                                                    .child("Judgment")
                                                    .child(
                                                        div().look(
                                                            Look::new()
                                                                .bg(theme().primary)
                                                                .size_2()
                                                                .rounded(px(2.0)),
                                                        ),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .w_12()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .tabular()
                                                            .whitespace_nowrap(),
                                                    )
                                                    .child(text_2),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(SECTION.note),
                            ),
                    ),
            )
            .child(autoplay.probe())
    }
}
