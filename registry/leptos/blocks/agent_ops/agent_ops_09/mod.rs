pub mod ask;
pub mod csv;
pub mod data;
pub mod field_chip;
pub mod pivot;
pub mod pivot_table;
pub mod session;
pub mod wells;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, DragOverlay, DropAnimation, Sensors,
    pointer_within,
};
use ndekoui_leptos::icons::{CheckIcon, DownloadIcon, RepeatIcon, XIcon};
use ndekoui_leptos::motion::use_travel_group;
use ndekoui_leptos::{cn, use_id};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::input::Input;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::ask::ASK_EXAMPLE;
use self::csv::{csv_rows_of, download_csv};
use self::data::{DimensionId, FIELDS, FieldId, RECORDS, field_of};
use self::field_chip::CHIP_SHAPE;
use self::pivot::{
    PivotTable, WELL_IDS, WellId, Wells, can_accept, pivot_of, value_label_of, well_of,
};
use self::pivot_table::{PivotTableView, format_value};
use self::session::{
    LOOP_AFTER_MS, PivotAction, Preview, initial, reducer, resting, script, shown_wells_of,
};
use self::wells::{ChipShared, FieldList, WellGrid};

/// Mouse and touch only: the chips' menus are the keyboard path.
const SENSORS: Sensors = Sensors {
    mouse: Activation::Distance(4.0),
    touch: Activation::Delay {
        delay_ms: 180,
        tolerance: 6.0,
    },
    keyboard: None,
};

/// The overlay leaves at once on a drop: the chip lands in its well.
const NO_DROP_ANIMATION: Option<DropAnimation> = None;

const EXPORTED_FOR_MS: u64 = 1600;

const FILE_NAME: &str = "agent-runs-pivot.csv";

const OVERLAY_CHIP: &str = "surface-raised cursor-grabbing pe-2";

const ASK_FAILED_LINE: &str =
    "No field in that question. Name a figure and a field, like cost by model per day.";

/// The field of a chip's drag id, `list:cost` or `well:cost`.
fn field_of_drag_id(id: &str) -> Option<FieldId> {
    let mut parts = id.split(':');
    let field_key = parts.nth(1)?;
    let field = FIELDS
        .iter()
        .find(|candidate| candidate.id.key() == field_key);
    field.map(|field| field.id)
}

/// The well under the held chip.
fn well_over(event: &DragEvent) -> Option<WellId> {
    let over = event.over.as_ref()?;
    WELL_IDS
        .into_iter()
        .find(|candidate| candidate.key() == over.id)
}

/// The preview a held field gives over a well that can take it.
fn preview_for(field: Option<FieldId>, well: Option<WellId>) -> Option<Preview> {
    let field = field?;
    let well = well?;
    if !can_accept(well, field) {
        return None;
    }
    Some(Preview { field, well })
}

/// A preview only lives while something holds the field: the
/// demonstration, or a person's pointer.
fn live_preview_of(is_held: bool, preview: Option<Preview>) -> Option<Preview> {
    if is_held {
        return preview;
    }
    None
}

fn place_of(wells: &Wells, field: FieldId) -> String {
    let well = well_of(wells, field);
    let well_key = well.map_or("list", WellId::key);
    format!("{}:{well_key}", field.key())
}

/// Where every field sits. Chips only measure themselves again when it
/// changes.
fn placement_of(wells: &Wells) -> String {
    let places: Vec<String> = FIELDS
        .iter()
        .map(|field| place_of(wells, field.id))
        .collect();
    places.join(" ")
}

fn runs_word_of(count: usize) -> String {
    if count == 1 {
        return String::from("1 run");
    }
    format!("{count} runs")
}

#[derive(Clone, PartialEq)]
struct Headline {
    figure: String,
    label: String,
}

