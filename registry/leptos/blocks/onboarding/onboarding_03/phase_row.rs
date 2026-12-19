use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::use_presence;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::data::{Phase, PhaseId};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PhaseStatus {
    Done,
    Current,
    Upcoming,
}

const NUMBER: &str = "inline-flex size-[18px] items-center justify-center rounded-full text-[11px] leading-none font-medium tabular-nums";

const fn key_of(status: PhaseStatus) -> &'static str {
    match status {
        PhaseStatus::Done => "done",
        PhaseStatus::Current => "current",
        PhaseStatus::Upcoming => "upcoming",
    }
}

/// A summary that arrives after the first move fades in. Nothing fades when
/// the page loads.
fn arrival_of(has_moved: bool) -> &'static str {
    if has_moved {
        return "transition-opacity duration-300 starting:opacity-0";
    }
    ""
}

fn mark_view_of(status: PhaseStatus, number: usize, starts_at_rest: bool) -> AnyView {
    match status {
        PhaseStatus::Done => view! {
            <DrawnCheck
                tone=DrawnCheckTone::Success
                entrance=DrawnCheckEntrance::Draw
                pace=DrawnCheckPace::Calm
                starts_at_rest=starts_at_rest
            />
        }
        .into_any(),
        PhaseStatus::Current => {
            let class = cn(&[NUMBER, "bg-primary text-primary-foreground"]);
            view! { <span class=class>{number}</span> }.into_any()
        }
        PhaseStatus::Upcoming => {
            let class = cn(&[NUMBER, "bg-foreground/[0.06] text-muted-foreground"]);
            view! { <span class=class>{number}</span> }.into_any()
        }
    }
}

/// The number turns into a check that draws itself when its step is done.
/// A step done when the page loads shows its check at once.
#[component]
fn Marker(status: Signal<PhaseStatus>, number: usize) -> impl IntoView {
    // Effects run after mount, and never on the server.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let swap_key = Signal::derive(move || {
        let key = key_of(status.get());
        key.to_string()
    });
    let mark = move || {
        let starts_at_rest = !has_rendered.get_value();
        mark_view_of(status.get(), number, starts_at_rest)
    };
    view! {
        <Swap swap_key=swap_key class="size-[18px] shrink-0 justify-center">
            {mark}
        </Swap>
    }
}

/// One step of the setup. Done, it folds into a single line that says what
/// it left behind, with the way back to it; current, it opens under its
/// heading; upcoming, it waits in the faint ink.
#[component]
pub fn PhaseRow(
    phase: &'static Phase,
    number: usize,
    #[prop(into)] status: Signal<PhaseStatus>,
    /// The mark beside the step. The last step stays open on its result
    /// and shows its check once its run is over.
    #[prop(into)]
    marker: Signal<PhaseStatus>,
    /// What a step that is done left behind, said in one line.
    #[prop(into)]
    summary: Signal<String>,
    /// True once the session moved between steps at least once.
    #[prop(into)]
    has_moved: Signal<bool>,
    on_edit: Callback<PhaseId>,
    /// What the step asks for, while it is the current one.
    body: ViewFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_done = Signal::derive(move || status.get() == PhaseStatus::Done);
    let is_current = Signal::derive(move || status.get() == PhaseStatus::Current);
    let is_upcoming = Signal::derive(move || status.get() == PhaseStatus::Upcoming);
    let presence = use_presence(is_current, motion);
    let summary_class = move || {
        let arrival = arrival_of(has_moved.get());
        cn(&["flex min-w-0 flex-1 items-baseline gap-2", arrival])
    };
    let edit_label = format!("Edit {}", phase.label);
    let edit = move |_: ev::MouseEvent| on_edit.run(phase.id);

    view! {
        <li class="flex flex-col">
            <div class="flex min-h-10 items-center gap-3">
                <Marker status=marker number=number />
                <Show when=move || is_done.get()>
                    <p class=summary_class>
                        <span class="text-muted-foreground shrink-0 text-xs">
                            <span class="sr-only">"Done: "</span>
                            {phase.label}
                        </span>
                        <span class="min-w-0 truncate text-[13px]">{move || summary.get()}</span>
                    </p>
                </Show>
                <Show when=move || is_current.get()>
                    <h2
                        data-phase-heading="true"
                        tabindex="-1"
                        class="focus-visible:ring-ring/25 min-w-0 flex-1 rounded-sm text-sm font-medium text-balance outline-none focus-visible:ring-[3px]"
                    >
                        <span class="sr-only">"Current step: "</span>
                        {phase.title}
                    </h2>
                </Show>
                <Show when=move || is_upcoming.get()>
                    <p class="text-muted-foreground min-w-0 flex-1 truncate text-[13px]">
                        <span class="sr-only">"Upcoming: "</span>
                        {phase.title}
                    </p>
                </Show>
                <Show when=move || is_done.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        attr:aria-label=edit_label.clone()
                        on_click=edit
                        class="text-muted-foreground -me-1.5 shrink-0"
                    >
                        "Edit"
                    </Button>
                </Show>
            </div>
            <Show when=move || presence.is_mounted()>
                <div
                    class="-mx-1 overflow-hidden px-1"
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    <div class="flex flex-col gap-4 pt-0.5 pb-4 @md:ps-[1.875rem]">
                        <p class="text-muted-foreground text-xs leading-5 text-pretty">
                            {phase.lead}
                        </p>
                        {body.run()}
                    </div>
                </div>
            </Show>
        </li>
    }
}
