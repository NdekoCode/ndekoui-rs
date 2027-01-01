use gpui::Role;
use ndekoui_gpui::icons::{CalendarIcon, CheckIcon, MailIcon, RotateCcwIcon, XIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{PanelCard, enter_look, hint_look, use_delay, well_look};

const RUN_MS: u64 = 1_200;

#[derive(Clone)]
struct Tool {
    name: &'static str,
    action: &'static str,
    reads: &'static str,
    changes: &'static str,
    running: &'static str,
    done: &'static str,
    refused: &'static str,
}

static TOOLS: [Tool; 2] = [
    Tool {
        name: "Calendar",
        action: "Read your calendar for this week",
        reads: "Titles and times, from Monday to Friday",
        changes: "Nothing",
        running: "Reading the calendar",
        done: "You are free on Thursday from 12:30 to 15:00.",
        refused: "Then tell me a time that suits you, and I will write the message.",
    },
    Tool {
        name: "Email",
        action: "Send one email to jonas@berg.example",
        reads: "Jonas's address in your contacts",
        changes: "One message leaves from your address",
        running: "Sending the email",
        done: "Sent. Jonas is invited on Thursday at 13:00.",
        refused: "Nothing was sent. The text stays here if you want to copy it: Thursday at 13:00, at the workshop?",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Asking,
    Running,
    Once,
    Always,
    Refused,
}

const START: [Answer; 2] = [Answer::Asking; 2];

fn is_settled(answer: Answer) -> bool {
    matches!(answer, Answer::Once | Answer::Always | Answer::Refused)
}

fn is_reached(index: usize, answers: [Answer; 2]) -> bool {
    if index == 0 {
        return true;
    }
    is_settled(answers[index - 1])
}

fn receipt_of(tool: &Tool, answer: Answer) -> String {
    match answer {
        Answer::Always => format!("{}: allowed for this chat", tool.name),
        Answer::Refused => format!("{}: not allowed", tool.name),
        _ => format!("{}: allowed once", tool.name),
    }
}

fn outcome_of(tool: &Tool, answer: Answer) -> &'static str {
    if answer == Answer::Refused {
        return tool.refused;
    }
    tool.done
}

fn with_answer(answers: [Answer; 2], index: usize, answer: Answer) -> [Answer; 2] {
    let mut next = answers;
    next[index] = answer;
    next
}

fn standing_line_of(answers: [Answer; 2]) -> &'static str {
    let has_standing = answers.contains(&Answer::Always);
    if has_standing {
        return "One permission stays open until this chat ends.";
    }
    "No permission stays open."
}

fn revoked(answers: [Answer; 2]) -> [Answer; 2] {
    answers.map(|answer| match answer {
        Answer::Always => Answer::Once,
        other => other,
    })
}

struct ToolIcon {
    key: Key,
    index: usize,
}

component!(ToolIcon);

impl ToolIcon {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }
}

impl RenderOnce for ToolIcon {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { index, .. } = self;

        if index == 0 {
            return CalendarIcon::new().into_any_element();
        }
        MailIcon::new().into_any_element()
    }
}

struct Ask {
    key: Key,
    index: usize,
    on_allow: EventHandler<Answer>,
    on_refuse: EventHandler<()>,
}

component!(Ask);

impl Ask {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            on_allow: Callback::new(|_| {}),
            on_refuse: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn on_allow(mut self, on_allow: impl Fn(Answer) + 'static) -> Self {
        self.on_allow = Callback::new(on_allow);
        self
    }

    pub fn on_refuse(mut self, on_refuse: impl Fn(()) + 'static) -> Self {
        self.on_refuse = Callback::new(on_refuse);
        self
    }
}

impl RenderOnce for Ask {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            on_allow,
            on_refuse,
            ..
        } = self;

        let tool = &TOOLS[index];
        div()
            .look(cn([
                well_look(),
                enter_look(),
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .p_3p5()
                    .text_size(px(13.0)),
            ]))
            .role(Role::Group)
            .aria_label(format!("Permission for {}", tool.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .font_weight(FontWeight::MEDIUM)
                            .svg_look(|look| look.size_4()),
                    )
                    .child(ToolIcon::new().index(index))
                    .child(tool.action),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .grid()
                            .grid_columns(&[Track::Rem(4.5), Track::Fr(1.0)])
                            .gap_y_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Reads"),
                    )
                    .child(div().child(tool.reads))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child("Changes"),
                    )
                    .child(div().child(tool.changes)),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .child(
                        Button::new()
                            .on_click({
                                let on_allow = on_allow.clone();
                                move |_| on_allow.call(Answer::Once)
                            })
                            .child("Allow once"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .on_click(move |_| on_allow.call(Answer::Always))
                            .child("Allow in this chat"),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .on_click(move |_| on_refuse.call(()))
                            .child("Do not allow"),
                    ),
            )
    }
}

