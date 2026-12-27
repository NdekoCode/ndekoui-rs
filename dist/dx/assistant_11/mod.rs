use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CalendarIcon, CheckIcon, MailIcon, RotateCcwIcon, XIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::bubble::{Bubble, Thinking};
use self::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay};

const RUN_MS: u64 = 1_200;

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

#[component]
fn ToolIcon(index: usize) -> Element {
    if index == 0 {
        return rsx! {
            CalendarIcon {}
        };
    }
    rsx! {
        MailIcon {}
    }
}

#[component]
fn Ask(index: usize, on_allow: EventHandler<Answer>, on_refuse: EventHandler<()>) -> Element {
    let tool = &TOOLS[index];
    rsx! {
        div { role: "group", "aria-label": "Permission for {tool.name}", class: cn(&[WELL, ENTER, "flex flex-col gap-3 p-3.5 text-[13px]"]),
            p { class: "flex items-center gap-2 font-medium [&_svg]:size-4",
                ToolIcon { index }
                "{tool.action}"
            }
            dl { class: "grid grid-cols-[4.5rem_minmax(0,1fr)] gap-y-1 text-xs",
                dt { class: "text-muted-foreground", "Reads" }
                dd { "{tool.reads}" }
                dt { class: "text-muted-foreground", "Changes" }
                dd { "{tool.changes}" }
            }
            div { class: "flex flex-wrap gap-1.5",
                Button { onclick: move |_| on_allow.call(Answer::Once), "Allow once" }
                Button { variant: ButtonVariant::Outline, onclick: move |_| on_allow.call(Answer::Always), "Allow in this chat" }
                Button { variant: ButtonVariant::Ghost, onclick: move |_| on_refuse.call(()), "Do not allow" }
            }
        }
    }
}

#[component]
pub fn Assistant11() -> Element {
    let mut answers = use_signal(|| START);
    let mut chosen = use_signal(|| Answer::Once);
    let mut is_running = use_signal(|| false);
    let current = answers();
    let is_open = current.contains(&Answer::Always);

    use_delay(is_running, RUN_MS, move || {
        is_running.set(false);
        let running = answers()
            .iter()
            .position(|answer| *answer == Answer::Running);
        if let Some(index) = running {
            let next = with_answer(answers(), index, *chosen.peek());
            answers.set(next);
        }
    });

    rsx! {
        PanelCard {
            class: "max-w-lg",
            title: "Lunch with Jonas",
            hint: "The assistant asks at the moment it needs something.",
            note: "Simulated tools. Nothing is read or sent.",
            action: rsx! {
                Button {
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        is_running.set(false);
                        answers.set(START);
                    },
                    RotateCcwIcon {}
                    "Start over"
                }
            },
            div { "aria-live": "polite", class: "flex flex-col gap-3",
                Bubble { is_mine: true, "Find a moment for lunch with Jonas this week and invite him." }
                for index in 0..TOOLS.len() {
                    if is_reached(index, current) {
                        div { key: "{index}", class: "flex flex-col gap-3",
                            if current[index] == Answer::Asking {
                                Ask {
                                    index,
                                    on_allow: move |answer: Answer| {
                                        let next = with_answer(answers(), index, Answer::Running);
                                        chosen.set(answer);
                                        answers.set(next);
                                        is_running.set(true);
                                    },
                                    on_refuse: move |_| {
                                        let next = with_answer(answers(), index, Answer::Refused);
                                        answers.set(next);
                                    },
                                }
                            }
                            if current[index] == Answer::Running {
                                Thinking { label: TOOLS[index].running }
                            }
                            if is_settled(current[index]) {
                                p { class: cn(&[HINT, ENTER, "flex items-center gap-1.5 [&_svg]:size-3.5"]),
                                    if current[index] == Answer::Refused {
                                        XIcon {}
                                    } else {
                                        CheckIcon {}
                                    }
                                    {receipt_of(&TOOLS[index], current[index])}
                                }
                                Bubble { {outcome_of(&TOOLS[index], current[index])} }
                            }
                        }
                    }
                }
            }
            div { class: "flex min-h-8 flex-wrap items-center justify-between gap-2",
                span { class: HINT, {standing_line_of(current)} }
                if is_open {
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| {
                            let next = revoked(answers());
                            answers.set(next);
                        },
                        "Close it now"
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
