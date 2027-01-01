use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{MicIcon, PauseIcon, PlayIcon, RotateCcwIcon, StopIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::label::Label;

use super::parts::bubble::Thinking;
use super::parts::panel::{PanelCard, enter_look, hint_look, use_delay, use_steps, well_look};

const TICK_MS: u64 = 250;

const WRITE_MS: u64 = 1_600;

const SECONDS_PER_TICK: usize = 6;

const LAST_SECOND: usize = 180;

fn link_look() -> Look {
    Look::new()
        .text_color(theme().primary)
        .cursor_pointer()
        .rounded(theme().radius_sm)
        .text_xs()
        .line_height(rems(1.0))
        .tabular()
        .hover(|look| look.underline())
        .focus_visible(|look| look.ring(px(2.0), theme().ring.opacity(0.4)))
}

#[derive(Clone)]
struct Line {
    at: usize,
    speaker: &'static str,
    text: &'static str,
}

static LINES: [Line; 6] = [
    Line {
        at: 0,
        speaker: "Ida",
        text: "Let us settle the opening of the spring show.",
    },
    Line {
        at: 30,
        speaker: "Jonas",
        text: "The lights arrive on the ninth. I need one day to hang them.",
    },
    Line {
        at: 66,
        speaker: "Mara",
        text: "Then we open on the twelfth. I will send the invitations tomorrow.",
    },
    Line {
        at: 102,
        speaker: "Ida",
        text: "Good. Jonas, can you ask the printer for the wall labels?",
    },
    Line {
        at: 132,
        speaker: "Jonas",
        text: "Yes, by Friday.",
    },
    Line {
        at: 156,
        speaker: "Ida",
        text: "We leave the music for next week.",
    },
];

#[derive(Clone)]
struct Action {
    text: &'static str,
    owner: &'static str,
    line: usize,
}

static ACTIONS: [Action; 3] = [
    Action {
        text: "Send the invitations",
        owner: "Mara, tomorrow",
        line: 2,
    },
    Action {
        text: "Order the wall labels",
        owner: "Jonas, by Friday",
        line: 4,
    },
    Action {
        text: "Hang the lights",
        owner: "Jonas, on the tenth",
        line: 1,
    },
];

const DECISION: usize = 2;

const OPEN_POINT: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Recording,
    Paused,
    Writing,
    Done,
}

fn clock_of(second: usize) -> String {
    let minutes = second / 60;
    let rest = second % 60;
    format!("{minutes}:{rest:02}")
}

fn heard_lines_of(second: usize, phase: Phase) -> usize {
    if phase == Phase::Ready {
        return 0;
    }
    LINES.iter().filter(|line| line.at <= second).count()
}

fn line_look_of(is_source: bool) -> Look {
    let base = Look::new()
        .grid()
        .grid_columns(&[Track::Rem(2.25), Track::Fr(1.0)])
        .gap_x_2()
        .rounded(theme().radius_md)
        .px_2()
        .py_1p5()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default);
    if is_source {
        return cn([
            enter_look(),
            base,
            Look::new().bg(theme().primary.opacity(0.1)),
        ]);
    }
    cn([enter_look(), base])
}

fn is_covered(line: usize, heard: usize) -> bool {
    line < heard
}

fn covered_actions(heard: usize) -> Vec<usize> {
    let indexes = 0..ACTIONS.len();
    indexes
        .filter(|index| is_covered(ACTIONS[*index].line, heard))
        .collect()
}

fn status_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Ready => "Ready to record",
        Phase::Recording => "Recording",
        Phase::Paused => "Paused",
        Phase::Writing => "Writing the notes",
        Phase::Done => "Notes are ready",
    }
}

fn dot_look_of(phase: Phase) -> Look {
    if phase == Phase::Recording {
        return Look::new()
            .bg(theme().destructive)
            .size_2()
            .animate(Animation::Pulse)
            .rounded_full();
    }
    Look::new()
        .bg(theme().foreground.opacity(0.3))
        .size_2()
        .rounded_full()
}

fn done_line_of(done: usize, total: usize) -> String {
    let actions = count_of(total, "action", None);
    format!("{actions}, {done} done")
}

struct SourceLink {
    key: Key,
    line: usize,
    on_pick: EventHandler<usize>,
}

component!(SourceLink);

impl SourceLink {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            line: 0,
            on_pick: Callback::new(|_| {}),
        }
    }

    pub fn line(mut self, line: usize) -> Self {
        self.line = line;
        self
    }

    pub fn on_pick(mut self, on_pick: impl Fn(usize) + 'static) -> Self {
        self.on_pick = Callback::new(on_pick);
        self
    }
}