fn headline_of(table: &PivotTable) -> Headline {
    let first_value = table.values.first();
    let first_total = table.grand_totals.first();
    let (Some(first_value), Some(first_total)) = (first_value, first_total) else {
        return Headline {
            figure: runs_word_of(table.record_count),
            label: String::from("in last week"),
        };
    };
    let figure = format_value(first_value, first_total.value);
    let value_label = value_label_of(first_value);
    let runs = runs_word_of(table.record_count);
    Headline {
        figure,
        label: format!("{value_label}, {runs}"),
    }
}

fn lower_label_of(dimension: &DimensionId) -> String {
    let label = field_of(FieldId::Dimension(*dimension)).label;
    label.to_lowercase()
}

/// Sum of cost by agent and model per day: the table said in one line.
fn title_of(table: &PivotTable, wells: &Wells) -> String {
    let value_labels: Vec<String> = table.values.iter().map(value_label_of).collect();
    let rows: Vec<String> = wells.rows.iter().map(lower_label_of).collect();
    let columns: Vec<String> = wells.columns.iter().map(lower_label_of).collect();
    let mut title = value_labels.join(" and ");
    if !rows.is_empty() {
        let joined = rows.join(" and ");
        title = format!("{title} by {joined}");
    }
    if !columns.is_empty() {
        let joined = columns.join(" and ");
        title = format!("{title} per {joined}");
    }
    title
}

fn can_export_of(table: &PivotTable) -> bool {
    let has_values = !table.values.is_empty();
    let has_records = table.record_count > 0;
    has_values && has_records
}

fn export_word_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Downloaded";
    }
    "Export CSV"
}

