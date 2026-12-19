use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, NodeList};
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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

const GRID: &str = "grid grid-cols-[minmax(0,1fr)_2.75rem_2.75rem] items-center gap-2";

const ROW: &str = "focus-visible:ring-ring/25 min-h-9 w-full cursor-pointer rounded-lg px-2 py-1 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col rounded-xl p-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ROW_SELECTOR: &str = "[data-case]";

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

fn mark_variant_of(mark: Option<RowMark>) -> BadgeVariant {
    let Some(mark) = mark else {
        return BadgeVariant::Secondary;
    };
    mark.variant
}

fn mark_word_of(mark: Option<RowMark>) -> &'static str {
    let Some(mark) = mark else {
        return "";
    };
    mark.word
}

fn key_of_case(entry: &&'static EvalCase) -> &'static str {
    entry.id
}

fn step_of(key: &str) -> i64 {
    if key == "ArrowDown" {
        return 1;
    }
    if key == "ArrowUp" {
        return -1;
    }
    0
}

/// The place of the focused row among `rows`, if a row has the focus.
fn index_of_active(rows: &NodeList, active: &Element) -> Option<u32> {
    for index in 0..rows.length() {
        let Some(row) = rows.item(index) else {
            continue;
        };
        if row.is_same_node(Some(active)) {
            return Some(index);
        }
    }
    None
}

/// The arrow keys walk the rows; Tab still reaches the buttons inside an
/// open case.
fn move_between_rows(event: ev::KeyboardEvent) {
    let key = event.key();
    let step = step_of(&key);
    if step == 0 {
        return;
    }
    let Some(target) = event.current_target() else {
        return;
    };
    let Ok(list) = target.dyn_into::<Element>() else {
        return;
    };
    let Ok(rows) = list.query_selector_all(ROW_SELECTOR) else {
        return;
    };
    let Some(active) = document().active_element() else {
        return;
    };
    let Some(current) = index_of_active(&rows, &active) else {
        return;
    };
    let next = i64::from(current) + step;
    let Ok(next) = u32::try_from(next) else {
        return;
    };
    let Some(row) = rows.item(next) else {
        return;
    };
    let Ok(row) = row.dyn_into::<HtmlElement>() else {
        return;
    };
    event.prevent_default();
    let _ = row.focus();
}

#[component]
fn CaseRow(
    entry: &'static EvalCase,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    state: Signal<EvalState>,
    pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
    on_verdict: Callback<(&'static str, Verdict)>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let id = entry.id;
    let candidate = Memo::new(move |_| candidate_status_of(&state.get(), id));
    let mark = Memo::new(move |_| {
        let candidate = candidate.get();
        row_mark_of(&state.get(), entry, candidate)
    });
    let has_mark = Memo::new(move |_| mark.get().is_some());
    let mark_variant = Signal::derive(move || mark_variant_of(mark.get()));
    let mark_word = Signal::derive(move || mark_word_of(mark.get()).to_string());
    let is_open = Memo::new(move |_| state.get().open_id == Some(id));
    let press_control = format!("case-{id}");
    let is_pressed = Memo::new(move |_| {
        let current = pressed.get();
        current.is_some_and(|control| control == press_control)
    });
    let row_class = move || {
        let tone = row_tone_of(is_open.get());
        let pressed_look = pressed_quiet_of(is_pressed.get());
        cn(&[GRID, ROW, tone, pressed_look])
    };
    let row_label = move || row_label_of(entry, candidate.get(), mark.get());
    let aria_expanded = move || is_open.get().to_string();
    let production_status = outcome_status_of(entry.production.outcome);
    let detail = use_presence(is_open, motion);

    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <button
                type="button"
                data-case=id
                aria-expanded=aria_expanded
                aria-label=row_label
                on:click=move |_| on_open.run(id)
                class=row_class
            >
                <span class="flex min-w-0 items-center gap-2">
                    <span class="truncate text-[13px]">{entry.name}</span>
                    <Show when=move || has_mark.get()>
                        <Badge
                            variant=mark_variant
                            class="transition-colors duration-300 starting:opacity-0"
                        >
                            <Swap swap_key=mark_word>{move || mark_word.get()}</Swap>
                        </Badge>
                    </Show>
                </span>
                <span class="flex justify-center">
                    <StatusCell status=production_status />
                </span>
                <span class="flex justify-center">
                    <StatusCell status=candidate />
                </span>
            </button>
            <Show when=move || detail.is_mounted()>
                <div
                    class="overflow-hidden @4xl:hidden"
                    style=move || detail.style()
                    node_ref=detail.node()
                >
                    <div class="px-2 pt-2 pb-3">
                        <CaseDetail
                            entry=entry
                            state=state
                            pressed=pressed
                            on_verdict=on_verdict
                        />
                    </div>
                </div>
            </Show>
        </li>
    }
}

/// The suite's cases with the production and candidate result of each; a
/// row opens the case under it on a narrow screen.
#[component]
pub fn CaseGrid(
    #[prop(into)] state: Signal<EvalState>,
    #[prop(into)] cases: Signal<Vec<&'static EvalCase>>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_open: Callback<&'static str>,
    on_show_all: Callback<()>,
    on_verdict: Callback<(&'static str, Verdict)>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_empty = Memo::new(move |_| cases.with(Vec::is_empty));
    let rows = use_presence_list(cases, key_of_case, PresenceMode::Sync);
    let empty_line = move || empty_line_of(state.get().filter);
    let head_class = cn(&[GRID, "text-muted-foreground h-8 px-2 text-xs"]);

    view! {
        <section aria-label="Cases" class=CARD>
            <div aria-hidden="true" class=head_class>
                <span>"Case"</span>
                <span class="text-center font-mono">{PRODUCTION.version}</span>
                <span class="text-center font-mono">{CANDIDATE.version}</span>
            </div>
            <ul class="flex flex-col" on:keydown=move_between_rows>
                <For each=move || rows.rows() key=|row| row.key let:row>
                    <CaseRow
                        entry=row.item
                        presence=row.presence
                        motion=row_motion
                        state=state
                        pressed=pressed
                        on_open=on_open
                        on_verdict=on_verdict
                    />
                </For>
            </ul>
            <Show when=move || is_empty.get()>
                <div class="flex flex-col items-start gap-3 px-2 pt-1 pb-3 transition-opacity duration-300 starting:opacity-0">
                    <p class="text-muted-foreground text-[13px]">{empty_line}</p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_| on_show_all.run(())
                    >
                        "Show all cases"
                    </Button>
                </div>
            </Show>
        </section>
    }
}
