use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::dnd::use_draggable;
use ndekoui_dioxus::icons::{ChevronDownIcon, HashIcon, XIcon};
use ndekoui_dioxus::motion::{TravelGroup, use_position_travel};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::data::{DimensionId, FieldId, MeasureId, dimension_values_of};
use super::pivot::{
    AGGREGATIONS, Aggregation, ValueSpec, WELL_IDS, WellId, Wells, can_accept, well_of,
};
use super::session::PivotAction;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChipOrigin {
    List,
    Well,
}

impl ChipOrigin {
    /// The origin's name in the chip's drag id.
    fn key(self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Well => "well",
        }
    }

    /// Unplaced fields are plain pills; a field placed in a well wears the
    /// brand chip of an assigned value.
    fn surface(self) -> &'static str {
        match self {
            Self::List => {
                "bg-card hairline-ring ring-foreground/12 text-foreground shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15"
            }
            Self::Well => "chip-3d [--chip:var(--primary)]",
        }
    }
}

pub const CHIP_SHAPE: &str = "inline-flex h-7 max-w-full items-center gap-1 rounded-md ps-2 text-xs font-medium whitespace-nowrap";

const CHIP_BUTTON: &str = "focus-visible:ring-ring/25 flex size-6 shrink-0 cursor-pointer items-center justify-center rounded-sm opacity-70 transition-[opacity,background-color] duration-150 outline-none hover:bg-foreground/[0.08] hover:opacity-100 focus-visible:opacity-100 focus-visible:ring-[3px]";

const CHIP_GRIP: &str = "cursor-grab touch-manipulation transition-[scale,opacity,background-color] duration-150 select-none active:cursor-grabbing";

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

fn dragging_of(is_dragging: bool) -> &'static str {
    if is_dragging {
        return "opacity-40";
    }
    ""
}

fn move_word_of(is_placed: bool) -> &'static str {
    if is_placed {
        return "Move to";
    }
    "Add to"
}

fn is_target(well: WellId, field: FieldId, current: Option<WellId>) -> bool {
    let is_open = can_accept(well, field);
    let is_elsewhere = Some(well) != current;
    is_open && is_elsewhere
}

/// Every well the field can go to, but its own.
fn targets_of(field: FieldId, current: Option<WellId>) -> Vec<WellId> {
    let targets = WELL_IDS
        .into_iter()
        .filter(|well| is_target(*well, field, current));
    targets.collect()
}

/// The field's figure, when it sits in Values.
fn value_spec_of(wells: &Wells, field: FieldId) -> Option<ValueSpec> {
    let found = wells
        .values
        .iter()
        .find(|value| FieldId::Measure(value.measure) == field);
    found.copied()
}

/// The dimension of the field, when it sits in Filters.
fn filtered_dimension_of(wells: &Wells, field: FieldId) -> Option<DimensionId> {
    let found = wells
        .filters
        .iter()
        .find(|entry| FieldId::Dimension(entry.field) == field);
    found.map(|entry| entry.field)
}

fn aggregation_named(value: &str) -> Option<Aggregation> {
    AGGREGATIONS
        .into_iter()
        .find(|candidate| candidate.value() == value)
}

fn is_kept_in(wells: &Wells, dimension: DimensionId, value: &str) -> bool {
    let filter = wells.filters.iter().find(|entry| entry.field == dimension);
    filter.is_some_and(|filter| filter.values.contains(&value))
}

fn aggregated_of(measure: MeasureId, next: &str) -> Option<PivotAction> {
    let aggregation = aggregation_named(next)?;
    Some(PivotAction::Aggregated {
        measure,
        aggregation,
    })
}

