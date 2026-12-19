use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, XIcon};

use crate::components::lib::agent_run::{format_cost, format_tokens};
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::MorphState;

use super::cells::{CellSize, StatusCell, cell_word_of};
use super::data::{CANDIDATE, EvalCase, Output, PRODUCTION, Target};
use super::session::{
    CellStatus, EvalState, Verdict, candidate_status_of, is_regression, outcome_status_of,
    verdict_of,
};

const TEXT: &str = "text-[13px] leading-relaxed";

const DECIDED_LINE: &str = "flex flex-wrap items-center gap-x-3 gap-y-1.5 transition-opacity duration-300 starting:opacity-0";

const DECIDED_WORDS: &str = "flex min-w-0 items-center gap-1.5 text-xs";

fn has_result(status: CellStatus) -> bool {
    matches!(
        status,
        CellStatus::Pass | CellStatus::Fail | CellStatus::Flaky
    )
}

/// A reply cut around the part the grader points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct MarkedParts {
    before: &'static str,
    failing: &'static str,
    after: &'static str,
}

fn marked_parts_of(text: &'static str, marked: Option<&'static str>) -> Option<MarkedParts> {
    let marked = marked?;
    let start = text.find(marked)?;
    let (before, rest) = text.split_at(start);
    let (failing, after) = rest.split_at(marked.len());
    Some(MarkedParts {
        before,
        failing,
        after,
    })
}

fn marked_text_of(text: &'static str, parts: Option<MarkedParts>, is_marked: bool) -> AnyView {
    let Some(parts) = parts else {
        return view! { <p class=TEXT>{text}</p> }.into_any();
    };
    if !is_marked {
        return view! { <p class=TEXT>{text}</p> }.into_any();
    }
    view! {
        <p class=TEXT>
            {parts.before}
            <mark class="bg-destructive/10 text-destructive-ink rounded-sm px-0.5">
                {parts.failing}
            </mark>
            {parts.after}
        </p>
    }
    .into_any()
}

#[component]
fn OutputColumn(
    target: Target,
    output: Output,
    #[prop(into)] status: Signal<CellStatus>,
) -> impl IntoView {
    let is_shown = move || has_result(status.get());
    let is_pass = move || status.get() == CellStatus::Pass;
    let shows_note = move || {
        let has_note = output.note.is_some();
        has_note && !is_pass()
    };
    let note = output.note.unwrap_or_default();
    let token_count = f64::from(output.tokens);
    let tokens = format_tokens(token_count);
    let cost = format_cost(output.cost_usd);
    let usage = StoredValue::new(format!("{tokens} tokens · {cost}"));
    let parts = marked_parts_of(output.text, output.marked);
    let marked_text = move || {
        let is_marked = !is_pass();
        marked_text_of(output.text, parts, is_marked)
    };
    let word = move || cell_word_of(status.get());

    view! {
        <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] flex min-w-0 flex-col gap-2 rounded-lg p-3">
            <p class="flex items-center gap-2 text-xs">
                <StatusCell status=status size=CellSize::Sm />
                <span class="font-medium">{target.label}</span>
                <code class="text-muted-foreground font-mono">{target.version}</code>
                <span class="text-muted-foreground ms-auto">{word}</span>
            </p>
            <Show
                when=is_shown
                fallback=|| {
                    view! {
                        <p class="text-muted-foreground text-[13px]">
                            "The reply shows here once this case has run"
                        </p>
                    }
                }
            >
                {marked_text}
                <Show when=shows_note>
                    <p class="text-muted-foreground text-xs leading-5">{note}</p>
                </Show>
                <p class="text-muted-foreground mt-auto text-xs tabular-nums">
                    {usage.get_value()}
                </p>
            </Show>
        </div>
    }
}

