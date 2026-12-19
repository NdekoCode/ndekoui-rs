use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::case_detail::CaseDetail;
use super::cells::{StatusCell, cell_word_of};
use super::data::{CANDIDATE, EvalCase, Outcome, PRODUCTION};
use super::session::{
    CellStatus, EvalState, Filter, Verdict, candidate_status_of, is_regression, outcome_status_of,
    verdict_of,
};

/// Moves the focus from the focused row to the row `step` away, when
/// there is one.
const MOVE_BETWEEN_ROWS: &str = r#"
const step = await dioxus.recv();
const active = document.activeElement;
const list = active?.closest("ul");
if (!list) {
  return;
}
const rows = Array.from(list.querySelectorAll("[data-case]"));
const current = rows.indexOf(active);
if (current === -1) {
  return;
}
const target = rows[current + step];
if (target) {
  target.focus();
}
"#;

const GRID: &str = "grid grid-cols-[minmax(0,1fr)_2.75rem_2.75rem] items-center gap-2";

const ROW: &str = "focus-visible:ring-ring/25 min-h-9 w-full cursor-pointer rounded-lg px-2 py-1 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RowMark {
    word: &'static str,
    variant: BadgeVariant,
}

const REGRESSION_MARK: RowMark = RowMark {
    word: "Regression",
    variant: BadgeVariant::Warning,
};

const FIXED_MARK: RowMark = RowMark {
    word: "Fixed",
    variant: BadgeVariant::Success,
};

fn verdict_mark_of(verdict: Verdict) -> RowMark {
    match verdict {
        Verdict::Accepted => RowMark {
            word: "Accepted",
            variant: BadgeVariant::Secondary,
        },
        Verdict::Blocked => RowMark {
            word: "Blocked",
            variant: BadgeVariant::Destructive,
        },
    }
}

fn empty_line_of(filter: Filter) -> &'static str {
    match filter {
        Filter::All => "No case in this suite",
        Filter::Failing => "No case is failing",
        Filter::Regressions => "No regression so far. They show here once the candidate has run",
    }
}

fn is_fixed_by(entry: &EvalCase, candidate: CellStatus) -> bool {
    let failed_before = entry.production.outcome == Outcome::Fail;
    let passes_now = candidate == CellStatus::Pass;
    failed_before && passes_now
}

fn row_mark_of(state: &EvalState, entry: &EvalCase, candidate: CellStatus) -> Option<RowMark> {
    if is_regression(state, entry.id) {
        let Some(verdict) = verdict_of(state, entry.id) else {
            return Some(REGRESSION_MARK);
        };
        return Some(verdict_mark_of(verdict));
    }
    if is_fixed_by(entry, candidate) {
        return Some(FIXED_MARK);
    }
    None
}

fn row_label_of(entry: &EvalCase, candidate: CellStatus, mark: Option<RowMark>) -> String {
    let production_status = outcome_status_of(entry.production.outcome);
    let production = cell_word_of(production_status).to_lowercase();
    let candidate_word = cell_word_of(candidate).to_lowercase();
    let summary = format!(
        "{}: production {production}, candidate {candidate_word}",
        entry.name
    );
    let Some(mark) = mark else {
        return summary;
    };
    let mark_word = mark.word.to_lowercase();
    format!("{summary}, {mark_word}")
}

fn row_tone_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-foreground/[0.05]";
    }
    "hover:bg-foreground/[0.03]"
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.985] bg-foreground/[0.07]";
    }
    ""
}

