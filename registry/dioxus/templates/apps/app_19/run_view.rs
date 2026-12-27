use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{PauseIcon, PlayIcon, RotateCcwIcon, SendIcon, StopIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

use super::approval_card::ApprovalCard;
use super::marks::StepMark;
use super::model::{Desk, RunState, StepState, StepView};

const STEP: &str = "before:bg-foreground/10 relative flex gap-3 pb-5 before:absolute before:top-6 before:bottom-0 before:left-3 before:w-px before:-translate-x-1/2 last:pb-0 last:before:hidden";

const LINE: &str = "text-muted-foreground text-[13px] transition-[opacity,translate] duration-200 starting:translate-y-1 starting:opacity-0 motion-reduce:transition-none";

fn title_look_of(state: StepState) -> &'static str {
    match state {
        StepState::Ahead => "text-muted-foreground",
        StepState::Skipped => "text-muted-foreground line-through",
        _ => "",
    }
}

#[component]
fn StepRow(view: StepView, is_moving: bool) -> Element {
    let is_skipped = view.state == StepState::Skipped;
    rsx! {
        li { class: STEP,
            StepMark { state: view.state, is_moving }
            div { class: "min-w-0 flex-1 pt-0.5",
                p { class: cn(&["text-[13px] font-medium", title_look_of(view.state)]), "{view.title}" }
                for line in view.lines {
                    p { key: "{line}", class: LINE, "{line}" }
                }
                if is_skipped {
                    p { class: "text-muted-foreground text-[13px]", "Skipped, you said no" }
                }
                for (place , note) in view.notes.into_iter().enumerate() {
                    p { key: "{place}", class: "bg-foreground/[0.04] mt-2 w-fit max-w-full rounded-lg px-3 py-1.5 text-[13px] wrap-anywhere", "{note}" }
                }
            }
        }
    }
}

#[component]
fn RunTools(state: RunState, desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let is_live = matches!(state, RunState::Running | RunState::Paused);
    let is_over = matches!(state, RunState::Done | RunState::Stopped);
    rsx! {
        div { class: "flex shrink-0 items-center gap-1",
            if state == RunState::Ready {
                Button { size: ButtonSize::Sm, onclick: move |_| desk.write().toggle_pause(),
                    PlayIcon {}
                    "Start"
                }
            }
            if is_live {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    "aria-keyshortcuts": "P",
                    onclick: move |_| desk.write().toggle_pause(),
                    if state == RunState::Running {
                        PauseIcon {}
                        "Pause"
                    } else {
                        PlayIcon {}
                        "Resume"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "text-destructive-ink",
                    onclick: move |_| desk.write().stop(),
                    StopIcon {}
                    "Stop"
                }
            }
            if is_over {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    onclick: move |_| desk.write().restart(),
                    RotateCcwIcon {}
                    "Run again"
                }
            }
        }
    }
}

#[component]
fn NoteForm(desk: Signal<Desk>) -> Element {
    let mut desk = desk;
    let note = desk.read().note.clone();
    let can_note = desk.read().can_note();
    let cannot_send = !can_note || note.trim().is_empty();
    let send = move |event: FormEvent| {
        event.prevent_default();
        desk.write().send_note();
    };
    rsx! {
        form {
            onsubmit: send,
            onkeydown: move |event: KeyboardEvent| event.stop_propagation(),
            class: "flex shrink-0 gap-1.5 px-4 pt-2 pb-4 @3xl:px-6",
            Input {
                aria_label: "Add an instruction",
                placeholder: "Add an instruction to this run",
                autocomplete: "off",
                disabled: !can_note,
                value: note,
                on_value_change: move |text: String| desk.write().note = text,
            }
            Button {
                r#type: "submit",
                variant: ButtonVariant::Outline,
                size: ButtonSize::Icon,
                disabled: cannot_send,
                aria_label: "Send the instruction",
                SendIcon {}
            }
        }
    }
}

#[component]
pub fn RunView(desk: Signal<Desk>) -> Element {
    let run = desk.read().current();
    let approval = run.approval();
    let result = run.result();
    let is_moving = run.state == RunState::Running;
    let steps = 0..run.step_count();
    let views = steps.filter_map(|index| run.step_view(index));
    rsx! {
        div { class: "flex h-full min-h-0 flex-col",
            header { class: "flex shrink-0 items-start gap-3 px-4 pt-4 pb-3 @3xl:px-6 @3xl:pt-5",
                div { class: "min-w-0 flex-1",
                    h2 { class: "text-base font-semibold", "{run.title}" }
                    p { class: "text-muted-foreground text-xs tabular-nums", "{run.state.label()}, {run.progress_text()}" }
                }
                RunTools { state: run.state, desk }
            }
            div { class: "flex min-h-0 flex-1 flex-col gap-5 overflow-y-auto px-4 py-2 @3xl:px-6",
                if let Some(text) = result {
                    section { "aria-label": "Result", class: "bg-success/10 rounded-xl p-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none",
                        h3 { class: "text-sm font-medium", "Result" }
                        p { class: "mt-1 max-w-prose text-[13px]", "{text}" }
                    }
                }
                ol { "aria-label": "Steps",
                    for (index , view) in views.enumerate() {
                        StepRow { key: "{run.id}-{index}", view, is_moving }
                    }
                }
                if let Some(approval) = approval {
                    ApprovalCard { approval, desk }
                }
            }
            NoteForm { desk }
        }
    }
}
