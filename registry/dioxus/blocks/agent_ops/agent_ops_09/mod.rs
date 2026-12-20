pub mod ask;
pub mod csv;
pub mod data;
pub mod field_chip;
pub mod pivot;
pub mod pivot_table;
pub mod session;
pub mod wells;

use dioxus::prelude::*;
use ndekoui_dioxus::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, DragOverlay, Sensors, pointer_within,
};
use ndekoui_dioxus::icons::{CheckIcon, DownloadIcon, RepeatIcon, XIcon};
use ndekoui_dioxus::motion::use_travel_group;
use ndekoui_dioxus::{cn, use_id};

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

const EXPORTED_FOR_MS: u64 = 1600;

const FILE_NAME: &str = "agent-runs-pivot.csv";

const OVERLAY_CHIP: &str = "surface-raised cursor-grabbing pe-2";

const ASK_FAILED_LINE: &str =
    "No field in that question. Name a figure and a field, like cost by model per day.";

/// Focuses what the selector finds in the block whose autoplay mark it
/// receives, once the page has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${mark}"] ${selector}`)?.focus();
});
"#;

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

fn export_word_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Downloaded";
    }
    "Export CSV"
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
fn overlay_chip_of(id: &str) -> Element {
    let Some(field) = field_of_drag_id(id) else {
        return rsx! {};
    };
    let label = field_of(field).label;
    let class = cn(&[CHIP_SHAPE, OVERLAY_CHIP]);
    rsx! {
        span { class, {label} }
    }
}

