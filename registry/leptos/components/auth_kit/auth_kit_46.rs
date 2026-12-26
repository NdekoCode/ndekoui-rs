use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ClockIcon, SendIcon, XIcon};
use ndekoui_leptos::toast::{self, ToastOptions};

use crate::components::auth_kit::parts::account_kit::ENTER;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::ui::auth_card::{AuthCard, ErrorPresence, StepSwap};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::CompanyMark;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

const SEND_MS: u64 = 1000;

const MIN_REASON: usize = 10;

const VIEWER: &str = "viewer";

const EDITOR: &str = "editor";

const MARK: &str = "flex size-6 shrink-0 items-center justify-center rounded-full [&>svg]:size-3.5";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Writing,
    Sending,
    Sent,
    Approved,
    Declined,
}

fn access_segments() -> Vec<Segment> {
    vec![
        Segment::new(VIEWER, "View and comment"),
        Segment::new(EDITOR, "Edit"),
    ]
}

fn access_text_of(access: &str) -> &'static str {
    if access == EDITOR {
        return "edit";
    }
    "view and comment"
}

fn reason_problem_of(reason: &str) -> Option<String> {
    let length = reason.trim().chars().count();
    if length == 0 {
        return Some("Say why you need it, Oskar decides on that".to_string());
    }
    if length < MIN_REASON {
        return Some("A few more words help Oskar decide".to_string());
    }
    None
}

fn step_key_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => "form",
        Phase::Sent => "sent",
        Phase::Approved => "approved",
        Phase::Declined => "declined",
    }
}

fn morph_of(phase: Phase) -> MorphState {
    if phase == Phase::Sending {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn send_labels() -> MorphLabels {
    MorphLabels::new("Ask for access", "Sending", "Sent")
}

fn title_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => "Tarn & Ash is private",
        Phase::Sent => "Oskar has your request",
        Phase::Approved => "You can come in",
        Phase::Declined => "Not this time",
    }
}

fn line_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Writing | Phase::Sending => {
            "You are signed in as ines@fernhollow.example. Ask an owner to let you in."
        }
        Phase::Sent => "You get an email as soon as there is an answer.",
        Phase::Approved => "Oskar approved your request. The workspace is in your switcher.",
        Phase::Declined => "Oskar answered: this one closes on Friday, ask me for the next.",
    }
}

fn answer_title_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Approved => "Approved by Oskar Vell",
        Phase::Declined => "Declined by Oskar Vell",
        _ => "Waiting for Oskar Vell",
    }
}

fn answer_tone_of(phase: Phase) -> &'static str {
    match phase {
        Phase::Approved => "bg-success/15 text-success-foreground",
        Phase::Declined => "bg-destructive/10 text-destructive-ink",
        _ => "bg-foreground/[0.06] text-muted-foreground",
    }
}

fn answer_glyph(phase: Phase) -> AnyView {
    match phase {
        Phase::Approved => view! { <CheckIcon /> }.into_any(),
        Phase::Declined => view! { <XIcon /> }.into_any(),
        _ => view! { <ClockIcon /> }.into_any(),
    }
}

#[component]
fn Progression(
    phase: RwSignal<Phase>,
    access: RwSignal<String>,
    reason: RwSignal<String>,
) -> impl IntoView {
    let title = move || {
        let wanted = access.with(|access| access_text_of(access));
        format!("You asked to {wanted}")
    };
    view! {
        <ol class="bg-foreground/[0.03] flex flex-col gap-4 rounded-lg p-3 text-[13px]">
            <li class="flex items-start gap-3">
                <span class=cn(&[MARK, "bg-primary/10 text-primary-ink"])>
                    <SendIcon />
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-0.5 pt-0.5">
                    <span class="font-medium">{title}</span>
                    <q class="text-muted-foreground line-clamp-3 text-xs text-pretty">
                        {move || reason.get()}
                    </q>
                </div>
            </li>
            <li class="flex items-start gap-3">
                <span class=move || cn(&[MARK, answer_tone_of(phase.get())])>
                    {move || answer_glyph(phase.get())}
                </span>
                <span class="pt-0.5 font-medium">{move || answer_title_of(phase.get())}</span>
            </li>
        </ol>
    }
}

