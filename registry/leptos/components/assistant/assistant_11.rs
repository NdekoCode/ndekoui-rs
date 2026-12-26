use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CalendarIcon, CheckIcon, MailIcon, RotateCcwIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::bubble::{Bubble, Thinking};
use super::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay};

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

fn tool_icon(index: usize) -> AnyView {
    if index == 0 {
        return view! { <CalendarIcon /> }.into_any();
    }
    view! { <MailIcon /> }.into_any()
}

#[component]
fn Ask(
    index: usize,
    #[prop(into)] on_allow: Callback<Answer>,
    #[prop(into)] on_refuse: Callback<()>,
) -> impl IntoView {
    let tool = &TOOLS[index];
    let allow_once = move |_: ev::MouseEvent| on_allow.run(Answer::Once);
    let allow_always = move |_: ev::MouseEvent| on_allow.run(Answer::Always);
    let refuse = move |_: ev::MouseEvent| on_refuse.run(());
    view! {
        <div
            role="group"
            aria-label=format!("Permission for {}", tool.name)
            class=cn(&[WELL, ENTER, "flex flex-col gap-3 p-3.5 text-[13px]"])
        >
            <p class="flex items-center gap-2 font-medium [&_svg]:size-4">
                {tool_icon(index)} {tool.action}
            </p>
            <dl class="grid grid-cols-[4.5rem_minmax(0,1fr)] gap-y-1 text-xs">
                <dt class="text-muted-foreground">"Reads"</dt>
                <dd>{tool.reads}</dd>
                <dt class="text-muted-foreground">"Changes"</dt>
                <dd>{tool.changes}</dd>
            </dl>
            <div class="flex flex-wrap gap-1.5">
                <Button on_click=allow_once>"Allow once"</Button>
                <Button variant=ButtonVariant::Outline on_click=allow_always>
                    "Allow in this chat"
                </Button>
                <Button variant=ButtonVariant::Ghost on_click=refuse>
                    "Do not allow"
                </Button>
            </div>
        </div>
    }
}

fn settled_view(index: usize, answer: Answer) -> impl IntoView {
    let tool = &TOOLS[index];
    let icon = match answer {
        Answer::Refused => view! { <XIcon /> }.into_any(),
        _ => view! { <CheckIcon /> }.into_any(),
    };
    view! {
        <p class=cn(&[HINT, ENTER, "flex items-center gap-1.5 [&_svg]:size-3.5"])>
            {icon} {receipt_of(tool, answer)}
        </p>
        <Bubble>{outcome_of(tool, answer)}</Bubble>
    }
}

#[component]
pub fn Assistant11() -> impl IntoView {
    let answers = RwSignal::new(START);
    let chosen = RwSignal::new(Answer::Once);
    let is_running = RwSignal::new(false);
    let is_open = move || answers.get().contains(&Answer::Always);

    use_delay(is_running, RUN_MS, move || {
        is_running.set(false);
        let current = answers.get_untracked();
        let running = current.iter().position(|answer| *answer == Answer::Running);
        if let Some(index) = running {
            let next = with_answer(current, index, chosen.get_untracked());
            answers.set(next);
        }
    });

    let start_over = move |_: ev::MouseEvent| {
        is_running.set(false);
        answers.set(START);
    };
    let close = move |_: ev::MouseEvent| {
        let next = revoked(answers.get_untracked());
        answers.set(next);
    };
    let step_view = move |index: usize| {
        let answer = Memo::new(move |_| answers.get()[index]);
        let allow = move |picked: Answer| {
            let next = with_answer(answers.get_untracked(), index, Answer::Running);
            chosen.set(picked);
            answers.set(next);
            is_running.set(true);
        };
        let refuse = move |()| {
            let next = with_answer(answers.get_untracked(), index, Answer::Refused);
            answers.set(next);
        };
        let content = move || match answer.get() {
            Answer::Asking => {
                view! { <Ask index=index on_allow=allow on_refuse=refuse /> }.into_any()
            }
            Answer::Running => view! { <Thinking label=TOOLS[index].running /> }.into_any(),
            settled => settled_view(index, settled).into_any(),
        };
        view! {
            <Show when=move || is_reached(index, answers.get())>
                <div class="flex flex-col gap-3">{content}</div>
            </Show>
        }
    };
    let steps = (0..TOOLS.len()).map(step_view);

    view! {
        <PanelCard
            class="max-w-lg"
            title="Lunch with Jonas"
            hint="The assistant asks at the moment it needs something."
            note="Simulated tools. Nothing is read or sent."
            action=move || {
                view! {
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        on_click=start_over
                    >
                        <RotateCcwIcon />
                        "Start over"
                    </Button>
                }
            }
        >
            <div aria-live="polite" class="flex flex-col gap-3">
                <Bubble is_mine=true>
                    "Find a moment for lunch with Jonas this week and invite him."
                </Bubble>
                {steps.collect_view()}
            </div>
            <div class="flex min-h-8 flex-wrap items-center justify-between gap-2">
                <span class=HINT>{move || standing_line_of(answers.get())}</span>
                <Show when=is_open>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=close
                    >
                        "Close it now"
                    </Button>
                </Show>
            </div>
        </PanelCard>
    }
}