/// Focuses the element `selector` finds in the block, once the page has
/// drawn the change.
fn focus_later(mark: Option<String>, selector: &str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// A pivot of last week's agent runs: fields are dragged into four wells,
/// or moved through their menus, a held field shows its table before it
/// is dropped, a plain question fills the wells, and the table folds its
/// groups and leaves as a CSV file.
#[component]
pub fn AgentOps09() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let group = use_travel_group();
    let dnd_id = use_id();
    let ask_id = use_id();
    let ask_hint_id = use_id();
    let mut dragged_field = use_signal(|| None::<FieldId>);
    let mut is_exported = use_signal(|| false);
    let collision = use_callback(move |args: CollisionArgs| pointer_within(&args));
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let is_dragging = dragged_field().is_some();
    let is_held = is_autoplaying || is_dragging;
    let preview = live_preview_of(is_held, state.preview);
    let shown_wells = shown_wells_of(&state.wells, preview);
    let table = pivot_of(&RECORDS, &shown_wells, &state.collapsed);
    let placement = placement_of(&state.wells);
    let headline = headline_of(&table);
    let title = title_of(&table, &shown_wells);
    let has_values = !table.values.is_empty();
    let has_records = table.record_count > 0;
    let can_export = has_values && has_records;
    let exported = is_exported();
    let export_word = export_word_of(exported);
    let spoken_line = spoken_line_of(state.has_ask_failed, &title);
    let message = spoken_unless(is_autoplaying, &spoken_line);
    let ask_described_by = described_by_of(state.has_ask_failed, &ask_hint_id);
    let can_replay = session.is_finished() && !is_autoplaying;
    let records_word = runs_word_of(RECORDS.len());
    let placeholder = format!("Ask to pivot: {ASK_EXAMPLE}");
    let label_for = ask_id.clone();
    let is_ask_pressed = pressed == Some("ask");
    let ask_class = cn(&["shrink-0", pressed_solid_of(is_ask_pressed)]);
    let is_swap_pressed = pressed == Some("swap");
    let swap_class = pressed_quiet_of(is_swap_pressed);
    let csv_rows = csv_rows_of(&table);
    // A chip that changes place is a new element: the focus follows it to
    // its menu button.
    let act_on_chip = use_callback(move |action: PivotAction| {
        let moved = moved_field_of(&action);
        session.act(action);
        let Some(field) = moved else {
            return;
        };
        let selector = format!("[data-chip-menu=\"{}\"]", field.key());
        focus_later(session.mark(), &selector);
    });
    let shared = ChipShared {
        wells: state.wells.clone(),
        placement,
        group,
        drops: state.drops.clone(),
        pressed,
        on_action: act_on_chip,
    };
    let start_drag = move |event: DragEvent| {
        let field = field_of_drag_id(&event.active);
        dragged_field.set(field);
    };
    let drag_over = move |event: DragEvent| {
        let field = field_of_drag_id(&event.active);
        let well = well_over(&event);
        let preview = preview_for(field, well);
        session.act(PivotAction::Previewed(preview));
    };
    let end_drag = move |event: DragEvent| {
        let field = field_of_drag_id(&event.active);
        let well = well_over(&event);
        let drop = preview_for(field, well);
        dragged_field.set(None);
        let Some(drop) = drop else {
            session.act(PivotAction::Previewed(None));
            return;
        };
        session.act(PivotAction::Placed {
            field: drop.field,
            well: drop.well,
            is_drop: true,
        });
    };
    let cancel_drag = move |_: DragEvent| {
        dragged_field.set(None);
        session.act(PivotAction::Previewed(None));
    };
    let ask = move |event: FormEvent| {
        event.prevent_default();
        session.act(PivotAction::Asked);
    };
    let export_csv = move |_| {
        download_csv(FILE_NAME, &csv_rows);
        is_exported.set(true);
        timeouts.schedule(move || is_exported.set(false), EXPORTED_FOR_MS);
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-6xl flex-col gap-4 p-4 @3xl:gap-5 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                            h1 { class: "text-lg font-semibold text-balance", "Run pivot" }
                            p { class: "text-muted-foreground flex flex-wrap items-center gap-x-2 gap-y-1 text-xs",
                                "{records_word} last week"
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the pivot",
                        }
                    }
                    form { onsubmit: ask, class: "flex flex-col gap-1.5",
                        div { class: "flex items-center gap-2",
                            label { r#for: label_for, class: "sr-only", "Ask to pivot" }
                            Input {
                                id: ask_id,
                                autocomplete: "off",
                                placeholder,
                                value: state.question.clone(),
                                aria_invalid: "{state.has_ask_failed}",
                                aria_describedby: ask_described_by,
                                on_value_change: move |text: String| session.act(PivotAction::QuestionTyped(text)),
                            }
                            Button { r#type: "submit", class: ask_class, "Ask" }
                        }
                        Fold { open: state.has_ask_failed,
                            p {
                                id: ask_hint_id,
                                class: "text-destructive-ink text-xs",
                                {ASK_FAILED_LINE}
                            }
                        }
                    }
                    DndContext {
                        id: dnd_id,
                        sensors: SENSORS,
                        collision,
                        on_drag_start: start_drag,
                        on_drag_over: drag_over,
                        on_drag_end: end_drag,
                        on_drag_cancel: cancel_drag,
                        div { class: "flex flex-col gap-4 @4xl:flex-row @4xl:items-start @4xl:gap-6",
                            div { class: "@4xl:w-44 @4xl:shrink-0",
                                FieldList { shared: shared.clone() }
                            }
                            div { class: "flex min-w-0 flex-1 flex-col gap-4",
                                WellGrid {
                                    preview,
                                    dragged_field: dragged_field(),
                                    shared: shared.clone(),
                                }
                                div { class: "flex flex-wrap items-end justify-between gap-x-4 gap-y-2",
                                    div { class: "flex min-w-0 flex-col",
                                        p { class: "text-2xl leading-8 font-semibold tabular-nums",
                                            Swap { swap_key: headline.figure.clone(),
                                                "{headline.figure}"
                                            }
                                        }
                                        p { class: "text-muted-foreground text-xs",
                                            Swap { swap_key: headline.label.clone(),
                                                "{headline.label}"
                                            }
                                        }
                                    }
                                    div { class: "flex flex-wrap items-center gap-2",
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Sm,
                                            onclick: move |_| session.act(PivotAction::Swapped),
                                            class: swap_class,
                                            RepeatIcon {}
                                            "Swap"
                                        }
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Sm,
                                            onclick: move |_| session.act(PivotAction::Cleared),
                                            XIcon {}
                                            "Clear"
                                        }
                                        Button {
                                            r#type: "button",
                                            variant: ButtonVariant::Outline,
                                            size: ButtonSize::Sm,
                                            disabled: !can_export,
                                            onclick: export_csv,
                                            Swap { swap_key: exported.to_string(),
                                                if exported {
                                                    CheckIcon {}
                                                }
                                                if !exported {
                                                    DownloadIcon {}
                                                }
                                            }
                                            Swap { swap_key: export_word, "{export_word}" }
                                        }
                                    }
                                }
                                PivotTableView {
                                    table,
                                    title,
                                    collapsed: state.collapsed.clone(),
                                    pressed,
                                    on_action: move |action: PivotAction| session.act(action),
                                }
                            }
                        }
                        DragOverlay {
                            drop_animation: None,
                            render: move |id: String| overlay_chip_of(&id),
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