#[component]
pub fn AuthKit46() -> impl IntoView {
    let phase = RwSignal::new(Phase::Writing);
    let access = RwSignal::new(VIEWER.to_string());
    let reason = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let timeouts = use_timeouts();
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let morph = Signal::derive(move || morph_of(phase.get()));
    let reason_text = Signal::derive(move || reason.get());
    let step_key = Signal::derive(move || step_key_of(phase.get()));
    let shown_key = Memo::new(move |_| step_key_of(phase.get()));
    let send = move |_: ev::MouseEvent| {
        let problem = reason.with_untracked(|reason| reason_problem_of(reason));
        let has_problem = problem.is_some();
        error.set(problem);
        if has_problem {
            return;
        }
        phase.set(Phase::Sending);
        timeouts.schedule(move || phase.set(Phase::Sent), SEND_MS);
    };
    let show = move |next: Phase| move |_: ev::MouseEvent| phase.set(next);
    let open = move |_: ev::MouseEvent| {
        toast::message("Tarn & Ash would open here", ToastOptions::new());
    };
    let ask_again = move |_: ev::MouseEvent| {
        reason.set(String::new());
        phase.set(Phase::Writing);
    };
    let change_access = move |value: String| access.set(value);
    let change_reason = move |value: String| {
        reason.set(value);
        error.set(None);
    };
    let actions = move || {
        match shown_key.get() {
        "sent" => view! {
            <div class="flex flex-col gap-2">
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Lg
                    on_click=show(Phase::Writing)
                >
                    "Take the request back"
                </Button>
                <div class="text-muted-foreground flex flex-wrap items-center justify-center gap-1 text-xs">
                    "Answer as Oskar"
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=show(Phase::Approved)
                    >
                        "Approve"
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=show(Phase::Declined)
                    >
                        "Decline"
                    </Button>
                </div>
            </div>
        }
        .into_any(),
        "approved" => view! {
            <Button size=ButtonSize::Lg on_click=open>
                "Open Tarn & Ash"
            </Button>
        }
        .into_any(),
        _ => view! {
            <Button variant=ButtonVariant::Outline size=ButtonSize::Lg on_click=ask_again>
                "Ask again"
            </Button>
        }
        .into_any(),
    }
    };
    let form = move || {
        view! {
            <div class="flex flex-col gap-1.5 text-[13px]">
                <span class="font-medium">"What you need to do"</span>
                <Segments
                    value=access
                    segments=access_segments()
                    label="What you need to do"
                    on_value_change=change_access
                />
            </div>
            <Field invalid=has_error class="gap-0">
                <FieldLabel class="mb-1.5">"Why"</FieldLabel>
                <Textarea
                    attr:aria-label="Why"
                    attr:aria-invalid=move || has_error.get().to_string()
                    attr:placeholder="I am drawing the covers of the spring list"
                    class="min-h-20"
                    value=reason_text
                    on_value_change=change_reason
                />
                <ErrorPresence error=error />
            </Field>
            <MorphButton
                state=morph
                labels=send_labels()
                size=ButtonSize::Lg
                class="w-full"
                on_click=send
            />
        }
        .into_any()
    };
    let answered = move || {
        view! {
            <Progression phase=phase access=access reason=reason />
            {actions}
        }
        .into_any()
    };
    let content = move || match shown_key.get() {
        "form" => form(),
        _ => answered(),
    };

    view! {
        <AuthCard footer=|| {
            view! {
                <span class="flex items-center justify-center gap-2">
                    <Avatar seed="Oskar Vell" class="size-5" />
                    "Oskar Vell owns this workspace"
                </span>
            }
        }>
            <CompanyMark seed="Tarn & Ash" class="size-11 rounded-xl" />
            <StepSwap step_key=step_key>
                <div role="status" class=cn(&["flex flex-col gap-1.5", ENTER])>
                    <h2 class="text-lg font-semibold text-balance">
                        {move || title_of(phase.get())}
                    </h2>
                    <p class="text-muted-foreground text-[13px] text-pretty">
                        {move || line_of(phase.get())}
                    </p>
                </div>
                {content}
            </StepSwap>
        </AuthCard>
    }
}