#[component]
fn VerdictBar(
    #[prop(into)] verdict: Signal<Option<Verdict>>,
    #[prop(into)] is_locked: Signal<bool>,
    #[prop(into)] is_accept_pressed: Signal<bool>,
    on_verdict: Callback<Verdict>,
) -> impl IntoView {
    let is_undecided = move || verdict.get().is_none();
    let is_accepted = move || verdict.get() == Some(Verdict::Accepted);
    let is_blocked = move || verdict.get() == Some(Verdict::Blocked);
    let accept_class =
        Signal::derive(move || pressed_solid_of(is_accept_pressed.get()).to_string());

    view! {
        <div class="flex flex-col gap-2">
            <Show when=is_undecided>
                <div class="flex flex-wrap items-center gap-2">
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        on_click=move |_| on_verdict.run(Verdict::Accepted)
                        class=accept_class
                    >
                        "Accept the change"
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on_click=move |_| on_verdict.run(Verdict::Blocked)
                    >
                        "Block"
                    </Button>
                    <span class="text-muted-foreground text-xs">
                        "Shipping waits for your decision"
                    </span>
                </div>
            </Show>
            <Show when=is_accepted>
                <div class=DECIDED_LINE>
                    <p class=DECIDED_WORDS>
                        <CheckIcon class="text-success-foreground size-3.5 shrink-0" />
                        "Accepted by you. The expected answer now follows v13"
                    </p>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        disabled=is_locked
                        on_click=move |_| on_verdict.run(Verdict::Blocked)
                        class="text-muted-foreground -my-1"
                    >
                        "Block instead"
                    </Button>
                </div>
            </Show>
            <Show when=is_blocked>
                <div class=DECIDED_LINE>
                    <p class=DECIDED_WORDS>
                        <XIcon class="text-destructive-ink size-3.5 shrink-0" />
                        "Blocked by you. v13 cannot ship with this reply"
                    </p>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        disabled=is_locked
                        on_click=move |_| on_verdict.run(Verdict::Accepted)
                        class="text-muted-foreground -my-1"
                    >
                        "Accept instead"
                    </Button>
                </div>
            </Show>
        </div>
    }
}

/// Both replies to one case side by side, the failing part marked, with
/// the decision a regression waits for.
#[component]
pub fn CaseDetail(
    entry: &'static EvalCase,
    #[prop(into)] state: Signal<EvalState>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_verdict: Callback<(&'static str, Verdict)>,
) -> impl IntoView {
    let id = entry.id;
    let candidate_status = Signal::derive(move || candidate_status_of(&state.get(), id));
    let is_regressed = Memo::new(move |_| is_regression(&state.get(), id));
    let verdict = Memo::new(move |_| verdict_of(&state.get(), id));
    let is_locked = Signal::derive(move || state.get().ship != MorphState::Idle);
    let is_accepted = move || verdict.get() == Some(Verdict::Accepted);
    let is_accept_pressed = Signal::derive(move || pressed.get() == Some("accept"));
    let decide = Callback::new(move |next: Verdict| on_verdict.run((id, next)));
    let production_status = outcome_status_of(entry.production.outcome);

    view! {
        <div class="@container flex flex-col gap-3">
            <div class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-xs">"Customer"</h3>
                <p class=TEXT>{entry.input}</p>
            </div>
            <div class="flex flex-col gap-1">
                <h3 class="text-muted-foreground text-xs">"Expected"</h3>
                <p class=TEXT>{entry.expected}</p>
                <Show when=is_accepted>
                    <p class="text-muted-foreground text-xs transition-opacity duration-300 starting:opacity-0">
                        "Replaced by the v13 reply when you accepted the change"
                    </p>
                </Show>
            </div>
            <div class="grid grid-cols-1 gap-2 @sm:grid-cols-2">
                <OutputColumn target=PRODUCTION output=entry.production status=production_status />
                <OutputColumn target=CANDIDATE output=entry.candidate status=candidate_status />
            </div>
            <Show when=move || is_regressed.get()>
                <VerdictBar
                    verdict=verdict
                    is_locked=is_locked
                    is_accept_pressed=is_accept_pressed
                    on_verdict=decide
                />
            </Show>
            <Badge variant=BadgeVariant::Secondary class="self-start">
                "Illustrative tokens and costs"
            </Badge>
        </div>
    }
}
