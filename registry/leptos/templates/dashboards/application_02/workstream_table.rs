use leptos::prelude::*;
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chip::Chip;

use super::data::{Health, Lead};
use super::health_figures::{Totals, WorkstreamRow, percent_amount_of};

const TABLE_GRID: &str = "grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 px-4 sm:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)_2.75rem_2.75rem_3.5rem_minmax(5.5rem,1fr)_6rem]";

const WIDE_CELL: &str = "hidden sm:flex";

const FIGURE_CELL: &str = "hidden justify-end text-[13px] sm:flex";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const ROW_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const ROW_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const MOVE_TRANSITION: Transition = Transition::tween(0.3, CubicBezier::new(0.77, 0.0, 0.175, 1.0));

const ROW_HIDDEN: Target = Target {
    height: Some(Length::Px(0.0)),
    opacity: Some(0.0),
    css: &[("overflow", "hidden")],
    ..Target::NONE
};

const ROW_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ROW_HIDDEN,
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        rest_css: &[("overflow", "visible")],
        ..Target::NONE
    },
    exit: ROW_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const ROW_FADE: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: ROW_IN,
    delay: 0.0,
    exit_transition: ROW_OUT,
    exit_delay: 0.0,
};

/// The totals row before the table has totals to show.
const NO_TOTALS: Totals = Totals {
    done: 0,
    open: 0,
    blocked: 0,
    planned: 0,
    share: 0.0,
};

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_VARIANTS
}

fn move_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    MOVE_TRANSITION
}

fn first_name_of(lead: &Lead) -> &'static str {
    let mut words = lead.name.split(' ');
    let first_name = words.next();
    first_name.unwrap_or(lead.name)
}

fn quiet_class_of(is_quiet: bool) -> String {
    if is_quiet {
        return "text-muted-foreground".to_string();
    }
    String::new()
}

/// The fill slides in from the left, as motion writes `x`: `none` once it fills the meter.
fn fill_transform_of(share: f64) -> String {
    let hidden_share = 1.0 - share;
    if hidden_share == 0.0 {
        return "none".to_string();
    }
    let hidden_percent = hidden_share * 100.0;
    format!("translateX(-{hidden_percent}%)")
}

fn fill_style_of(share: f64, transition: Transition) -> String {
    let transform = fill_transform_of(share);
    let timing = transition.css_timing();
    let glide = timing.transition("transform");
    format!("transform:{transform};transition:{glide}")
}

fn phone_line_of(row: &WorkstreamRow) -> String {
    let lead_first_name = first_name_of(row.lead);
    format!("{} of {} done · {lead_first_name}", row.done, row.planned)
}

fn row_by_id(rows: &[WorkstreamRow], id: &str) -> Option<WorkstreamRow> {
    let found = rows.iter().find(|row| row.id == id);
    found.copied()
}

/// A leaving row keeps what it showed last, as motion keeps the last render of a row it plays out.
fn kept_row_of(
    found: Option<WorkstreamRow>,
    last: Option<&WorkstreamRow>,
    first: WorkstreamRow,
) -> WorkstreamRow {
    if let Some(found) = found {
        return found;
    }
    let kept = last.copied();
    kept.unwrap_or(first)
}

fn totals_or_empty(totals: Option<Totals>) -> Totals {
    totals.unwrap_or(NO_TOTALS)
}

#[component]
fn Figure(
    #[prop(into)] value: Signal<f64>,
    #[prop(into, optional)] is_quiet: Signal<bool>,
) -> impl IntoView {
    let class = Signal::derive(move || quiet_class_of(is_quiet.get()));
    view! { <MotionNumber value=value class=class /> }
}

#[component]
fn ProgressCell(#[prop(into)] share: Signal<f64>, transition: Signal<Transition>) -> impl IntoView {
    let share_amount = Signal::derive(move || percent_amount_of(share.get()));
    let fill_style = move || {
        let current_share = share.get();
        let current_transition = transition.get();
        fill_style_of(current_share, current_transition)
    };
    let class = cn(&[WIDE_CELL, "items-center gap-2"]);
    view! {
        <div role="cell" class=class>
            <span class="bg-foreground/[0.08] relative block h-1 min-w-0 flex-1 overflow-hidden rounded-full">
                <span class="bg-primary absolute inset-0 rounded-full" style=fill_style></span>
            </span>
            <MotionNumber
                value=share_amount
                suffix="%"
                class="text-muted-foreground w-9 justify-end text-xs"
            />
        </div>
    }
}

#[component]
fn LeadCell(lead: &'static Lead) -> impl IntoView {
    let class = cn(&[WIDE_CELL, "min-w-0 items-center gap-2"]);
    view! {
        <div role="cell" class=class>
            <Avatar class="size-6" seed=lead.name />
            <span class="truncate text-[13px]">{first_name_of(lead)}</span>
        </div>
    }
}

#[component]
fn HealthChip(#[prop(into)] health: Signal<Health>) -> impl IntoView {
    let color = Signal::derive(move || {
        let current = health.get();
        let meta = current.meta();
        meta.color.to_string()
    });
    let label = move || {
        let current = health.get();
        let meta = current.meta();
        meta.label
    };
    view! {
        <Chip color=color>
            <span aria-hidden="true" class="size-1.5 rounded-full bg-(--chip)"></span>
            {label}
        </Chip>
    }
}

