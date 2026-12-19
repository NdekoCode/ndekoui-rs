use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, XIcon};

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

fn marked_text_of(text: &'static str, parts: Option<MarkedParts>, is_marked: bool) -> Element {
    let Some(parts) = parts else {
        return rsx! {
            p { class: TEXT, "{text}" }
        };
    };
    if !is_marked {
        return rsx! {
            p { class: TEXT, "{text}" }
        };
    }
    rsx! {
        p { class: TEXT,
            "{parts.before}"
            mark { class: "bg-destructive/10 text-destructive-ink rounded-sm px-0.5",
                "{parts.failing}"
            }
            "{parts.after}"
        }
    }
}

#[component]
fn OutputColumn(target: Target, output: Output, status: CellStatus) -> Element {
    let is_shown = has_result(status);
    let is_pass = status == CellStatus::Pass;
    let has_note = output.note.is_some();
    let shows_note = has_note && !is_pass;
    let note = output.note.unwrap_or_default();
    let token_count = f64::from(output.tokens);
    let tokens = format_tokens(token_count);
    let cost = format_cost(output.cost_usd);
    let parts = marked_parts_of(output.text, output.marked);
    let is_marked = !is_pass;
    let word = cell_word_of(status);

    rsx! {
        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex min-w-0 flex-col gap-2 rounded-lg p-3",
            p { class: "flex items-center gap-2 text-xs",
                StatusCell { status, size: CellSize::Sm }
                span { class: "font-medium", "{target.label}" }
                code { class: "text-muted-foreground font-mono", "{target.version}" }
                span { class: "text-muted-foreground ms-auto", "{word}" }
            }
            if is_shown {
                {marked_text_of(output.text, parts, is_marked)}
                if shows_note {
                    p { class: "text-muted-foreground text-xs leading-5", "{note}" }
                }
                p { class: "text-muted-foreground mt-auto text-xs tabular-nums",
                    "{tokens} tokens · {cost}"
                }
            }
            if !is_shown {
                p { class: "text-muted-foreground text-[13px]",
                    "The reply shows here once this case has run"
                }
            }
        }
    }
}

#[component]
fn VerdictBar(
    #[props(!optional)] verdict: Option<Verdict>,
    is_locked: bool,
    is_accept_pressed: bool,
    on_verdict: EventHandler<Verdict>,
) -> Element {
    let is_undecided = verdict.is_none();
    let is_accepted = verdict == Some(Verdict::Accepted);
    let is_blocked = verdict == Some(Verdict::Blocked);
    let accept_class = pressed_solid_of(is_accept_pressed);

    rsx! {
        div { class: "flex flex-col gap-2",
            if is_undecided {
                div { class: "flex flex-wrap items-center gap-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| on_verdict.call(Verdict::Accepted),
                        class: accept_class,
                        "Accept the change"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| on_verdict.call(Verdict::Blocked),
                        "Block"
                    }
                    span { class: "text-muted-foreground text-xs", "Shipping waits for your decision" }
                }
            }
            if is_accepted {
                div { class: DECIDED_LINE,
                    p { class: DECIDED_WORDS,
                        CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                        "Accepted by you. The expected answer now follows v13"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled: is_locked,
                        onclick: move |_| on_verdict.call(Verdict::Blocked),
                        class: "text-muted-foreground -my-1",
                        "Block instead"
                    }
                }
            }
            if is_blocked {
                div { class: DECIDED_LINE,
                    p { class: DECIDED_WORDS,
                        XIcon { class: "text-destructive-ink size-3.5 shrink-0" }
                        "Blocked by you. v13 cannot ship with this reply"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        disabled: is_locked,
                        onclick: move |_| on_verdict.call(Verdict::Accepted),
                        class: "text-muted-foreground -my-1",
                        "Accept instead"
                    }
                }
            }
        }
    }
}

/// Both replies to one case side by side, the failing part marked, with
/// the decision a regression waits for.
#[component]
pub fn CaseDetail(
    entry: &'static EvalCase,
    state: EvalState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_verdict: EventHandler<(&'static str, Verdict)>,
) -> Element {
    let id = entry.id;
    let candidate_status = candidate_status_of(&state, id);
    let is_regressed = is_regression(&state, id);
    let verdict = verdict_of(&state, id);
    let is_locked = state.ship != MorphState::Idle;
    let is_accepted = verdict == Some(Verdict::Accepted);
    let is_accept_pressed = pressed == Some("accept");
    let production_status = outcome_status_of(entry.production.outcome);
    let decide = move |next: Verdict| on_verdict.call((id, next));

    rsx! {
        div { class: "@container flex flex-col gap-3",
            div { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-xs", "Customer" }
                p { class: TEXT, "{entry.input}" }
            }
            div { class: "flex flex-col gap-1",
                h3 { class: "text-muted-foreground text-xs", "Expected" }
                p { class: TEXT, "{entry.expected}" }
                if is_accepted {
                    p { class: "text-muted-foreground text-xs transition-opacity duration-300 starting:opacity-0",
                        "Replaced by the v13 reply when you accepted the change"
                    }
                }
            }
            div { class: "grid grid-cols-1 gap-2 @sm:grid-cols-2",
                OutputColumn {
                    target: PRODUCTION,
                    output: entry.production,
                    status: production_status,
                }
                OutputColumn {
                    target: CANDIDATE,
                    output: entry.candidate,
                    status: candidate_status,
                }
            }
            if is_regressed {
                VerdictBar {
                    verdict,
                    is_locked,
                    is_accept_pressed,
                    on_verdict: decide,
                }
            }
            Badge { variant: BadgeVariant::Secondary, class: "self-start",
                "Illustrative tokens and costs"
            }
        }
    }
}
