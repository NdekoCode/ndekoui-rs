use gpui::Role;
use ndekoui_gpui::dnd::use_droppable;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::motion::TravelGroup;
use ndekoui_gpui::prelude::*;

use crate::components::ui::chat_motion::Swap;

use super::data::{FIELDS, FieldId, field_of};
use super::field_chip::{ChipOrigin, FieldChip, chip_shape_look};
use super::pivot::{WELL_IDS, WellId, Wells, can_accept, filter_label_of, value_label_of, well_of};
use super::session::{Drops, PivotAction, Preview};

fn well_look() -> Look {
    Look::new()
        .ring_width(theme().hairline)
        .flex()
        .min_h_11()
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_lg)
        .p_2()
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
}

fn preview_chip_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().primary.opacity(0.5))
        .text_color(theme().primary_ink)
        .border_dashed()
        .pr_2()
        .transition(Moves::OPACITY, 150, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn placed_field_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .text_color(theme().muted_foreground)
        .gap_1p5()
        .border_dashed()
        .pr_2()
        .font_weight(FontWeight::NORMAL)
}

const FIGURE_REFUSAL: &str = "Takes a field to group by, not a figure";

fn well_hint_of(well: WellId) -> &'static str {
    match well {
        WellId::Filters => "Keep only some runs",
        WellId::Columns => "One field across the top",
        WellId::Rows => "Up to two fields down the side",
        WellId::Values => "The figures in the cells",
    }
}

fn refusal_of(well: WellId) -> &'static str {
    match well {
        WellId::Values => "Takes a figure: runs, cost, tokens or duration",
        _ => FIGURE_REFUSAL,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum WellTone {
    Rest,
    Taking,
    Refusing,
}

impl WellTone {
    fn look(self) -> Look {
        match self {
            Self::Rest => Look::new()
                .bg(theme().foreground.opacity(0.03))
                .ring_color(transparent_black())
                .dark(|look| look.bg(theme().foreground.opacity(0.05))),
            Self::Taking => Look::new()
                .bg(theme().primary.opacity(0.07))
                .ring_color(theme().primary.opacity(0.3)),
            Self::Refusing => Look::new()
                .bg(theme().destructive.opacity(0.06))
                .ring_color(theme().destructive.opacity(0.25)),
        }
    }
}

fn tone_of(is_taking: bool, is_refusing: bool) -> WellTone {
    if is_taking {
        return WellTone::Taking;
    }
    if is_refusing {
        return WellTone::Refusing;
    }
    WellTone::Rest
}

fn hint_of(well: WellId, is_refusing: bool) -> &'static str {
    if is_refusing {
        return refusal_of(well);
    }
    well_hint_of(well)
}

#[derive(Clone, PartialEq)]
pub struct ChipShared {
    pub wells: Wells,
    pub placement: String,
    pub group: TravelGroup,
    pub drops: Drops,
    pub pressed: Option<&'static str>,
    pub on_action: EventHandler<PivotAction>,
}

fn fields_in(wells: &Wells, well: WellId) -> Vec<FieldId> {
    match well {
        WellId::Filters => wells
            .filters
            .iter()
            .map(|filter| FieldId::Dimension(filter.field))
            .collect(),
        WellId::Columns => wells
            .columns
            .iter()
            .copied()
            .map(FieldId::Dimension)
            .collect(),
        WellId::Rows => wells.rows.iter().copied().map(FieldId::Dimension).collect(),
        WellId::Values => wells
            .values
            .iter()
            .map(|value| FieldId::Measure(value.measure))
            .collect(),
    }
}

fn chip_label_of(wells: &Wells, field: FieldId) -> String {
    let filter = wells
        .filters
        .iter()
        .find(|filter| FieldId::Dimension(filter.field) == field);
    if let Some(filter) = filter {
        return filter_label_of(filter);
    }
    let value = wells
        .values
        .iter()
        .find(|value| FieldId::Measure(value.measure) == field);
    if let Some(value) = value {
        return value_label_of(value);
    }
    field_of(field).label.to_string()
}

fn layout_id_of(field: FieldId, drops: &Drops) -> String {
    let drop_count = drops.get(&field);
    let drop_count = drop_count.copied().unwrap_or_default();
    format!("{}:{drop_count}", field.key())
}

fn chip_key_of(layout_id: &str, placement: &str) -> String {
    format!("{layout_id} {placement}")
}

#[derive(Clone)]
struct WellChip {
    key: String,
    field: FieldId,
    layout_id: String,
    label: String,
}

fn well_chip_of(field: FieldId, shared: &ChipShared) -> WellChip {
    let layout_id = layout_id_of(field, &shared.drops);
    let key = chip_key_of(&layout_id, &shared.placement);
    let label = chip_label_of(&shared.wells, field);
    WellChip {
        key,
        field,
        layout_id,
        label,
    }
}

fn is_taking_in(preview: Option<Preview>, well: WellId) -> bool {
    preview.is_some_and(|current| current.well == well)
}

fn refuses_field(well: WellId, is_over: bool, dragged_field: Option<FieldId>) -> bool {
    if !is_over {
        return false;
    }
    let Some(dragged_field) = dragged_field else {
        return false;
    };
    !can_accept(well, dragged_field)
}

fn preview_field_of(preview: Option<Preview>, well: WellId, wells: &Wells) -> Option<FieldId> {
    let preview = preview?;
    if preview.well != well {
        return None;
    }
    let is_already_there = well_of(wells, preview.field) == Some(well);
    if is_already_there {
        return None;
    }
    Some(preview.field)
}

struct Well {
    key: Key,
    well: WellId,
    preview: Option<Preview>,
    dragged_field: Option<FieldId>,
    shared: ChipShared,
}

component!(Well);