fn key_of_case(entry: &&'static EvalCase) -> &'static str {
    entry.id
}

fn step_of(key: &Key) -> i32 {
    if *key == Key::ArrowDown {
        return 1;
    }
    if *key == Key::ArrowUp {
        return -1;
    }
    0
}

#[component]
fn CaseRow(
    entry: &'static EvalCase,
    presence: PresenceRow,
    motion: PresenceMotion,
    state: EvalState,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
    on_verdict: EventHandler<(&'static str, Verdict)>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let id = entry.id;
    let candidate = candidate_status_of(&state, id);
    let mark = row_mark_of(&state, entry, candidate);
    let is_open = state.open_id == Some(id);
    let press_control = format!("case-{id}");
    let is_pressed = pressed.is_some_and(|control| control == press_control);
    let tone = row_tone_of(is_open);
    let pressed_look = pressed_quiet_of(is_pressed);
    let row_class = cn(&[GRID, ROW, tone, pressed_look]);
    let row_label = row_label_of(entry, candidate, mark);
    let production_status = outcome_status_of(entry.production.outcome);
    let detail = use_presence(is_open, motion);
    // The arrow keys walk the rows; Tab still reaches the buttons inside an
    // open case.
    let move_between_rows = move |event: KeyboardEvent| {
        let step = step_of(&event.key());
        if step == 0 {
            return;
        }
        event.prevent_default();
        let script = document::eval(MOVE_BETWEEN_ROWS);
        let _ = script.send(step);
    };

    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            button {
                r#type: "button",
                "data-case": id,
                "aria-expanded": "{is_open}",
                "aria-label": row_label,
                onclick: move |_| on_open.call(id),
                onkeydown: move_between_rows,
                class: row_class,
                span { class: "flex min-w-0 items-center gap-2",
                    span { class: "truncate text-[13px]", "{entry.name}" }
                    if let Some(shown) = mark {
                        Badge {
                            variant: shown.variant,
                            class: "transition-colors duration-300 starting:opacity-0",
                            Swap { swap_key: shown.word, "{shown.word}" }
                        }
                    }
                }
                span { class: "flex justify-center",
                    StatusCell { status: production_status }
                }
                span { class: "flex justify-center",
                    StatusCell { status: candidate }
                }
            }
            if detail.is_mounted() {
                div {
                    class: "overflow-hidden @4xl:hidden",
                    style: detail.style(),
                    "data-ndekoui-presence": detail.mark(),
                    onmounted: move |event| detail.on_mounted(event),
                    div { class: "px-2 pt-2 pb-3",
                        CaseDetail {
                            entry,
                            state,
                            pressed,
                            on_verdict,
                        }
                    }
                }
            }
        }
    }
}

/// The suite's cases with the production and candidate result of each; a
/// row opens the case under it on a narrow screen.
#[component]
pub fn CaseGrid(
    state: EvalState,
    cases: Vec<&'static EvalCase>,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
    on_show_all: EventHandler<()>,
    on_verdict: EventHandler<(&'static str, Verdict)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = row_presence_of(should_reduce_motion());
    let is_empty = cases.is_empty();
    let list = use_presence_list(&cases, key_of_case, PresenceMode::Sync);
    let rows = list.rows();
    let empty_line = empty_line_of(state.filter);
    let head_class = cn(&[GRID, "text-muted-foreground h-8 px-2 text-xs"]);

    rsx! {
        section { aria_label: "Cases", class: CARD,
            div { "aria-hidden": "true", class: head_class,
                span { "Case" }
                span { class: "text-center font-mono", "{PRODUCTION.version}" }
                span { class: "text-center font-mono", "{CANDIDATE.version}" }
            }
            ul { class: "flex flex-col",
                for row in rows {
                    CaseRow {
                        key: "{row.key}",
                        entry: row.item,
                        presence: row.presence,
                        motion: row_motion,
                        state,
                        pressed,
                        on_open,
                        on_verdict,
                    }
                }
            }
            if is_empty {
                div { class: "flex flex-col items-start gap-3 px-2 pt-1 pb-3 transition-opacity duration-300 starting:opacity-0",
                    p { class: "text-muted-foreground text-[13px]", "{empty_line}" }
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_show_all.call(()),
                        "Show all cases"
                    }
                }
            }
        }
    }
}
