use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, CircleIcon, LoaderCircleIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

use super::data::{ADDRESS_HOST, Way, filled_count_of, tasks_of};
use super::parts::StepTitle;
use super::session::Session;

fn task_state_of(index: usize, done: usize) -> &'static str {
    if index < done {
        return "done";
    }
    if index == done {
        return "running";
    }
    "waiting"
}

fn task_class_of(state: &str) -> &'static str {
    if state == "waiting" {
        return "text-muted-foreground flex items-center gap-3 py-2.5 text-[13px] transition-colors duration-200";
    }
    "text-foreground flex items-center gap-3 py-2.5 text-[13px] transition-colors duration-200"
}

fn invited_line_of(count: usize) -> String {
    match count {
        0 => "Nobody is invited yet. You can do it from the member list.".to_string(),
        1 => "1 invitation is on its way.".to_string(),
        _ => format!("{count} invitations are on their way."),
    }
}

#[component]
pub fn PreparingStep(session: Session) -> Element {
    let tasks = tasks_of(session.way.cloned());
    let done = session.done_tasks.cloned();
    let count = tasks.len();
    let shown_done = done.min(count);
    let share = shown_done * 100 / count;
    rsx! {
        StepTitle { title: "Getting things ready", takes_focus: true, "This takes a few seconds." }
        div {
            role: "progressbar",
            aria_label: "Workspace setup",
            aria_valuemin: "0",
            aria_valuemax: "{count}",
            aria_valuenow: "{shown_done}",
            class: "bg-foreground/[0.08] h-1.5 overflow-hidden rounded-full",
            span {
                class: "bg-primary block h-full w-full origin-left rounded-full transition-[scale] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none",
                style: "scale:{share}% 1",
            }
        }
        ul { class: "bg-card hairline-ring ring-border rounded-xl px-4 py-2",
            for (index , task) in tasks.iter().copied().enumerate() {
                li { key: "{task}", class: task_class_of(task_state_of(index, done)),
                    Swap { swap_key: task_state_of(index, done).to_string(),
                        match task_state_of(index, done) {
                            "done" => rsx! {
                                CheckIcon { class: "text-success-foreground size-4" }
                            },
                            "running" => rsx! {
                                LoaderCircleIcon { class: "text-primary-ink size-4 animate-spin" }
                            },
                            _ => rsx! {
                                CircleIcon { class: "size-4 opacity-50" }
                            },
                        }
                    }
                    "{task}"
                }
            }
        }
    }
}

#[component]
pub fn DoneStep(session: Session) -> Element {
    let name = session.organisation_name();
    let slug = session.organisation_slug();
    let address = format!("{slug}.{ADDRESS_HOST}");
    let is_new = session.way.cloned() == Way::Create;
    let invited_count = filled_count_of(&session.invites.read());
    rsx! {
        StatusOrb { tone: StatusOrbTone::Success }
        StepTitle { title: "{name} is open", takes_focus: true,
            if is_new {
                "{invited_line_of(invited_count)}"
            } else {
                "The team knows you are here."
            }
        }
        div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-2 pl-3",
            span { class: "min-w-0 flex-1 truncate text-[13px]", "{address}" }
            CopyButton { text: address.clone(), label: "Copy the address" }
        }
        Button {
            variant: ButtonVariant::Outline,
            size: ButtonSize::Lg,
            class: "w-full",
            onclick: move |_| session.restart(),
            "Set up another organisation"
        }
    }
}