fn export_icon_of(is_exported: bool) -> AnyView {
    if is_exported {
        return view! { <CheckIcon /> }.into_any();
    }
    view! { <DownloadIcon /> }.into_any()
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

fn spoken_line_of(has_ask_failed: bool, title: &str) -> String {
    if has_ask_failed {
        return ASK_FAILED_LINE.to_string();
    }
    format!("Table: {title}")
}

fn described_by_of(has_ask_failed: bool, hint_id: &str) -> Option<String> {
    if has_ask_failed {
        return Some(hint_id.to_string());
    }
    None
}

/// The field whose chip changes place with the action.
fn moved_field_of(action: &PivotAction) -> Option<FieldId> {
    match action {
        PivotAction::Placed { field, .. } => Some(*field),
        PivotAction::Removed(field) => Some(*field),
        _ => None,
    }
}

/// The chip under the pointer while a field is held.
fn overlay_chip_of(id: &str) -> Option<impl IntoView + use<>> {
    let field = field_of_drag_id(id)?;
    let label = field_of(field).label;
    let class = cn(&[CHIP_SHAPE, OVERLAY_CHIP]);
    Some(view! { <span class=class>{label}</span> })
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
fn focus_later(root: NodeRef<Div>, selector: String) {
    request_animation_frame(move || focus_in(root, &selector));
}

/// A pivot of last week's agent runs: fields are dragged into four wells,
/// or moved through their menus, a held field shows its table before it
/// is dropped, a plain question fills the wells, and the table folds its
/// groups and leaves as a CSV file.
#[component]
pub fn AgentOps09() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let group = use_travel_group();
    let dnd_id = use_id();
    let ask_id = use_id();
    let ask_hint_id = use_id();
    let dragged_field = RwSignal::new(None::<FieldId>);
    let is_exported = RwSignal::new(false);
    let wells = Memo::new(move |_| state.with(|current| current.wells.clone()));
    let preview = Memo::new(move |_| {
        let is_demonstrating = is_autoplaying.get();
        let is_dragging = dragged_field.with(Option::is_some);
        let is_held = is_demonstrating || is_dragging;
        let held = state.with(|current| current.preview);
        live_preview_of(is_held, held)
    });
    let shown_wells = Memo::new(move |_| {
        let current_preview = preview.get();
        wells.with(|now| shown_wells_of(now, current_preview))
    });
    let collapsed = Memo::new(move |_| state.with(|current| current.collapsed.clone()));
    let table = Memo::new(move |_| {
        let folded = collapsed.get();
        shown_wells.with(|now| pivot_of(&RECORDS, now, &folded))
    });
    let placement = Memo::new(move |_| wells.with(placement_of));
    let drops = Memo::new(move |_| state.with(|current| current.drops.clone()));
    let headline = Memo::new(move |_| table.with(headline_of));
    let figure = Signal::derive(move || headline.with(|current| current.figure.clone()));
    let figure_label = Signal::derive(move || headline.with(|current| current.label.clone()));
    let title = Signal::derive(move || {
        shown_wells.with(|now| table.with(|current| title_of(current, now)))
    });
    let cannot_export = Signal::derive(move || !table.with(can_export_of));
    let has_ask_failed = Signal::derive(move || state.with(|current| current.has_ask_failed));
    let question = Signal::derive(move || state.with(|current| current.question.clone()));
    let is_invalid = move || has_ask_failed.get().to_string();
    let message = Signal::derive(move || {
        let line = spoken_line_of(has_ask_failed.get(), &title.get());
        let said = spoken_unless(is_autoplaying.get(), &line);
        said.to_string()
    });
    let described_hint_id = ask_hint_id.clone();
    let ask_described_by =
        Signal::derive(move || described_by_of(has_ask_failed.get(), &described_hint_id));
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let export_word = Signal::derive(move || export_word_of(is_exported.get()).to_string());
    let exported_key = Signal::derive(move || is_exported.get().to_string());
    let ask_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("ask");
        cn(&["shrink-0", pressed_solid_of(is_pressed)])
    });
    let swap_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("swap");
        pressed_quiet_of(is_pressed).to_string()
    });
    let records_word = runs_word_of(RECORDS.len());
    let records_line = format!("{records_word} last week");
    let placeholder = format!("Ask to pivot: {ASK_EXAMPLE}");
    let label_for = ask_id.clone();
    // A chip that changes place is a new element: the focus follows it to
    // its menu button.
    let act_on_chip = Callback::new(move |action: PivotAction| {
        let moved = moved_field_of(&action);
        act.run(action);
        let Some(field) = moved else {
            return;
        };
        let selector = format!("[data-chip-menu=\"{}\"]", field.key());
        focus_later(node_ref, selector);
    });
    let shared = ChipShared {
        wells: Signal::from(wells),
        placement: Signal::from(placement),
        group,
        drops: Signal::from(drops),
        pressed,
        on_action: act_on_chip,
    };
    let collision = Callback::new(|args: CollisionArgs| pointer_within(&args));
    let start_drag = Callback::new(move |event: DragEvent| {
        let field = field_of_drag_id(&event.active);
        dragged_field.set(field);
    });
    let drag_over = Callback::new(move |event: DragEvent| {
        let field = field_of_drag_id(&event.active);
        let well = well_over(&event);
        let preview = preview_for(field, well);
        act.run(PivotAction::Previewed(preview));
    });
    let end_drag = Callback::new(move |event: DragEvent| {
        let field = field_of_drag_id(&event.active);
        let well = well_over(&event);
        let drop = preview_for(field, well);
        dragged_field.set(None);
        let Some(drop) = drop else {
            act.run(PivotAction::Previewed(None));
            return;
        };
        act.run(PivotAction::Placed {
            field: drop.field,
            well: drop.well,
            is_drop: true,
        });
    });
    let cancel_drag = Callback::new(move |_: DragEvent| {
        dragged_field.set(None);
        act.run(PivotAction::Previewed(None));
    });
    let on_type = Callback::new(move |text: String| act.run(PivotAction::QuestionTyped(text)));
    let ask = move |event: ev::SubmitEvent| {
        event.prevent_default();
        act.run(PivotAction::Asked);
    };
    let export_csv = move |_: ev::MouseEvent| {
        let rows = table.with_untracked(csv_rows_of);
        download_csv(FILE_NAME, &rows);
        is_exported.set(true);
        timeouts.schedule(move || is_exported.set(false), EXPORTED_FOR_MS);
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8">
                    {view! {
                        <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                                <h1 class="text-lg font-semibold text-balance">"Run pivot"</h1>
                                <p class="text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs">
                                    {records_line}
                                    <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                                </p>
                            </div>
                            <ReplayButton
                                is_shown=can_replay
                                on_replay=session.restart
                                label="Replay the pivot"
                            />
                        </header>
                        <form on:submit=ask class="flex flex-col gap-1.5">
                            <div class="flex items-center gap-2">
                                <label for=label_for class="sr-only">
                                    "Ask to pivot"
                                </label>
                                <Input
                                    id=ask_id
                                    attr:autocomplete="off"
                                    attr:placeholder=placeholder
                                    value=question
                                    attr:aria-invalid=is_invalid
                                    aria_describedby=ask_described_by
                                    on_value_change=on_type
                                />
                                <Button r#type="submit" class=ask_class>
                                    "Ask"
                                </Button>
                            </div>
                            <Fold open=has_ask_failed>
                                <p id=ask_hint_id class="text-destructive-ink text-xs">
                                    {ASK_FAILED_LINE}
                                </p>
                            </Fold>
                        </form>
                    }
                        .into_any()}
                    <DndContext
                        id=dnd_id
                        sensors=SENSORS
                        collision=collision
                        on_drag_start=start_drag
                        on_drag_over=drag_over
                        on_drag_end=end_drag
                        on_drag_cancel=cancel_drag
                    >
                        {view! {
                            <div class="flex flex-col gap-4 @4xl:flex-row @4xl:items-start @4xl:gap-6">
                                <div class="@4xl:w-44 @4xl:shrink-0">
                                    <FieldList shared=shared />
                                </div>
                                <div class="flex min-w-0 flex-1 flex-col gap-4">
                                    <WellGrid
                                        preview=Signal::from(preview)
                                        dragged_field=Signal::from(dragged_field)
                                        shared=shared
                                    />
                                    <div class="flex flex-wrap items-end justify-between gap-x-4 gap-y-2">
                                        <div class="flex min-w-0 flex-col">
                                            <p class="text-2xl leading-8 font-semibold tabular-nums">
                                                <Swap swap_key=figure>{move || figure.get()}</Swap>
                                            </p>
                                            <p class="text-muted-foreground text-xs">
                                                <Swap swap_key=figure_label>
                                                    {move || figure_label.get()}
                                                </Swap>
                                            </p>
                                        </div>
                                        <div class="flex flex-wrap items-center gap-2">
                                            <Button
                                                r#type="button"
                                                variant=ButtonVariant::Outline
                                                size=ButtonSize::Sm
                                                on_click=move |_| act.run(PivotAction::Swapped)
                                                class=swap_class
                                            >
                                                <RepeatIcon />
                                                "Swap"
                                            </Button>
                                            <Button
                                                r#type="button"
                                                variant=ButtonVariant::Outline
                                                size=ButtonSize::Sm
                                                on_click=move |_| act.run(PivotAction::Cleared)
                                            >
                                                <XIcon />
                                                "Clear"
                                            </Button>
                                            <Button
                                                r#type="button"
                                                variant=ButtonVariant::Outline
                                                size=ButtonSize::Sm
                                                disabled=cannot_export
                                                on_click=export_csv
                                            >
                                                <Swap swap_key=exported_key>
                                                    {move || export_icon_of(is_exported.get())}
                                                </Swap>
                                                <Swap swap_key=export_word>{move || export_word.get()}</Swap>
                                            </Button>
                                        </div>
                                    </div>
                                    <PivotTableView
                                        table=Signal::from(table)
                                        title=title
                                        collapsed=Signal::from(collapsed)
                                        pressed=pressed
                                        on_action=act
                                    />
                                </div>
                            </div>
                        }
                            .into_any()}
                        <DragOverlay drop_animation=NO_DROP_ANIMATION let:id>
                            {overlay_chip_of(&id)}
                        </DragOverlay>
                    </DndContext>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
