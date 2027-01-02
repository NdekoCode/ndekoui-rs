use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronDownIcon, FileTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_follow_bottom::{FollowBottomOptions, use_follow_bottom};
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::words::count_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::spinner::Spinner;
use crate::components::ui::streamed_text::StreamedText;

use super::data::{MEMO, MEMO_TITLE, RECEIVERS, memo_words};
use super::session::{Stage, WORD_MS};
use super::share_request::people_of;

fn keycap_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn section_toggle_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .flex()
        .h_8()
        .flex_1()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_md)
        .px_1p5()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn chevron_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_3p5()
        .flex_shrink_0()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn status_of(stage: Stage, sections_started: usize, sections_done: usize) -> String {
    if sections_started == 0 {
        return "Written while the agent reads".to_string();
    }
    let is_writing = sections_started > sections_done;
    if is_writing {
        let writing_index = sections_started - 1;
        let section = &MEMO[writing_index];
        return format!("Writing {}", section.heading);
    }
    let is_complete = sections_done == MEMO.len();
    if !is_complete {
        return "Reading the next source".to_string();
    }
    if stage == Stage::Shared {
        let people = people_of(RECEIVERS.len());
        return format!("Shared with {people}");
    }
    let words = count_of(memo_words(), "word", None);
    format!("Draft ready, {words}")
}

fn chevron_turn_of(is_folded: bool) -> Look {
    if is_folded {
        return Look::new().rotate(-90.0);
    }
    Look::new().rotate(0.0)
}

fn is_pressed_in(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("section-{id}");
    pressed == Some(press_key.as_str())
}

struct SectionBlock {
    key: Key,
    index: usize,
    is_streaming: bool,
    is_folded: bool,
    is_pressed: bool,
    is_active: bool,
    on_toggle: EventHandler<&'static str>,
}

component!(SectionBlock);

impl SectionBlock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            is_streaming: false,
            is_folded: false,
            is_pressed: false,
            is_active: false,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_folded(mut self, is_folded: bool) -> Self {
        self.is_folded = is_folded;
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for SectionBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            is_streaming,
            is_folded,
            is_pressed,
            is_active,
            on_toggle,
            ..
        } = self;

        let body_id = use_id(window, cx);
        let section = &MEMO[index];
        let id = section.id;
        let toggle_look = cn([section_toggle_look(), pressed_quiet_of(is_pressed)]);
        let own_chevron_look = cn([chevron_look(), chevron_turn_of(is_folded)]);

        div()
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .transition(Moves::OPACITY, 300, Curve::Default)
                    .starting(|look| look.opacity(0.0)),
            )
            .child(
                div().look(Look::new().flex()).child(
                    html::button()
                        .look(toggle_look)
                        .aria_expanded(!is_folded)
                        .on_click(move |_| on_toggle.call(id))
                        .child(ChevronDownIcon::new().look(own_chevron_look))
                        .child(section.heading),
                ),
            )
            .child(
                Fold::new().open(!is_folded).id(body_id).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().foreground.opacity(0.85))
                                .pl_5()
                                .pb_2()
                                .text_size(px(13.0))
                                .line_height(relative(1.625)),
                        )
                        .child(
                            StreamedText::new()
                                .text(section.text)
                                .is_streaming(is_streaming)
                                .is_active(is_active)
                                .word_ms(WORD_MS),
                        ),
                ),
            )
    }
}

pub struct MemoPanel {
    key: Key,
    stage: Stage,
    sections_started: usize,
    sections_done: usize,
    folded_sections: Vec<&'static str>,
    step_in_progress: Option<&'static str>,
    pressed: Option<&'static str>,
    is_active: bool,
    on_toggle_section: EventHandler<&'static str>,
    look: Look,
}

component!(MemoPanel);

#[allow(dead_code)]
impl MemoPanel {
    #[track_caller]
    pub fn new(stage: Stage, folded_sections: Vec<&'static str>) -> Self {
        Self {
            key: Key::here(),
            stage,
            sections_started: 0,
            sections_done: 0,
            folded_sections,
            step_in_progress: None,
            pressed: None,
            is_active: false,
            on_toggle_section: Callback::new(|_| {}),
            look: Look::new(),
        }
    }

    pub fn sections_started(mut self, sections_started: usize) -> Self {
        self.sections_started = sections_started;
        self
    }

    pub fn sections_done(mut self, sections_done: usize) -> Self {
        self.sections_done = sections_done;
        self
    }

    pub fn step_in_progress(mut self, step_in_progress: Option<&'static str>) -> Self {
        self.step_in_progress = step_in_progress;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn on_toggle_section(mut self, on_toggle_section: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle_section = Callback::new(on_toggle_section);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for MemoPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            stage,
            sections_started,
            sections_done,
            folded_sections,
            step_in_progress,
            pressed,
            is_active,
            on_toggle_section,
            look,
            ..
        } = self;

        let follow = use_follow_bottom(window, cx, FollowBottomOptions::default());
        let status = status_of(stage, sections_started, sections_done);
        let is_empty = sections_started == 0;
        let looks = cn([Look::new().flex().min_h_0().flex_col().gap_3(), look]);
        let started = MEMO.iter().take(sections_started);
        let sections = started.enumerate();

        div()
            .look(looks)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(
                        div()
                            .look(keycap_look())
                            .data("aria-hidden", true)
                            .child(FileTextIcon::new().look(Look::new().size_3p5())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(MEMO_TITLE),
                            )
                            .child(
                                Swap::new()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .swap_key(status.clone())
                                    .content(move || status.clone()),
                            ),
                    ),
            )
            .when_some(
                step_in_progress,
                |parent, step| {
                    parent
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .bg(theme().foreground.opacity(0.04))
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .h_8()
                                        .flex_shrink_0()
                                        .items_center()
                                        .gap_2()
                                        .overflow_hidden()
                                        .rounded(theme().radius_lg)
                                        .px_2p5()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(
                                    Spinner::new()
                                        .look(Look::new().svg_look(|look| look.size_3p5()))
                                        .data("aria-hidden", true),
                                )
                                .child(Swap::new().swap_key(step).content(move || step)),
                        )
                },
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_neg_1p5()
                            .min_h_0()
                            .flex_1()
                            .overflow_y_scroll()
                            .px_1p5(),
                    )
                    .track_scroll(&follow.handle())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_1())
                            .when(
                                is_empty,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_size(px(13.0))
                                                        .line_height(relative(1.625)),
                                                )
                                                .child(
                                                    "Nothing written yet. Each section appears here as the agent reads the source it comes from.",
                                                ),
                                        )
                                },
                            )
                            .children(
                                sections
                                    .map(|(index, section)| {
                                        SectionBlock::new()
                                            .key(section.id)
                                            .index(index)
                                            .is_streaming(index >= sections_done)
                                            .is_folded(folded_sections.contains(&section.id))
                                            .is_pressed(is_pressed_in(pressed, section.id))
                                            .is_active(is_active)
                                            .on_toggle({
                                                let on_toggle_section = on_toggle_section.clone();
                                                move |event| on_toggle_section.call(event)
                                            })
                                    }),
                            ),
                    )
                    .child(follow.probe()),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_shrink_0().items_center().gap_2())
                    .child(
                        Badge::new()
                            .variant(BadgeVariant::Secondary)
                            .child("Illustrative figures"),
                    ),
            )
    }
}