impl RenderOnce for SourceLink {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, on_pick, .. } = self;

        let time = clock_of(LINES[line].at);
        html::button()
            .look(link_look())
            .aria_label(format!("Show the source at {time}"))
            .on_click(move |_| on_pick.call(line))
            .child(time)
    }
}

pub struct Assistant03 {
    key: Key,
}

component!(Assistant03);
ndekoui_gpui::default_new!(Assistant03);

#[allow(dead_code)]
impl Assistant03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let phase = use_signal(window, cx, || Phase::Ready);
        let second = use_signal(window, cx, || 0_usize);
        let source = use_signal(window, cx, || None::<usize>);
        let done = use_signal(window, cx, || [false; 3]);
        let is_recording = use_signal(window, cx, || false);
        let is_writing = use_signal(window, cx, || false);
        let step = phase();
        let heard = heard_lines_of(second(), step);
        let actions = covered_actions(heard);
        let finished = actions.iter().filter(|index| done()[**index]).count();

        let stop = {
            let is_recording = is_recording.clone();
            let is_writing = is_writing.clone();
            let phase = phase.clone();
            move || {
                is_recording.set(false);
                phase.set(Phase::Writing);
                is_writing.set(true);
            }
        };
        use_steps(window, cx, is_recording, TICK_MS, {
            let second = second.clone();
            let stop = stop.clone();
            move || {
                let next = *second.peek() + SECONDS_PER_TICK;
                second.set(next);
                if next >= LAST_SECOND {
                    stop();
                }
            }
        });
        use_delay(window, cx, is_writing, WRITE_MS, {
            let phase = phase.clone();
            move || {
                is_writing.set(false);
                phase.set(Phase::Done);
            }
        });
        let record = {
            let is_recording = is_recording.clone();
            let phase = phase.clone();
            move || {
                phase.set(Phase::Recording);
                is_recording.set(true);
            }
        };
        let pause = {
            let phase = phase.clone();
            move |_| {
                is_recording.set(false);
                phase.set(Phase::Paused);
            }
        };
        let restart = {
            let done = done.clone();
            let second = second.clone();
            let source = source.clone();
            move |_| {
                second.set(0);
                source.set(None);
                done.set([false; 3]);
                phase.set(Phase::Ready);
            }
        };
        let pick = {
            let source = source.clone();
            move |line: usize| source.set(Some(line))
        };

        PanelCard::new()
            .look(Look::new().max_w(rems(48.0)))
            .title("Spring show, weekly meeting")
            .hint("Record, stop, and read the notes next to what was said.")
            .note("Simulated recording, played faster than real time.")
            .child(
                div()
                    .look(
                        cn([
                            well_look(),
                            Look::new().flex().flex_wrap().items_center().gap_3().p_3(),
                        ]),
                    )
                    .child(div().look(dot_look_of(step)).data("aria-hidden", true))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .role(Role::Status)
                            .child(status_of(step)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .tabular(),
                            )
                            .child(clock_of(second())),
                    )
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().gap_1p5())
                            .when(
                                step == Phase::Ready,
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .on_click({
                                                    let record = record.clone();
                                                    move |_| record()
                                                })
                                                .child(MicIcon::new())
                                                .child("Record"),
                                        )
                                },
                            )
                            .when(
                                step == Phase::Recording,
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(pause)
                                                .child(PauseIcon::new())
                                                .child("Pause"),
                                        )
                                },
                            )
                            .when(
                                step == Phase::Paused,
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .variant(ButtonVariant::Outline)
                                                .on_click(move |_| record())
                                                .child(PlayIcon::new())
                                                .child("Resume"),
                                        )
                                },
                            )
                            .when(
                                step == Phase::Recording || step == Phase::Paused,
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .on_click(move |_| stop())
                                                .child(StopIcon::new())
                                                .child("Stop"),
                                        )
                                },
                            )
                            .when(
                                step == Phase::Done,
                                |parent| {
                                    parent
                                        .child(
                                            Button::new()
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Ghost)
                                                .on_click(restart)
                                                .child(RotateCcwIcon::new())
                                                .child("Record again"),
                                        )
                                },
                            ),
                    ),
            )
            .child(
                div()
                    .look(Look::new().grid().gap_5().md(|look| look.grid_cols(2)))
                    .child(
                        div()
                            .look(Look::new().flex().min_h_56().flex_col().gap_1())
                            .role(Role::Region)
                            .aria_label("Transcript")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .px_2()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Transcript"),
                            )
                            .when(
                                heard == 0,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(cn([hint_look(), Look::new().px_2()]))
                                                .child("The words appear here while you record."),
                                        )
                                },
                            )
                            .children(
                                LINES
                                    .iter()
                                    .enumerate()
                                    .take(heard)
                                    .map(|(index, line)| {
                                        div()
                                            .id(index)
                                            .look(line_look_of(source() == Some(index)))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.25))
                                                            .tabular(),
                                                    )
                                                    .child(clock_of(line.at)),
                                            )
                                            .child(
                                                html::inline()
                                                    .look(Look::new())
                                                    .child(
                                                        div()
                                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                                            .child(format!("{} ", line.speaker)),
                                                    )
                                                    .child(line.text),
                                            )
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_3())
                            .role(Role::Region)
                            .aria_label("Notes")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Notes"),
                            )
                            .map(|parent| {
                                if step == Phase::Writing {
                                    return parent
                                        .child(Thinking::new().label("Reading the transcript"));
                                }
                                if step != Phase::Done {
                                    return parent
                                        .child(
                                            div()
                                                .look(hint_look())
                                                .child("The notes are written when you stop."),
                                        );
                                }
                                parent
                            })
                            .when(
                                step == Phase::Done,
                                |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(
                                                    cn([
                                                        enter_look(),
                                                        Look::new().flex().flex_col().gap_4().text_size(px(13.0)),
                                                    ]),
                                                )
                                                .when(
                                                    is_covered(DECISION, heard),
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().flex_col().gap_1())
                                                                    .child(div().look(hint_look()).child("Decided"))
                                                                    .child(
                                                                        html::inline()
                                                                            .child("The show opens on the twelfth. ")
                                                                            .child(SourceLink::new().line(DECISION).on_pick(pick)),
                                                                    ),
                                                            )
                                                    },
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().flex().flex_col().gap_1p5())
                                                        .child(
                                                            div()
                                                                .look(hint_look())
                                                                .child(done_line_of(finished, actions.len())),
                                                        )
                                                        .when(
                                                            actions.is_empty(),
                                                            |parent| {
                                                                parent
                                                                    .child(
                                                                        div()
                                                                            .child("Nobody took an action in this part of the meeting."),
                                                                    )
                                                            },
                                                        )
                                                        .children(
                                                            actions
                                                                .iter()
                                                                .copied()
                                                                .map(|index| {
                                                                    div()
                                                                        .id(index)
                                                                        .look(
                                                                            cn([
                                                                                well_look(),
                                                                                Look::new().flex().items_start().gap_2p5().px_3().py_2(),
                                                                            ]),
                                                                        )
                                                                        .child(
                                                                            Label::new()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .min_w_0()
                                                                                        .flex_1()
                                                                                        .items_start()
                                                                                        .line_height(relative(1.5))
                                                                                        .font_weight(FontWeight::NORMAL),
                                                                                )
                                                                                .child(
                                                                                    Checkbox::new()
                                                                                        .look(Look::new().mt_0p5())
                                                                                        .checked(done()[index])
                                                                                        .on_checked_change({
                                                                                            let done = done.clone();
                                                                                            let index = index.clone();
                                                                                            move |next: bool| done.write()[index] = next
                                                                                        }),
                                                                                )
                                                                                .child(
                                                                                    div()
                                                                                        .look(Look::new().min_w_0())
                                                                                        .child(ACTIONS[index].text)
                                                                                        .child(
                                                                                            div()
                                                                                                .look(
                                                                                                    Look::new()
                                                                                                        .text_color(theme().muted_foreground)
                                                                                                        .block()
                                                                                                        .text_xs()
                                                                                                        .line_height(rems(1.0)),
                                                                                                )
                                                                                                .child(ACTIONS[index].owner),
                                                                                        ),
                                                                                ),
                                                                        )
                                                                        .child(
                                                                            SourceLink::new().line(ACTIONS[index].line).on_pick(pick),
                                                                        )
                                                                }),
                                                        ),
                                                )
                                                .when(
                                                    is_covered(OPEN_POINT, heard),
                                                    |parent| {
                                                        parent
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().flex_col().gap_1())
                                                                    .child(div().look(hint_look()).child("Left open"))
                                                                    .child(
                                                                        html::inline()
                                                                            .child("Music for the evening. ")
                                                                            .child(SourceLink::new().line(OPEN_POINT).on_pick(pick)),
                                                                    ),
                                                            )
                                                    },
                                                ),
                                        )
                                },
                            ),
                    ),
            )
    }
}
