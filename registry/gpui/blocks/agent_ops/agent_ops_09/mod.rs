pub mod ask;
pub mod csv;
pub mod data;
pub mod field_chip;
pub mod pivot;
pub mod pivot_table;
pub mod session;
pub mod wells;

use gpui::Empty;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::dnd::{
    Activation, CollisionArgs, DndContext, DragEvent, DragOverlay, Sensors, pointer_within,
};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{CheckIcon, DownloadIcon, RepeatIcon, XIcon};
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html, page};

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
use self::field_chip::chip_shape_look;
use self::pivot::{
    PivotTable, WELL_IDS, WellId, Wells, can_accept, pivot_of, value_label_of, well_of,
};
use self::pivot_table::{PivotTableView, format_value};
use self::session::{
    LOOP_AFTER_MS, PivotAction, Preview, initial, reducer, resting, script, shown_wells_of,
};
use self::wells::{ChipShared, FieldList, WellGrid};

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

fn overlay_chip_look() -> Look {
    Look::new().surface_raised().cursor_grabbing().pr_2()
}

const ASK_FAILED_LINE: &str =
    "No field in that question. Name a figure and a field, like cost by model per day.";

fn field_of_drag_id(id: &str) -> Option<FieldId> {
    let mut parts = id.split(':');
    let field_key = parts.nth(1)?;
    let field = FIELDS
        .iter()
        .find(|candidate| candidate.id.key() == field_key);
    field.map(|field| field.id)
}

fn well_over(event: &DragEvent) -> Option<WellId> {
    let over = event.over.as_ref()?;
    WELL_IDS
        .into_iter()
        .find(|candidate| candidate.key() == over.id)
}

fn preview_for(field: Option<FieldId>, well: Option<WellId>) -> Option<Preview> {
    let field = field?;
    let well = well?;
    if !can_accept(well, field) {
        return None;
    }
    Some(Preview { field, well })
}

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

#[derive(Clone)]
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

fn pressed_quiet_of(is_pressed: bool) -> Look {
    if is_pressed {
        return Look::new().scale(0.94).bg(theme().foreground.opacity(0.07));
    }
    Look::new()
}

fn spoken_line_of(has_ask_failed: bool, title: &str) -> String {
    if has_ask_failed {
        return ASK_FAILED_LINE.to_string();
    }
    format!("Table: {title}")
}

fn moved_field_of(action: &PivotAction) -> Option<FieldId> {
    match action {
        PivotAction::Placed { field, .. } => Some(*field),
        PivotAction::Removed(field) => Some(*field),
        _ => None,
    }
}

