use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, CircleIcon, LoaderCircleIcon};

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

fn glyph_of(state: &str) -> AnyView {
    match state {
        "done" => view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any(),
        "running" => {
            view! { <LoaderCircleIcon class="text-primary-ink size-4 animate-spin" /> }.into_any()
        }
        _ => view! { <CircleIcon class="size-4 opacity-50" /> }.into_any(),
    }
}

fn task_row(index: usize, task: &'static str, done: RwSignal<usize>) -> impl IntoView {
    let state = Memo::new(move |_| task_state_of(index, done.get()));
    let state_key = Signal::derive(move || state.get().to_string());
    view! {
        <li class=move || task_class_of(state.get())>
            <Swap swap_key=state_key>{move || glyph_of(state.get())}</Swap>
            {task}
        </li>
    }
}

#[component]
pub fn PreparingStep(session: Session) -> impl IntoView {
    let tasks = tasks_of(session.way.get_untracked());
    let done = session.done_tasks;
    let count = tasks.len();
    let shown_done = Signal::derive(move || done.get().min(count));
    let bar_style = move || {
        let share = shown_done.get() * 100 / count;
        format!("scale:{share}% 1")
    };
    let rows = tasks
        .iter()
        .copied()
        .enumerate()
        .map(move |(index, task)| task_row(index, task, done));
    view! {
        <StepTitle title="Getting things ready" takes_focus=true>
            "This takes a few seconds."
        </StepTitle>
        <div
            role="progressbar"
            aria-label="Workspace setup"
            aria-valuemin="0"
            aria-valuemax=count.to_string()
            aria-valuenow=move || shown_done.get().to_string()
            class="bg-foreground/[0.08] h-1.5 overflow-hidden rounded-full"
        >
            <span
                class="bg-primary block h-full w-full origin-left rounded-full transition-[scale] duration-500 ease-(--ease-out-strong) motion-reduce:transition-none"
                style=bar_style
            ></span>
        </div>
        <ul class="bg-card hairline-ring ring-border rounded-xl px-4 py-2">
            {rows.collect_view()}
        </ul>
    }
}

#[component]
pub fn DoneStep(session: Session) -> impl IntoView {
    let name = session.organisation_name();
    let slug = session.organisation_slug();
    let address = format!("{slug}.{ADDRESS_HOST}");
    let copied_address = address.clone();
    let is_new = session.way.get_untracked() == Way::Create;
    let invited_count = session
        .invites
        .with_untracked(|invites| filled_count_of(invites));
    let line = match is_new {
        true => invited_line_of(invited_count),
        false => "The team knows you are here.".to_string(),
    };
    view! {
        <StatusOrb tone=StatusOrbTone::Success />
        <StepTitle title=format!("{name} is open") takes_focus=true>
            {line}
        </StepTitle>
        <div class="bg-foreground/[0.04] flex items-center gap-2 rounded-lg py-1.5 pr-2 pl-3">
            <span class="min-w-0 flex-1 truncate text-[13px]">{address}</span>
            <CopyButton text=copied_address label="Copy the address" />
        </div>
        <Button
            variant=ButtonVariant::Outline
            size=ButtonSize::Lg
            class="w-full"
            on_click=move |_: ev::MouseEvent| session.restart()
        >
            "Set up another organisation"
        </Button>
    }
}