/// One workstream, entering and leaving in place when the filter or the sprint changes.
#[component]
fn WorkstreamItem(
    id: &'static str,
    first: WorkstreamRow,
    presence: PresenceRow,
    rows: Signal<Vec<WorkstreamRow>>,
    row_variants: Signal<PresenceMotion>,
    transition: Signal<Transition>,
) -> impl IntoView {
    let presence = use_row_presence(presence, row_variants);
    let row = Memo::new(move |last: Option<&WorkstreamRow>| {
        let found = rows.with(|current| row_by_id(current, id));
        kept_row_of(found, last, first)
    });
    let phone_line = move || row.with(phone_line_of);
    let done = Signal::derive(move || row.with(|current| f64::from(current.done)));
    let open = Signal::derive(move || row.with(|current| f64::from(current.open)));
    let blocked = Signal::derive(move || row.with(|current| f64::from(current.blocked)));
    let is_block_free = Signal::derive(move || row.with(|current| current.blocked == 0));
    let share = Signal::derive(move || row.with(|current| current.share));
    let health = Signal::derive(move || row.with(|current| current.health));
    let row_class = cn(&[TABLE_GRID, "min-h-12 py-2.5"]);
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <div role="row" class=row_class>
                <div role="cell" class="flex min-w-0 flex-col gap-0.5">
                    <span class="truncate text-[13px] font-medium">{first.name}</span>
                    <span class="text-muted-foreground text-xs tabular-nums sm:hidden">
                        {phone_line}
                    </span>
                </div>
                <LeadCell lead=first.lead />
                <div role="cell" class=FIGURE_CELL>
                    <Figure value=done />
                </div>
                <div role="cell" class=FIGURE_CELL>
                    <Figure value=open />
                </div>
                <div role="cell" class=FIGURE_CELL>
                    <Figure value=blocked is_quiet=is_block_free />
                </div>
                <ProgressCell share=share transition=transition />
                <div role="cell" class="flex justify-end sm:justify-start">
                    <HealthChip health=health />
                </div>
            </div>
        </div>
    }
}

/// One grid for the header, the rows and the totals, so the figures line up. Rows enter and
/// leave in place. The children show under the rows while the table is empty.
#[component]
pub fn WorkstreamTable(
    #[prop(into)] rows: Signal<Vec<WorkstreamRow>>,
    #[prop(into)] totals: Signal<Option<Totals>>,
    #[prop(into)] is_empty: Signal<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_variants = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let transition = Signal::derive(move || move_transition_of(should_reduce_motion.get()));
    let list = use_presence_list(rows, |row: &WorkstreamRow| row.id, PresenceMode::Sync);
    let has_totals = move || totals.with(Option::is_some);
    let shown_totals = Signal::derive(move || totals_or_empty(totals.get()));
    let totals_done = Signal::derive(move || shown_totals.with(|current| f64::from(current.done)));
    let totals_open = Signal::derive(move || shown_totals.with(|current| f64::from(current.open)));
    let totals_blocked =
        Signal::derive(move || shown_totals.with(|current| f64::from(current.blocked)));
    let totals_share = Signal::derive(move || shown_totals.with(|current| current.share));
    let totals_line = move || {
        let current = shown_totals.get();
        format!("{} of {}", current.done, current.planned)
    };
    let header_class = cn(&[
        TABLE_GRID,
        "hairline-b border-border text-muted-foreground h-9 text-xs font-medium",
    ]);
    let totals_class = cn(&[
        TABLE_GRID,
        "hairline-t border-border min-h-11 py-2.5 font-medium",
    ]);
    view! {
        <div role="table" aria-label="Workstreams" class="flex flex-col">
            <div role="rowgroup">
                <div role="row" class=header_class>
                    <span role="columnheader">"Workstream"</span>
                    <span role="columnheader" class=WIDE_CELL>
                        "Lead"
                    </span>
                    <span role="columnheader" class=FIGURE_CELL>
                        "Done"
                    </span>
                    <span role="columnheader" class=FIGURE_CELL>
                        "Open"
                    </span>
                    <span role="columnheader" class=FIGURE_CELL>
                        "Blocked"
                    </span>
                    <span role="columnheader" class=WIDE_CELL>
                        "Progress"
                    </span>
                    <span role="columnheader" class="flex justify-end sm:justify-start">
                        "Health"
                    </span>
                </div>
            </div>
            <div role="rowgroup" class="hairline-divide-y divide-border">
                <For each=move || list.rows() key=|row| row.key let:row>
                    <WorkstreamItem
                        id=row.key
                        first=row.item
                        presence=row.presence
                        rows=rows
                        row_variants=row_variants
                        transition=transition
                    />
                </For>
            </div>
            <Show when=move || is_empty.get()>{children()}</Show>
            <Show when=has_totals>
                <div role="rowgroup">
                    <div role="row" class=totals_class.clone()>
                        <span role="rowheader" class="text-[13px]">
                            "All workstreams"
                        </span>
                        <span role="cell" class=WIDE_CELL></span>
                        <div role="cell" class=FIGURE_CELL>
                            <Figure value=totals_done />
                        </div>
                        <div role="cell" class=FIGURE_CELL>
                            <Figure value=totals_open />
                        </div>
                        <div role="cell" class=FIGURE_CELL>
                            <Figure value=totals_blocked />
                        </div>
                        <ProgressCell share=totals_share transition=transition />
                        <span
                            role="cell"
                            class="text-muted-foreground flex justify-end text-xs tabular-nums sm:justify-start"
                        >
                            {totals_line}
                        </span>
                    </div>
                </div>
            </Show>
        </div>
    }
}
