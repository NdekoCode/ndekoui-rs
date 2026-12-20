use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::use_draggable;
use ndekoui_leptos::icons::{ChevronDownIcon, HashIcon, XIcon};
use ndekoui_leptos::motion::{TravelGroup, use_position_travel};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem,
    DropdownMenuLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator,
    DropdownMenuTrigger,
};

use super::data::{DimensionId, FieldId, MeasureId, dimension_values_of};
use super::pivot::{AGGREGATIONS, Aggregation, WELL_IDS, WellId, Wells, can_accept, well_of};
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

/// The measure of the field, when it sits in Values.
fn valued_measure_of(wells: &Wells, field: FieldId) -> Option<MeasureId> {
    let found = wells
        .values
        .iter()
        .find(|value| FieldId::Measure(value.measure) == field);
    found.map(|value| value.measure)
}

/// The dimension of the field, when it sits in Filters.
fn filtered_dimension_of(wells: &Wells, field: FieldId) -> Option<DimensionId> {
    let found = wells
        .filters
        .iter()
        .find(|entry| FieldId::Dimension(entry.field) == field);
    found.map(|entry| entry.field)
}

fn aggregation_value_of(wells: &Wells, measure: MeasureId) -> String {
    let found = wells.values.iter().find(|value| value.measure == measure);
    let aggregation = found.map(|value| value.aggregation);
    let aggregation = aggregation.unwrap_or(Aggregation::Sum);
    aggregation.value().to_string()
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

fn move_item_of(
    field: FieldId,
    well: WellId,
    move_word: &'static str,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let text = format!("{move_word} {}", well.label());
    let place = PivotAction::Placed {
        field,
        well,
        is_drop: false,
    };
    view! {
        <DropdownMenuItem on_click=move |_| on_action.run(place.clone())>{text}</DropdownMenuItem>
    }
}

fn aggregation_items() -> impl IntoView {
    let items = AGGREGATIONS.into_iter().map(|aggregation| {
        view! {
            <DropdownMenuRadioItem value=aggregation.value()>{aggregation.word()}</DropdownMenuRadioItem>
        }
    });
    items.collect_view()
}

fn summarise_items_of(
    measure: MeasureId,
    wells: Signal<Wells>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let value = Signal::derive(move || wells.with(|now| aggregation_value_of(now, measure)));
    let change = Callback::new(move |next: String| {
        let Some(aggregation) = aggregation_named(&next) else {
            return;
        };
        on_action.run(PivotAction::Aggregated {
            measure,
            aggregation,
        });
    });
    view! {
        <DropdownMenuSeparator />
        <DropdownMenuLabel>"Summarise by"</DropdownMenuLabel>
        <DropdownMenuRadioGroup value=value on_value_change=change>
            {aggregation_items()}
        </DropdownMenuRadioGroup>
    }
}

fn keep_item_of(
    dimension: DimensionId,
    value: &'static str,
    wells: Signal<Wells>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let is_kept = Signal::derive(move || wells.with(|now| is_kept_in(now, dimension, value)));
    let toggle = Callback::new(move |_: bool| {
        on_action.run(PivotAction::FilterValue {
            field: dimension,
            value,
        });
    });
    view! {
        <DropdownMenuCheckboxItem checked=is_kept on_checked_change=toggle>
            {value}
        </DropdownMenuCheckboxItem>
    }
}

fn keep_items_of(
    dimension: DimensionId,
    wells: Signal<Wells>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let values = dimension_values_of(dimension);
    let values = values.iter().copied();
    let items = values.map(|value| keep_item_of(dimension, value, wells, on_action));
    let items = items.collect_view();
    view! {
        <DropdownMenuSeparator />
        <DropdownMenuLabel>"Keep"</DropdownMenuLabel>
        {items}
    }
}

fn remove_item_of(field: FieldId, well: WellId, on_action: Callback<PivotAction>) -> impl IntoView {
    let text = format!("Remove from {}", well.label());
    view! {
        <DropdownMenuSeparator />
        <DropdownMenuItem on_click=move |_| on_action.run(PivotAction::Removed(field))>{text}</DropdownMenuItem>
    }
}

/// The keyboard path of a chip: every well it can go to, then what its own
/// well lets it change. The menu draws it anew each time it opens; the
/// settings it shows follow the wells while it is open.
fn chip_menu_items(
    field: FieldId,
    wells: Signal<Wells>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let current = wells.with_untracked(|now| well_of(now, field));
    let move_word = move_word_of(current.is_some());
    let targets = targets_of(field, current);
    let moves = targets
        .into_iter()
        .map(|well| move_item_of(field, well, move_word, on_action));
    let moves = moves.collect_view();
    let measure = wells.with_untracked(|now| valued_measure_of(now, field));
    let summarise = measure.map(|measure| summarise_items_of(measure, wells, on_action));
    let dimension = wells.with_untracked(|now| filtered_dimension_of(now, field));
    let keep = dimension.map(|dimension| keep_items_of(dimension, wells, on_action));
    let remove = current.map(|well| remove_item_of(field, well, on_action));
    view! { {moves} {summarise} {keep} {remove} }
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
    #[prop(into)]
    label: Signal<String>,
    wells: Signal<Wells>,
    /// The chip's `layoutId`.
    layout_id: String,
    group: TravelGroup,
    #[prop(into, optional)] is_pressed: Signal<bool>,
    on_action: Callback<PivotAction>,
) -> impl IntoView {
    let drag_id = format!("{}:{}", origin.key(), field.key());
    let drag = use_draggable(drag_id);
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let travel = group.part(&layout_id);
    let moved = use_position_travel(travel, transition);
    let is_in_well = origin == ChipOrigin::Well;
    let chip_class = move || {
        let dragging = dragging_of(drag.is_dragging());
        let pressed = pressed_of(is_pressed.get());
        cn(&[CHIP_SHAPE, origin.surface(), CHIP_GRIP, dragging, pressed])
    };
    let menu_label = move || {
        let text = label.get();
        format!("{text}: where it goes")
    };
    let remove_label = move || {
        let text = label.get();
        format!("Remove {text}")
    };
    let is_measure_field = field.is_measure();
    let hash = is_measure_field.then(|| view! { <HashIcon class="size-3 shrink-0 opacity-60" /> });
    let remove = is_in_well.then(|| {
        let remove_class = cn(&[CHIP_BUTTON, "-ms-1"]);
        view! {
            <button
                type="button"
                aria-label=remove_label
                on:click=move |_| on_action.run(PivotAction::Removed(field))
                class=remove_class
            >
                <XIcon class="size-3.5" />
            </button>
        }
    });
    let spacer = (!is_in_well).then(|| view! { <span aria-hidden="true" class="w-0.5"></span> });

    view! {
        <div node_ref=moved.node() class="inline-flex max-w-full">
            <div
                data-ndekoui-dnd=move || drag.mark()
                data-ndekoui-dnd-handle=move || drag.handle_mark()
                class=chip_class
            >
                {hash}
                <span class="min-w-0 truncate">{move || label.get()}</span>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        attr:data-chip-menu=field.key()
                        attr:aria-label=menu_label
                        class=CHIP_BUTTON
                    >
                        <ChevronDownIcon class="size-3.5" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent class="min-w-44">
                        {chip_menu_items(field, wells, on_action)}
                    </DropdownMenuContent>
                </DropdownMenu>
                {remove}
                {spacer}
            </div>
        </div>
    }
}
