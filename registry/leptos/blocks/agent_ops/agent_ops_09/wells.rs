use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::dnd::use_droppable;
use ndekoui_leptos::motion::TravelGroup;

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
#[derive(Clone, Copy)]
pub struct ChipShared {
    /// The committed wells: chips sit where they were dropped, whatever is
    /// being previewed.
    pub wells: Signal<Wells>,
    /// Where every field sits: the chips measure themselves again when it
    /// changes.
    pub placement: Signal<String>,
    /// The chips' `LayoutGroup`.
    pub group: TravelGroup,
    pub drops: Signal<Drops>,
    pub pressed: Signal<Option<&'static str>>,
    pub on_action: Callback<PivotAction>,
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

#[derive(Clone, PartialEq)]
struct WellChip {
    key: String,
    field: FieldId,
    layout_id: String,
}

fn well_chip_of(field: FieldId, drops: &Drops, placement: &str) -> WellChip {
    let layout_id = layout_id_of(field, drops);
    let key = chip_key_of(&layout_id, placement);
    WellChip {
        key,
        field,
        layout_id,
    }
}

fn well_chips_of(wells: &Wells, well: WellId, drops: &Drops, placement: &str) -> Vec<WellChip> {
    let fields = fields_in(wells, well);
    let chips = fields
        .into_iter()
        .map(|field| well_chip_of(field, drops, placement));
    chips.collect()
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

fn preview_chip_of(field: FieldId) -> impl IntoView {
    let class = cn(&[CHIP_SHAPE, PREVIEW_CHIP]);
    let label = field_of(field).label;
    view! {
        <li aria-hidden="true" class=class>
            {label}
        </li>
    }
}

fn well_chip_view(chip: WellChip, shared: ChipShared) -> impl IntoView {
    let field = chip.field;
    let wells = shared.wells;
    let label = Signal::derive(move || wells.with(|now| chip_label_of(now, field)));
    view! {
        <li class="max-w-full">
            <FieldChip
                field=field
                origin=ChipOrigin::Well
                label=label
                wells=wells
                layout_id=chip.layout_id
                group=shared.group
                on_action=shared.on_action
            />
        </li>
    }
}

#[component]
fn Well(
    well: WellId,
    preview: Signal<Option<Preview>>,
    dragged_field: Signal<Option<FieldId>>,
    shared: ChipShared,
) -> impl IntoView {
    let drop = use_droppable(well.key().to_string());
    let wells = shared.wells;
    let drops = shared.drops;
    let placement = shared.placement;
    let is_taking = Signal::derive(move || is_taking_in(preview.get(), well));
    let is_refusing =
        Signal::derive(move || refuses_field(well, drop.is_over(), dragged_field.get()));
    let class = move || {
        let tone = tone_of(is_taking.get(), is_refusing.get());
        cn(&[WELL, tone.class()])
    };
    let hint = Signal::derive(move || {
        let text = hint_of(well, is_refusing.get());
        text.to_string()
    });
    let preview_field = Memo::new(move |_| {
        let current = preview.get();
        wells.with(|now| preview_field_of(current, well, now))
    });
    let chips = Memo::new(move |_| {
        let fields_placement = placement.get();
        drops.with(|counts| wells.with(|now| well_chips_of(now, well, counts, &fields_placement)))
    });
    let has_chips = move || {
        let has_entries = chips.with(|current| !current.is_empty());
        let has_preview = preview_field.get().is_some();
        has_entries || has_preview
    };
    let preview_chip = move || preview_field.get().map(preview_chip_of);

    view! {
        <div data-ndekoui-dnd=move || drop.mark() class=class>
            <h3 class="text-muted-foreground flex items-baseline gap-2 text-xs">
                <span class="text-foreground font-medium">{well.label()}</span>
                <span class="min-w-0 truncate">
                    <Swap swap_key=hint>{move || hint.get()}</Swap>
                </span>
            </h3>
            <Show when=has_chips>
                <ul class="flex flex-wrap items-center gap-1.5">
                    <For each=move || chips.get() key=|chip| chip.key.clone() let:chip>
                        {well_chip_view(chip, shared)}
                    </For>
                    {preview_chip}
                </ul>
            </Show>
        </div>
    }
}

#[component]
pub fn WellGrid(
    preview: Signal<Option<Preview>>,
    dragged_field: Signal<Option<FieldId>>,
    shared: ChipShared,
) -> impl IntoView {
    let wells = WELL_IDS.into_iter().map(|well| {
        view! { <Well well=well preview=preview dragged_field=dragged_field shared=shared /> }
    });
    let wells = wells.collect_view();

    view! {
        <section aria-label="Layout of the table" class="grid grid-cols-1 gap-2 @lg:grid-cols-2">
            {wells}
        </section>
    }
}

/// A field of the list: its chip while no well holds it, else where it
/// went.
fn list_entry_of(field: FieldId, well: Option<WellId>, shared: ChipShared) -> AnyView {
    let label = field_of(field).label;
    let Some(well) = well else {
        let layout_id = shared
            .drops
            .with_untracked(|drops| layout_id_of(field, drops));
        let press_key = format!("field-{}", field.key());
        let pressed = shared.pressed;
        let is_pressed = Signal::derive(move || pressed.get() == Some(press_key.as_str()));
        return view! {
            <FieldChip
                field=field
                origin=ChipOrigin::List
                label=label.to_string()
                wells=shared.wells
                layout_id=layout_id
                group=shared.group
                is_pressed=is_pressed
                on_action=shared.on_action
            />
        }
        .into_any();
    };
    let class = cn(&[CHIP_SHAPE, PLACED_FIELD]);
    let place = format!("in {}", well.label());
    view! {
        <span class=class>
            {label}
            <span class="text-muted-foreground/70">{place}</span>
        </span>
    }
    .into_any()
}

fn field_item_of(field: FieldId, shared: ChipShared) -> impl IntoView {
    // Drawn anew when the fields change place, as the chips of the wells.
    let entry = move || {
        shared.placement.track();
        let well = shared.wells.with_untracked(|now| well_of(now, field));
        list_entry_of(field, well, shared)
    };
    view! { <li class="flex min-h-7 max-w-full">{entry}</li> }
}

#[component]
pub fn FieldList(shared: ChipShared) -> impl IntoView {
    let items = FIELDS.iter().map(|field| field_item_of(field.id, shared));
    let items = items.collect_view();

    view! {
        <section aria-label="Fields" class="flex flex-col gap-2">
            <h2 class="text-muted-foreground text-xs">"Fields"</h2>
            <ul class="flex flex-wrap gap-1.5 @4xl:flex-col @4xl:items-start">{items}</ul>
        </section>
    }
}