impl Well {
    #[track_caller]
    pub fn new(well: WellId, shared: ChipShared) -> Self {
        Self {
            key: Key::here(),
            well,
            preview: None,
            dragged_field: None,
            shared,
        }
    }

    pub fn preview(mut self, preview: Option<Preview>) -> Self {
        self.preview = preview;
        self
    }

    pub fn dragged_field(mut self, dragged_field: Option<FieldId>) -> Self {
        self.dragged_field = dragged_field;
        self
    }
}

impl RenderOnce for Well {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            well,
            preview,
            dragged_field,
            shared,
            ..
        } = self;

        let drop = use_droppable(window, cx, well.key().to_string());
        let is_taking = is_taking_in(preview, well);
        let is_refusing = refuses_field(well, drop.is_over(), dragged_field);
        let tone = tone_of(is_taking, is_refusing);
        let look = cn([well_look(), tone.look()]);
        let hint = hint_of(well, is_refusing);
        let fields = fields_in(&shared.wells, well);
        let chips: Vec<WellChip> = fields
            .into_iter()
            .map(|field| well_chip_of(field, &shared))
            .collect();
        let preview_field = preview_field_of(preview, well, &shared.wells);
        let has_entries = !chips.is_empty();
        let has_preview = preview_field.is_some();
        let has_chips = has_entries || has_preview;
        let preview_look = cn([chip_shape_look(), preview_chip_look()]);

        div()
            .look(look)
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(well.label()),
                    )
                    .child(
                        div()
                            .look(Look::new().min_w_0().truncate())
                            .child(Swap::new().swap_key(hint).content(move || hint)),
                    ),
            )
            .when(has_chips, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().items_center().gap_1p5())
                        .role(Role::List)
                        .children(chips.into_iter().map(|chip| {
                            div()
                                .id(chip.key.clone())
                                .look(Look::new().max_w_full())
                                .child(
                                    FieldChip::new(
                                        chip.field,
                                        ChipOrigin::Well,
                                        shared.wells.clone(),
                                        shared.group,
                                    )
                                    .label(chip.label.clone())
                                    .layout_id(chip.layout_id.clone())
                                    .on_action({
                                        let callback = shared.on_action.clone();
                                        move |event| callback.call(event)
                                    }),
                                )
                        }))
                        .when_some(preview_field, |parent, field| {
                            parent.child(
                                div()
                                    .look(preview_look)
                                    .data("aria-hidden", true)
                                    .child(field_of(field).label),
                            )
                        }),
                )
            })
            .child(drop.probe())
    }
}

pub struct WellGrid {
    key: Key,
    preview: Option<Preview>,
    dragged_field: Option<FieldId>,
    shared: ChipShared,
}

component!(WellGrid);

#[allow(dead_code)]
impl WellGrid {
    #[track_caller]
    pub fn new(shared: ChipShared) -> Self {
        Self {
            key: Key::here(),
            preview: None,
            dragged_field: None,
            shared,
        }
    }

    pub fn preview(mut self, preview: Option<Preview>) -> Self {
        self.preview = preview;
        self
    }

    pub fn dragged_field(mut self, dragged_field: Option<FieldId>) -> Self {
        self.dragged_field = dragged_field;
        self
    }
}

impl RenderOnce for WellGrid {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            preview,
            dragged_field,
            shared,
            ..
        } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(1)
                    .gap_2()
                    .at_container(px(512.0), |look| look.grid_cols(2)),
            )
            .role(Role::Region)
            .aria_label("Layout of the table")
            .children(WELL_IDS.into_iter().map(|well| {
                Well::new(well, shared.clone())
                    .key(well.key())
                    .preview(preview)
                    .dragged_field(dragged_field)
            }))
    }
}

fn list_entry_of(field: FieldId, shared: &ChipShared) -> Roots {
    let label = field_of(field).label;
    let well = well_of(&shared.wells, field);
    let Some(well) = well else {
        let layout_id = layout_id_of(field, &shared.drops);
        let key = chip_key_of(&layout_id, &shared.placement);
        let press_key = format!("field-{}", field.key());
        let is_pressed = shared.pressed == Some(press_key.as_str());
        let wells = shared.wells.clone();
        let group = shared.group;
        let on_action = shared.on_action.clone();
        return Roots::new().children([key].into_iter().map(|chip_key| {
            FieldChip::new(field, ChipOrigin::List, wells.clone(), group)
                .key(chip_key)
                .label(label.to_string())
                .layout_id(layout_id.clone())
                .is_pressed(is_pressed)
                .on_action({
                    let on_action = on_action.clone();
                    move |event| on_action.call(event)
                })
        }));
    };
    let look = cn([chip_shape_look(), placed_field_look()]);
    Roots::new().child(
        div().look(look).child(label).child(
            div()
                .look(Look::new().text_color(theme().muted_foreground.opacity(0.7)))
                .child(format!("in {}", well.label())),
        ),
    )
}

pub struct FieldList {
    key: Key,
    shared: ChipShared,
}

component!(FieldList);

#[allow(dead_code)]
impl FieldList {
    #[track_caller]
    pub fn new(shared: ChipShared) -> Self {
        Self {
            key: Key::here(),
            shared,
        }
    }
}

impl RenderOnce for FieldList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shared, .. } = self;

        div()
            .look(Look::new().flex().flex_col().gap_2())
            .role(Role::Region)
            .aria_label("Fields")
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Fields"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .at_container(px(896.0), |look| look.flex_col().items_start()),
                    )
                    .role(Role::List)
                    .children(FIELDS.iter().map(|field| {
                        div()
                            .id(field.id.key())
                            .look(Look::new().flex().min_h_7().max_w_full())
                            .children(list_entry_of(field.id, &shared))
                    })),
            )
    }
}