fn overlay_chip_of(id: &str) -> AnyElement {
    let Some(field) = field_of_drag_id(id) else {
        return Empty.into_any_element();
    };
    let label = field_of(field).label;
    let look = cn([chip_shape_look(), overlay_chip_look()]);
    div().look(look).child(label).into_any_element()
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct AgentOps09 {
    key: Key,
}

component!(AgentOps09);
ndekoui_gpui::default_new!(AgentOps09);

#[allow(dead_code)]
impl AgentOps09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let group = use_travel_group(window, cx);
        let dnd_id = use_id(window, cx);
        let ask_id = use_id(window, cx);
        let dragged_field = use_signal(window, cx, || None::<FieldId>);
        let is_exported = use_signal(window, cx, || false);
        let collision = use_callback(window, cx, move |args: CollisionArgs| pointer_within(&args));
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
        let can_replay = session.is_finished() && !is_autoplaying;
        let records_word = runs_word_of(RECORDS.len());
        let placeholder = format!("Ask to pivot: {ASK_EXAMPLE}");
        let label_for = ask_id.clone();
        let is_ask_pressed = pressed == Some("ask");
        let ask_look = cn([
            Look::new().flex_shrink_0(),
            pressed_solid_of(is_ask_pressed),
        ]);
        let is_swap_pressed = pressed == Some("swap");
        let swap_look = pressed_quiet_of(is_swap_pressed);
        let csv_rows = csv_rows_of(&table);
        let act_on_chip = use_callback(window, cx, {
            let session = session.clone();
            move |action: PivotAction| {
                let moved = moved_field_of(&action);
                session.act(action);
                let Some(field) = moved else {
                    return;
                };
                let selector = format!("[data-chip-menu=\"{}\"]", field.key());
                focus_later(&selector);
            }
        });
        let shared = ChipShared {
            wells: state.wells.clone(),
            placement,
            group,
            drops: state.drops.clone(),
            pressed,
            on_action: act_on_chip,
        };
        let start_drag = {
            let dragged_field = dragged_field.clone();
            move |event: DragEvent| {
                let field = field_of_drag_id(&event.active);
                dragged_field.set(field);
            }
        };
        let drag_over = {
            let session = session.clone();
            move |event: DragEvent| {
                let field = field_of_drag_id(&event.active);
                let well = well_over(&event);
                let preview = preview_for(field, well);
                session.act(PivotAction::Previewed(preview));
            }
        };
        let end_drag = {
            let dragged_field = dragged_field.clone();
            let session = session.clone();
            move |event: DragEvent| {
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
            }
        };
        let cancel_drag = {
            let dragged_field = dragged_field.clone();
            let session = session.clone();
            move |_: DragEvent| {
                dragged_field.set(None);
                session.act(PivotAction::Previewed(None));
            }
        };
        let ask = {
            let session = session.clone();
            move |_: FormEvent| {
                prevent_default();
                session.act(PivotAction::Asked);
            }
        };
        let export_csv = move |_| {
            download_csv(FILE_NAME, &csv_rows);
            is_exported.set(true);
            timeouts.schedule(
                {
                    let is_exported = is_exported.clone();
                    move || is_exported.set(false)
                },
                EXPORTED_FOR_MS,
            );
        };

        ClockGate::new()
            .is_active(session.is_in_view())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().background)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(72.0))
                                    .flex_col()
                                    .gap_4()
                                    .p_4()
                                    .at_container(px(768.0), |look| look.gap_5().p_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_center()
                                            .gap_x_3()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_lg()
                                                            .line_height(rems(1.75))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance(),
                                                    )
                                                    .child("Run pivot"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .flex_wrap()
                                                            .items_center()
                                                            .gap_x_2()
                                                            .gap_y_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(format!("{records_word} last week"))
                                                    .child(
                                                        Badge::new()
                                                            .variant(BadgeVariant::Secondary)
                                                            .child("Illustrative"),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay({
                                                let session = session.clone();
                                                move |_| session.restart()
                                            })
                                            .label("Replay the pivot"),
                                    ),
                            )
                            .child(
                                control::form(
                                    ask,
                                    div()
                                        .look(Look::new().flex().flex_col().gap_1p5())
                                        .child(
                                            div()
                                                .look(Look::new().flex().items_center().gap_2())
                                                .child(
                                                    html::label()
                                                        .look(Look::new().sr_only())
                                                        .r#for(label_for)
                                                        .child("Ask to pivot"),
                                                )
                                                .child(
                                                    Input::new()
                                                        .id(ask_id)
                                                        .placeholder(placeholder)
                                                        .value(state.question.clone())
                                                        .aria_invalid(state.has_ask_failed)
                                                        .on_value_change({
                                                            let session = session.clone();
                                                            move |text: String| {
                                                                session.act(PivotAction::QuestionTyped(text))
                                                            }
                                                        }),
                                                )
                                                .child(
                                                    Button::new().look(ask_look).r#type("submit").child("Ask"),
                                                ),
                                        )
                                        .child(
                                            Fold::new()
                                                .open(state.has_ask_failed)
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().destructive_ink)
                                                                .text_xs()
                                                                .line_height(rems(1.0)),
                                                        )
                                                        .child(ASK_FAILED_LINE),
                                                ),
                                        ),
                                ),
                            )
                            .child(
                                DndContext::new()
                                    .id(dnd_id)
                                    .sensors(SENSORS)
                                    .collision(move |event| collision.call(event))
                                    .on_drag_start(start_drag)
                                    .on_drag_over(drag_over)
                                    .on_drag_end(end_drag)
                                    .on_drag_cancel(cancel_drag)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .flex_col()
                                                    .gap_4()
                                                    .at_container(
                                                        px(896.0),
                                                        |look| look.flex_row().items_start().gap_6(),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .at_container(
                                                                px(896.0),
                                                                |look| look.w(rems(11.0)).flex_shrink_0(),
                                                            ),
                                                    )
                                                    .child(FieldList::new(shared.clone())),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_4(),
                                                    )
                                                    .child(
                                                        WellGrid::new(shared.clone())
                                                            .preview(preview)
                                                            .dragged_field(dragged_field()),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .flex_wrap()
                                                                    .items_end()
                                                                    .justify_between()
                                                                    .gap_x_4()
                                                                    .gap_y_2(),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_2xl()
                                                                                    .line_height(rems(2.0))
                                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                                    .tabular(),
                                                                            )
                                                                            .child(
                                                                                Swap::new()
                                                                                    .swap_key(headline.figure.clone())
                                                                                    .content({
                                                                                        let headline = headline.clone();
                                                                                        move || headline.figure.clone()
                                                                                    }),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_xs()
                                                                                    .line_height(rems(1.0)),
                                                                            )
                                                                            .child(
                                                                                Swap::new()
                                                                                    .swap_key(headline.label.clone())
                                                                                    .content(move || headline.label.clone()),
                                                                            ),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                                                    .child(
                                                                        Button::new()
                                                                            .look(swap_look)
                                                                            .r#type("button")
                                                                            .variant(ButtonVariant::Outline)
                                                                            .size(ButtonSize::Sm)
                                                                            .on_click({
                                                                                let session = session.clone();
                                                                                move |_| session.act(PivotAction::Swapped)
                                                                            })
                                                                            .child(RepeatIcon::new())
                                                                            .child("Swap"),
                                                                    )
                                                                    .child(
                                                                        Button::new()
                                                                            .r#type("button")
                                                                            .variant(ButtonVariant::Outline)
                                                                            .size(ButtonSize::Sm)
                                                                            .on_click({
                                                                                let session = session.clone();
                                                                                move |_| session.act(PivotAction::Cleared)
                                                                            })
                                                                            .child(XIcon::new())
                                                                            .child("Clear"),
                                                                    )
                                                                    .child(
                                                                        Button::new()
                                                                            .r#type("button")
                                                                            .variant(ButtonVariant::Outline)
                                                                            .size(ButtonSize::Sm)
                                                                            .disabled(!can_export)
                                                                            .on_click(export_csv)
                                                                            .child(
                                                                                Swap::new()
                                                                                    .swap_key(exported.to_string())
                                                                                    .content(move || {
                                                                                        Roots::new()
                                                                                            .when(exported, |parent| parent.child(CheckIcon::new()))
                                                                                            .when(!exported, |parent| parent.child(DownloadIcon::new()))
                                                                                    }),
                                                                            )
                                                                            .child(
                                                                                Swap::new()
                                                                                    .swap_key(export_word)
                                                                                    .content(move || export_word),
                                                                            ),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        PivotTableView::new(table, state.collapsed.clone())
                                                            .title(title)
                                                            .pressed(pressed)
                                                            .on_action({
                                                                let session = session.clone();
                                                                move |action: PivotAction| session.act(action)
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        DragOverlay::new()
                                            .drop_animation(None)
                                            .render(move |id: String| overlay_chip_of(&id)),
                                    ),
                            ),
                    )
                    .child(LiveRegion::new().message(message.to_string()))
                    .child(session.probe()),
            )
    }
}
