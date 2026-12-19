pub mod cell_states;
pub mod data;
pub mod leads_table;
pub mod session;
pub mod toolbar;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{ChevronLeftIcon, ChevronRightIcon};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::pagination::{Pagination, PaginationContent, PaginationItem};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{AGENT, PASS_IDS, lead_of};
use self::leads_table::LeadsTable;
use self::session::{
    LOOP_AFTER_MS, LeadsAction, LeadsState, PAGE_SIZE, TOTAL, enriched_count_of, initial,
    page_count_of, page_rows_of, reducer, resting, result_of, script,
};
use self::toolbar::Toolbar;

const SEARCH_FIELD: &str = "[data-leads-search]";

const SELECT_PAGE: &str = "[data-select-page]";

fn range_line_of(page: usize, shown: usize, total: usize) -> String {
    if total == 0 {
        return String::from("No lead");
    }
    let offset = page * PAGE_SIZE;
    let first = offset + 1;
    let last_offset = shown.saturating_sub(1);
    let last = first + last_offset;
    format!("{first} to {last} of {total}")
}

fn leads_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "lead";
    }
    "leads"
}

fn pass_line_of(state: &LeadsState, enriched: usize) -> String {
    if let Some(id) = state.lit_id {
        let lead = lead_of(id);
        let name = lead.map_or("a lead", |lead| lead.name);
        return format!("Working on {name}");
    }
    if enriched == 0 {
        return String::from("Ready to start");
    }
    if enriched >= PASS_IDS.len() {
        return String::from("Pass finished");
    }
    String::from("Moving to the next lead")
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// A leads table an agent enriches row by row: it lights the lead it works
/// on, shimmers the cell it fetches and settles each value as it lands,
/// while the person searches, filters by status and owner, sorts, selects
/// and turns pages.
#[component]
pub fn AiProduct03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    use_kept_height(session.node_ref);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let is_in_view = session.is_in_view;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let result = Memo::new(move |_| state.with(result_of));
    let page = Memo::new(move |_| state.with(|current| current.page));
    let rows = Memo::new(move |_| {
        let current_page = page.get();
        result.with(|leads| page_rows_of(leads, current_page))
    });
    let total = Memo::new(move |_| result.with(Vec::len));
    let total_value = Signal::derive(move || total.get() as f64);
    let page_count = Memo::new(move |_| page_count_of(total.get()));
    let page_line = move || {
        let page_number = page.get() + 1;
        let count = page_count.get();
        format!("Page {page_number} of {count}")
    };
    let is_first_page = Signal::derive(move || page.get() == 0);
    let is_last_page = Signal::derive(move || {
        let page_number = page.get() + 1;
        page_number >= page_count.get()
    });
    let range_line = move || {
        let shown = rows.with(Vec::len);
        range_line_of(page.get(), shown, total.get())
    };
    let enriched = Memo::new(move |_| state.with(enriched_count_of));
    let enriched_value = Signal::derive(move || enriched.get() as f64);
    let pass_line = Signal::derive(move || {
        let count = enriched.get();
        state.with(|current| pass_line_of(current, count))
    });
    let selected_count = Memo::new(move |_| state.with(|current| current.selected.len()));
    let has_selection = Signal::derive(move || selected_count.get() > 0);
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let query = Signal::derive(move || state.with(|current| current.query.clone()));
    let status = Signal::derive(move || state.with(|current| current.status));
    let owner = Signal::derive(move || state.with(|current| current.owner));
    let on_query = Callback::new(move |text: String| act.run(LeadsAction::QueryTyped(text)));
    let on_status = Callback::new(move |picked| act.run(LeadsAction::StatusPicked(picked)));
    let on_owner = Callback::new(move |picked| act.run(LeadsAction::OwnerPicked(picked)));
    // The button of the empty state leaves with it, so the focus goes back
    // to the search field.
    let act_on_table = Callback::new(move |action: LeadsAction| {
        let clears_filters = action == LeadsAction::FiltersCleared;
        act.run(action);
        if clears_filters {
            focus_later(node_ref, SEARCH_FIELD);
        }
    });
    let clear_selection = move |_: ev::MouseEvent| {
        act.run(LeadsAction::SelectionCleared);
        focus_later(node_ref, SELECT_PAGE);
    };
    let turn_back = move |_: ev::MouseEvent| {
        let previous = page.get_untracked().saturating_sub(1);
        act.run(LeadsAction::PageTurned(previous));
    };
    let turn_on = move |_: ev::MouseEvent| {
        let next = page.get_untracked() + 1;
        act.run(LeadsAction::PageTurned(next));
    };
    let agent_color = series_color_of(AGENT.series);
    let enriched_lead_in = format!("{} enriched", AGENT.name);
    let enriched_tail = format!("of {TOTAL} leads");

    view! {
        <div
            node_ref=node_ref
            class="bg-background text-foreground @container min-h-[52rem] w-full @3xl:min-h-[46rem]"
        >
            <div class="mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:p-8">
                <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                        <h2 class="text-lg font-semibold text-balance">"Leads"</h2>
                        <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                            <span class="flex items-baseline gap-1">
                                <MotionNumber value=total_value />
                                {move || leads_word_of(total.get())}
                            </span>
                            <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                        </p>
                    </div>
                    <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                </header>
                <section
                    aria-label="Agent pass"
                    class="bg-foreground/[0.04] flex flex-wrap items-center gap-x-3 gap-y-1 rounded-lg px-3 py-2"
                >
                    <MeshTile seed=AGENT.name color=agent_color size=MeshTileSize::Md />
                    <p class="flex items-baseline gap-1 text-[13px]">
                        {enriched_lead_in}
                        <MotionNumber value=enriched_value class="font-medium" />
                        {enriched_tail}
                    </p>
                    <span class="text-muted-foreground ms-auto text-xs">
                        <Swap swap_key=pass_line>{move || pass_line.get()}</Swap>
                    </span>
                </section>
                <Toolbar
                    query=query
                    status=status
                    owner=owner
                    on_query=on_query
                    on_status=on_status
                    on_owner=on_owner
                />
                <Fold open=has_selection>
                    <div class="flex items-center gap-2 text-[13px]">
                        <span class="tabular-nums">
                            {move || format!("{} selected", selected_count.get())}
                        </span>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=clear_selection
                            class="text-muted-foreground"
                        >
                            "Clear selection"
                        </Button>
                    </div>
                </Fold>
                <div class="bg-card hairline-ring ring-border @container min-h-[26.5rem] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    <LeadsTable
                        rows=Signal::from(rows)
                        state=state
                        is_active=is_in_view
                        on_action=act_on_table
                    />
                </div>
                <Pagination class="items-center justify-between gap-3">
                    <p class="text-muted-foreground text-xs tabular-nums">{range_line}</p>
                    <PaginationContent>
                        <PaginationItem>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::IconSm
                                attr:aria-label="Go to the previous page"
                                disabled=is_first_page
                                focusable_when_disabled=true
                                on_click=turn_back
                            >
                                <ChevronLeftIcon />
                            </Button>
                        </PaginationItem>
                        <PaginationItem>
                            <p class="text-muted-foreground px-1 text-xs tabular-nums">{page_line}</p>
                        </PaginationItem>
                        <PaginationItem>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::IconSm
                                attr:aria-label="Go to the next page"
                                disabled=is_last_page
                                focusable_when_disabled=true
                                on_click=turn_on
                            >
                                <ChevronRightIcon />
                            </Button>
                        </PaginationItem>
                    </PaginationContent>
                </Pagination>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