/// The keyboard path of a chip: every well it can go to, then what its own
/// well lets it change.
#[component]
fn ChipMenu(field: FieldId, wells: Wells, on_action: EventHandler<PivotAction>) -> Element {
    let current = well_of(&wells, field);
    let move_word = move_word_of(current.is_some());
    let targets = targets_of(field, current);
    let value_spec = value_spec_of(&wells, field);
    let dimension = filtered_dimension_of(&wells, field);

    rsx! {
        DropdownMenuContent { class: "min-w-44",
            for well in targets {
                DropdownMenuItem {
                    key: "{well.key()}",
                    onclick: move |_| {
                        on_action
                            .call(PivotAction::Placed {
                                field,
                                well,
                                is_drop: false,
                            })
                    },
                    "{move_word} {well.label()}"
                }
            }
            if let Some(spec) = value_spec {
                DropdownMenuSeparator {}
                DropdownMenuLabel { "Summarise by" }
                DropdownMenuRadioGroup {
                    value: spec.aggregation.value(),
                    on_value_change: move |next: String| {
                        let Some(action) = aggregated_of(spec.measure, &next) else {
                            return;
                        };
                        on_action.call(action);
                    },
                    for aggregation in AGGREGATIONS {
                        DropdownMenuRadioItem {
                            key: "{aggregation.value()}",
                            value: aggregation.value(),
                            "{aggregation.word()}"
                        }
                    }
                }
            }
            if let Some(dimension) = dimension {
                DropdownMenuSeparator {}
                DropdownMenuLabel { "Keep" }
                for value in dimension_values_of(dimension).iter().copied() {
                    DropdownMenuCheckboxItem {
                        key: "{value}",
                        checked: is_kept_in(&wells, dimension, value),
                        on_checked_change: move |_: bool| {
                            on_action
                                .call(PivotAction::FilterValue {
                                    field: dimension,
                                    value,
                                })
                        },
                        "{value}"
                    }
                }
            }
            if let Some(current) = current {
                DropdownMenuSeparator {}
                DropdownMenuItem { onclick: move |_| on_action.call(PivotAction::Removed(field)),
                    "Remove from {current.label()}"
                }
            }
        }
    }
}

/// A field as a chip: dragged by its body, moved through its menu, and
/// taken out of its well with its cross. It travels from where it stood
/// when it changes place, as its `layoutId` does.
#[component]
pub fn FieldChip(
    field: FieldId,
    origin: ChipOrigin,
    /// What the chip says: the field in the list, the field with its
    /// setting in a well.
    label: String,
    wells: Wells,
    /// The chip's `layoutId`.
    layout_id: String,
    group: TravelGroup,
    #[props(default)] is_pressed: bool,
    on_action: EventHandler<PivotAction>,
) -> Element {
    let drag_id = format!("{}:{}", origin.key(), field.key());
    let drag = use_draggable(drag_id);
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = spring_of(should_reduce_motion());
    let travel = group.part(&layout_id);
    let moved = use_position_travel(travel, transition);
    let is_in_well = origin == ChipOrigin::Well;
    let is_measure_field = field.is_measure();
    let dragging = dragging_of(drag.is_dragging());
    let pressed = pressed_of(is_pressed);
    let chip_class = cn(&[CHIP_SHAPE, origin.surface(), CHIP_GRIP, dragging, pressed]);
    let menu_label = format!("{label}: where it goes");
    let remove_label = format!("Remove {label}");
    let remove_class = cn(&[CHIP_BUTTON, "-ms-1"]);

    rsx! {
        div {
            class: "inline-flex max-w-full",
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            div {
                "data-ndekoui-dnd": drag.mark(),
                "data-ndekoui-dnd-handle": drag.handle_mark(),
                class: chip_class,
                if is_measure_field {
                    HashIcon { class: "size-3 shrink-0 opacity-60" }
                }
                span { class: "min-w-0 truncate", "{label}" }
                DropdownMenu {
                    DropdownMenuTrigger {
                        "data-chip-menu": field.key(),
                        aria_label: menu_label,
                        class: CHIP_BUTTON,
                        ChevronDownIcon { class: "size-3.5" }
                    }
                    ChipMenu { field, wells, on_action }
                }
                if is_in_well {
                    button {
                        r#type: "button",
                        aria_label: remove_label,
                        onclick: move |_| on_action.call(PivotAction::Removed(field)),
                        class: remove_class,
                        XIcon { class: "size-3.5" }
                    }
                }
                if !is_in_well {
                    span { "aria-hidden": "true", class: "w-0.5" }
                }
            }
        }
    }
}
