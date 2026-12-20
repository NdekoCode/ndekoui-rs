use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::use_droppable;
use ndekoui_dioxus::motion::TravelGroup;

use crate::components::ui::chat_motion::Swap;

use super::data::{FIELDS, FieldId, field_of};
use super::field_chip::{CHIP_SHAPE, ChipOrigin, FieldChip};
use super::pivot::{WELL_IDS, WellId, Wells, can_accept, filter_label_of, value_label_of, well_of};
use super::session::{Drops, PivotAction, Preview};

const WELL: &str = "hairline-ring flex min-h-11 flex-col gap-1.5 rounded-lg p-2 transition-[background-color,box-shadow] duration-150";

const PREVIEW_CHIP: &str = "hairline-border border-primary/50 text-primary-ink border-dashed pe-2 transition-opacity duration-150 starting:opacity-0";

const PLACED_FIELD: &str = "hairline-border border-foreground/20 text-muted-foreground gap-1.5 border-dashed pe-2 font-normal";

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
    fn class(self) -> &'static str {
        match self {
            Self::Rest => "bg-foreground/[0.03] ring-transparent dark:bg-foreground/[0.05]",
            Self::Taking => "bg-primary/[0.07] ring-primary/30",
            Self::Refusing => "bg-destructive/[0.06] ring-destructive/25",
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

/// What every chip shares, as React's `ChipSharedProps`.
#[derive(Clone, PartialEq)]
pub struct ChipShared {
    /// The committed wells: chips sit where they were dropped, whatever is
    /// being previewed.
    pub wells: Wells,
    /// Where every field sits: the chips measure themselves again when it
    /// changes.
    pub placement: String,
    /// The chips' `LayoutGroup`.
    pub group: TravelGroup,
    pub drops: Drops,
    pub pressed: Option<&'static str>,
    pub on_action: EventHandler<PivotAction>,
}

/// The fields of a well, in its order.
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

/// What a placed chip says: a filter its values, a figure its summary,
/// a grouping field its name.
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

/// A chip is drawn anew, and travels from where it stood, each time the
/// fields change place, as motion measures it again on its
/// `layoutDependency`.
fn chip_key_of(layout_id: &str, placement: &str) -> String {
    format!("{layout_id} {placement}")
}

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

/// A well refuses the held field when it is a figure over a grouping well,
/// or the reverse.
fn refuses_field(well: WellId, is_over: bool, dragged_field: Option<FieldId>) -> bool {
    if !is_over {
        return false;
    }
    let Some(dragged_field) = dragged_field else {
        return false;
    };
    !can_accept(well, dragged_field)
}

/// The field held over this well, unless it already sits there.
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

#[component]
fn Well(
    well: WellId,
    #[props(!optional)] preview: Option<Preview>,
    #[props(!optional)] dragged_field: Option<FieldId>,
    shared: ChipShared,
) -> Element {
    let drop = use_droppable(well.key().to_string());
    let is_taking = is_taking_in(preview, well);
    let is_refusing = refuses_field(well, drop.is_over(), dragged_field);
    let tone = tone_of(is_taking, is_refusing);
    let class = cn(&[WELL, tone.class()]);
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
    let preview_class = cn(&[CHIP_SHAPE, PREVIEW_CHIP]);

    rsx! {
        div { "data-ndekoui-dnd": drop.mark(), class,
            h3 { class: "text-muted-foreground flex items-baseline gap-2 text-xs",
                span { class: "text-foreground font-medium", "{well.label()}" }
                span { class: "min-w-0 truncate",
                    Swap { swap_key: hint, "{hint}" }
                }
            }
            if has_chips {
                ul { class: "flex flex-wrap items-center gap-1.5",
                    for chip in chips {
                        li { key: "{chip.key}", class: "max-w-full",
                            FieldChip {
                                field: chip.field,
                                origin: ChipOrigin::Well,
                                label: chip.label.clone(),
                                wells: shared.wells.clone(),
                                layout_id: chip.layout_id.clone(),
                                group: shared.group,
                                on_action: shared.on_action,
                            }
                        }
                    }
                    if let Some(field) = preview_field {
                        li { "aria-hidden": "true", class: preview_class, {field_of(field).label} }
                    }
                }
            }
        }
    }
}

#[component]
pub fn WellGrid(
    #[props(!optional)] preview: Option<Preview>,
    #[props(!optional)] dragged_field: Option<FieldId>,
    shared: ChipShared,
) -> Element {
    rsx! {
        section {
            aria_label: "Layout of the table",
            class: "grid grid-cols-1 gap-2 @lg:grid-cols-2",
            for well in WELL_IDS {
                Well {
                    key: "{well.key()}",
                    well,
                    preview,
                    dragged_field,
                    shared: shared.clone(),
                }
            }
        }
    }
}

/// A field of the list: its chip while no well holds it, else where it
/// went. The chip is drawn anew when the fields change place, as the chips
/// of the wells.
fn list_entry_of(field: FieldId, shared: &ChipShared) -> Element {
    let label = field_of(field).label;
    let well = well_of(&shared.wells, field);
    let Some(well) = well else {
        let layout_id = layout_id_of(field, &shared.drops);
        let key = chip_key_of(&layout_id, &shared.placement);
        let press_key = format!("field-{}", field.key());
        let is_pressed = shared.pressed == Some(press_key.as_str());
        let wells = shared.wells.clone();
        let group = shared.group;
        let on_action = shared.on_action;
        return rsx! {
            for chip_key in [key] {
                FieldChip {
                    key: "{chip_key}",
                    field,
                    origin: ChipOrigin::List,
                    label: label.to_string(),
                    wells: wells.clone(),
                    layout_id: layout_id.clone(),
                    group,
                    is_pressed,
                    on_action,
                }
            }
        };
    };
    let class = cn(&[CHIP_SHAPE, PLACED_FIELD]);
    rsx! {
        span { class,
            {label}
            span { class: "text-muted-foreground/70", "in {well.label()}" }
        }
    }
}

#[component]
pub fn FieldList(shared: ChipShared) -> Element {
    rsx! {
        section { aria_label: "Fields", class: "flex flex-col gap-2",
            h2 { class: "text-muted-foreground text-xs", "Fields" }
            ul { class: "flex flex-wrap gap-1.5 @4xl:flex-col @4xl:items-start",
                for field in FIELDS.iter() {
                    li {
                        key: "{field.id.key()}",
                        class: "flex min-h-7 max-w-full",
                        {list_entry_of(field.id, &shared)}
                    }
                }
            }
        }
    }
}