pub struct Assistant11 {
    key: Key,
}

component!(Assistant11);
ndekoui_gpui::default_new!(Assistant11);

#[allow(dead_code)]
impl Assistant11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Assistant11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let answers = use_signal(window, cx, || START);
        let chosen = use_signal(window, cx, || Answer::Once);
        let is_running = use_signal(window, cx, || false);
        let current = answers();
        let is_open = current.contains(&Answer::Always);

        use_delay(window, cx, is_running, RUN_MS, {
            let answers = answers.clone();
            let chosen = chosen.clone();
            let is_running = is_running.clone();
            move || {
                is_running.set(false);
                let running = answers()
                    .iter()
                    .position(|answer| *answer == Answer::Running);
                if let Some(index) = running {
                    let next = with_answer(answers(), index, *chosen.peek());
                    answers.set(next);
                }
            }
        });

        PanelCard::new()
            .look(Look::new().max_w(rems(32.0)))
            .title("Lunch with Jonas")
            .hint("The assistant asks at the moment it needs something.")
            .note("Simulated tools. Nothing is read or sent.")
            .action(
                Button::new()
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click({
                        let answers = answers.clone();
                        let is_running = is_running.clone();
                        move |_| {
                            is_running.set(false);
                            answers.set(START);
                        }
                    })
                    .child(RotateCcwIcon::new())
                    .child("Start over")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        Bubble::new()
                            .is_mine(true)
                            .child("Find a moment for lunch with Jonas this week and invite him."),
                    )
                    .children((0..TOOLS.len()).filter_map(|index| {
                        (is_reached(index, current)).then(|| {
                            div()
                                .id(index)
                                .look(Look::new().flex().flex_col().gap_3())
                                .when(current[index] == Answer::Asking, |parent| {
                                    parent.child(
                                        Ask::new()
                                            .index(index)
                                            .on_allow({
                                                let answers = answers.clone();
                                                let chosen = chosen.clone();
                                                let index = index.clone();
                                                let is_running = is_running.clone();
                                                move |answer: Answer| {
                                                    let next = with_answer(
                                                        answers(),
                                                        index,
                                                        Answer::Running,
                                                    );
                                                    chosen.set(answer);
                                                    answers.set(next);
                                                    is_running.set(true);
                                                }
                                            })
                                            .on_refuse({
                                                let answers = answers.clone();
                                                let index = index.clone();
                                                move |_| {
                                                    let next = with_answer(
                                                        answers(),
                                                        index,
                                                        Answer::Refused,
                                                    );
                                                    answers.set(next);
                                                }
                                            }),
                                    )
                                })
                                .when(current[index] == Answer::Running, |parent| {
                                    parent.child(Thinking::new().label(TOOLS[index].running))
                                })
                                .when(is_settled(current[index]), |parent| {
                                    parent
                                        .child(
                                            div()
                                                .look(cn([
                                                    hint_look(),
                                                    enter_look(),
                                                    Look::new()
                                                        .flex()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .svg_look(|look| look.size_3p5()),
                                                ]))
                                                .map(|parent| {
                                                    if current[index] == Answer::Refused {
                                                        return parent.child(XIcon::new());
                                                    }
                                                    parent.child(CheckIcon::new())
                                                })
                                                .child(receipt_of(&TOOLS[index], current[index])),
                                        )
                                        .child(
                                            Bubble::new()
                                                .child(outcome_of(&TOOLS[index], current[index])),
                                        )
                                })
                        })
                    })),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_8()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_2(),
                    )
                    .child(div().look(hint_look()).child(standing_line_of(current)))
                    .when(is_open, |parent| {
                        parent.child(
                            Button::new()
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Outline)
                                .on_click(move |_| {
                                    let next = revoked(answers());
                                    answers.set(next);
                                })
                                .child("Close it now"),
                        )
                    }),
            )
    }
}
