use leptos::ev;
use leptos::html::{Div, Input as InputElement};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::MediaQueryList;
use ndekoui_leptos::icons::{CheckIcon, ChevronsUpDownIcon, MinusIcon, SearchIcon, XIcon};
use ndekoui_leptos::motion::{Transition, TravelGroup, use_presence, use_travel, use_travel_group};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use super::parts::lab_tile::LabTile;
use super::parts::labs::{
    CAPABILITIES, Capability, LABS, Lab, LabId, MODELS, ModelOption, Tier, capability_label_of,
    context_label_of, lab_of, model_of, price_word_of, speed_word_of,
};
use super::parts::marked::{Marked, includes_query};
use super::parts::option_list::wrapped_index_of;
use super::parts::use_active_row::use_active_row_in_view;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{hold, key_delay_of, prefixes_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::recipes::MENU_LABEL;
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dialog::{Dialog, DialogContent, DialogTitle, DialogTrigger};
use crate::components::ui::drawn_check::DrawnCheck;
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::popover::{
    Align, InitialFocusTarget, InteractionType, OpenChangeReason, Popover, PopoverContent,
    PopoverTitle, PopoverTrigger,
};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::switch::Switch;

/// `inline` draws the panel in the page under its trigger, with no layer to
/// open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PickerSurface {
    Popover,
    Dialog,
    Inline,
}

/// Quicker than a tab thumb: the highlight follows the pointer from row to
/// row.
const HIGHLIGHT_TRAVEL: Transition = Transition::spring(0.22, 0.0);

const WIDE_QUERY: &str = "(min-width: 640px)";

const TIERS: [Tier; 3] = [Tier::One, Tier::Two, Tier::Three];

const START_MODEL: &str = "claude-sonnet";

const DEMO_SEARCH: &str = "gem";

const TRIGGER_CLASS: &str = "gap-2 ps-2.5 pe-2";

const HIGHLIGHT: &str = "bg-foreground/5 absolute inset-0 rounded-md";

const ROW: &str = "relative flex cursor-default items-start gap-2.5 rounded-md px-2 py-2";

fn highlight_travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    HIGHLIGHT_TRAVEL
}

/// `SPEED_BAR_HEIGHT`.
const fn speed_bar_height_of(tier: Tier) -> &'static str {
    match tier {
        Tier::One => "h-1.5",
        Tier::Two => "h-2.5",
        Tier::Three => "h-3.5",
    }
}

/// A media query and the listener that follows it, removed when dropped.
struct WidthWatch {
    query: MediaQueryList,
    on_change: Closure<dyn Fn()>,
}

impl WidthWatch {
    fn start(is_wide: RwSignal<bool>) -> Option<Self> {
        let matched = window().match_media(WIDE_QUERY).ok()?;
        let query = matched?;
        let matches_now = query.matches();
        is_wide.set(matches_now);
        let watched = query.clone();
        let on_change = Closure::<dyn Fn()>::new(move || {
            let matches = watched.matches();
            let _ = is_wide.try_set(matches);
        });
        let listener = on_change.as_ref().unchecked_ref();
        let _ = query.add_event_listener_with_callback("change", listener);
        let watch = Self { query, on_change };
        Some(watch)
    }
}

impl Drop for WidthWatch {
    fn drop(&mut self) {
        let listener = self.on_change.as_ref().unchecked_ref();
        let _ = self
            .query
            .remove_event_listener_with_callback("change", listener);
    }
}

/// Whether the window is at least 640px wide: true on the server, as
/// React's server snapshot.
fn use_is_wide() -> Signal<bool> {
    let is_wide = RwSignal::new(true);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let watch = WidthWatch::start(is_wide);
        // Owned by this run of the effect, so the listener goes with it.
        StoredValue::new_local(watch);
    });
    is_wide.into()
}

fn surface_of(chosen: Option<PickerSurface>, is_wide: bool) -> PickerSurface {
    if let Some(surface) = chosen {
        return surface;
    }
    if is_wide {
        return PickerSurface::Popover;
    }
    PickerSurface::Dialog
}

fn bar_tone_of(is_filled: bool) -> &'static str {
    if is_filled {
        return "bg-foreground/70";
    }
    "bg-foreground/15"
}

fn bar_class_of(tier: Tier, speed: Tier) -> String {
    let is_filled = tier <= speed;
    let height = speed_bar_height_of(tier);
    let tone = bar_tone_of(is_filled);
    cn(&["w-[3px] rounded-[1px]", height, tone])
}

#[component]
fn SpeedBars(speed: Tier) -> impl IntoView {
    let bars = TIERS.into_iter().map(|tier| {
        let classes = bar_class_of(tier, speed);
        view! { <span class=classes></span> }
    });
    let bars = bars.collect_view();
    view! {
        <span class="inline-flex items-center gap-1">
            <span aria-hidden="true" class="flex h-3.5 items-end gap-px">
                {bars}
            </span>
            <span class="sr-only">{speed_word_of(speed)}</span>
        </span>
    }
    .into_any()
}

fn price_tone_of(is_paid: bool) -> &'static str {
    if is_paid {
        return "text-foreground/80";
    }
    "text-foreground/20"
}

#[component]
fn PriceMarks(price: Tier) -> impl IntoView {
    let marks = TIERS.into_iter().map(|tier| {
        let is_paid = tier <= price;
        view! { <span class=price_tone_of(is_paid)>"$"</span> }
    });
    let marks = marks.collect_view();
    view! {
        <span class="inline-flex font-mono text-[11px] leading-none">
            <span aria-hidden="true">{marks}</span>
            <span class="sr-only">{price_word_of(price)}</span>
        </span>
    }
    .into_any()
}

#[component]
fn CapabilityChips(model: ModelOption) -> impl IntoView {
    let chips = model.capabilities.iter().map(|capability| {
        let label = capability_label_of(*capability);
        view! {
            <Badge variant=BadgeVariant::Secondary class="h-[18px] px-1.5 text-[11px] font-normal">
                {label}
            </Badge>
        }
    });
    let chips = chips.collect_view();
    view! { <span class="flex flex-wrap gap-1">{chips}</span> }.into_any()
}

#[component]
fn ModelFacts(model: ModelOption) -> impl IntoView {
    let context = context_label_of(model.context_tokens);
    view! {
        <span class="text-muted-foreground flex flex-wrap items-center gap-x-2.5 gap-y-1 text-xs">
            <span class="tabular-nums">
                {context} <span class="sr-only">" tokens of context"</span>
            </span>
            <SpeedBars speed=model.speed />
            <PriceMarks price=model.price />
        </span>
    }
    .into_any()
}

fn matches_model(model: &ModelOption, query: &str) -> bool {
    let lab = lab_of(model.lab);
    let mut words = vec![model.name, lab.name];
    let capability_words = model
        .capabilities
        .iter()
        .map(|capability| capability_label_of(*capability));
    words.extend(capability_words);
    let text = words.join(" ");
    includes_query(&text, query)
}

/// The models of a lab that match the search.
fn models_of_lab(lab: LabId, query: &str) -> Vec<ModelOption> {
    let from_lab = MODELS.into_iter().filter(|model| model.lab == lab);
    let matching = from_lab.filter(|model| matches_model(model, query));
    matching.collect()
}

/// The labs with at least one model that matches the search.
fn shown_labs_of(query: &str) -> Vec<Lab> {
    let shown = LABS.into_iter().filter(|lab| {
        let models = models_of_lab(lab.id, query);
        !models.is_empty()
    });
    shown.collect()
}

/// The matching models in the order the list shows them, lab by lab.
fn visible_of(query: &str) -> Vec<ModelOption> {
    let mut flat = Vec::new();
    for lab in LABS {
        let models = models_of_lab(lab.id, query);
        flat.extend(models);
    }
    flat
}

fn active_of(visible: &[ModelOption], active_id: &str) -> Option<ModelOption> {
    let found = visible.iter().find(|model| model.id == active_id);
    let first = visible.first();
    found.or(first).copied()
}

fn compare_other_of(
    active: Option<ModelOption>,
    picked: ModelOption,
    visible: &[ModelOption],
) -> Option<ModelOption> {
    if let Some(active) = active {
        let is_other = active.id != picked.id;
        if is_other {
            return Some(active);
        }
    }
    let found = visible.iter().find(|model| model.id != picked.id);
    found.copied()
}

#[component]
fn HasMark(has: bool, label: &'static str) -> impl IntoView {
    if has {
        return view! {
            <span class="text-success-foreground inline-flex">
                <CheckIcon class="size-3.5" stroke_width=2.25 />
                <span class="sr-only">{label} ": yes"</span>
            </span>
        }
        .into_any();
    }
    view! {
        <span class="text-muted-foreground/50 inline-flex">
            <MinusIcon class="size-3.5" />
            <span class="sr-only">{label} ": no"</span>
        </span>
    }
    .into_any()
}

/// A row of the comparison.
#[derive(Clone, Copy)]
enum Fact {
    Context,
    Speed,
    Price,
    Has(Capability),
}

fn fact_label_of(fact: Fact) -> &'static str {
    match fact {
        Fact::Context => "Context",
        Fact::Speed => "Speed",
        Fact::Price => "Price",
        Fact::Has(capability) => capability_label_of(capability),
    }
}

fn facts_of() -> Vec<Fact> {
    let mut facts = vec![Fact::Context, Fact::Speed, Fact::Price];
    let capabilities = CAPABILITIES.into_iter().map(Fact::Has);
    facts.extend(capabilities);
    facts
}

fn fact_cell_of(fact: Fact, model: ModelOption) -> AnyView {
    match fact {
        Fact::Context => {
            let context = context_label_of(model.context_tokens);
            view! { <td class="text-foreground tabular-nums">{context}</td> }.into_any()
        }
        Fact::Speed => view! {
            <td>
                <SpeedBars speed=model.speed />
            </td>
        }
        .into_any(),
        Fact::Price => view! {
            <td>
                <PriceMarks price=model.price />
            </td>
        }
        .into_any(),
        Fact::Has(capability) => {
            let has = model.capabilities.contains(&capability);
            let label = capability_label_of(capability);
            view! {
                <td>
                    <HasMark has=has label=label />
                </td>
            }
            .into_any()
        }
    }
}

fn caption_of(picked: ModelOption, other: Option<ModelOption>) -> String {
    let other_name = other.map(|model| model.name);
    let other_name = other_name.unwrap_or("another model");
    format!("Compare {} with {other_name}", picked.name)
}

/// A column heading: what the column holds and the model's name.
#[component]
fn HeadCell(lead: &'static str, #[prop(into)] model: Signal<ModelOption>) -> impl IntoView {
    let swap_key = Signal::derive(move || model.get().id.to_string());
    let tile = move || {
        let shown = model.get();
        view! { <LabTile lab=shown.lab size=BrandTileSize::Sm /> }
    };
    let name = move || model.get().name;
    view! {
        <th scope="col" class="pb-2 text-start align-bottom font-medium">
            <span class="text-muted-foreground block text-[11px] font-normal">{lead}</span>
            <span class="flex items-center gap-1.5">
                {tile}
                <span class="truncate">
                    <Swap swap_key=swap_key>{name}</Swap>
                </span>
            </span>
        </th>
    }
    .into_any()
}

/// The picked model beside the highlighted one, fact by fact.
#[component]
fn CompareTable(
    #[prop(into)] picked: Signal<ModelOption>,
    #[prop(into)] other: Signal<Option<ModelOption>>,
) -> impl IntoView {
    let caption = move || caption_of(picked.get(), other.get());
    let has_other = move || other.get().is_some();
    let shown_other = Signal::derive(move || {
        let fallback = picked.get();
        other.get().unwrap_or(fallback)
    });
    let rows = facts_of().into_iter().map(|fact| {
        let first = move || fact_cell_of(fact, picked.get());
        let second = move || other.get().map(|model| fact_cell_of(fact, model));
        view! {
            <tr class="h-7">
                <th scope="row" class="text-start font-normal">
                    {fact_label_of(fact)}
                </th>
                {first}
                {second}
            </tr>
        }
    });
    let rows = rows.collect_view();
    view! {
        <table class="w-full table-fixed text-xs">
            <caption class="sr-only">{caption}</caption>
            <thead>
                <tr>
                    <th scope="col" class="w-24 pb-2 text-start font-normal">
                        <span class="sr-only">"Fact"</span>
                    </th>
                    <HeadCell lead="Current" model=picked />
                    <Show when=has_other>
                        <HeadCell lead="Looking at" model=shown_other />
                    </Show>
                </tr>
            </thead>
            <tbody class="text-muted-foreground">{rows}</tbody>
        </table>
    }
    .into_any()
}

fn results_line_of(count: usize, query: &str) -> String {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if count == 0 {
        return format!("No model matches “{trimmed}”");
    }
    count_of(count, "model", None)
}

fn panel_width_of(is_comparing: bool, layout: PickerSurface) -> &'static str {
    let is_side = layout == PickerSurface::Popover;
    if !is_side {
        return "w-full";
    }
    if is_comparing {
        return "w-[40rem] max-w-[calc(100vw-2rem)]";
    }
    "w-[22rem] max-w-[calc(100vw-2rem)]"
}

fn header_class_of(layout: PickerSurface) -> String {
    let has_close_button = layout == PickerSurface::Dialog;
    let room = close_room_of(has_close_button);
    cn(&[
        "flex items-center justify-between gap-3 px-3 pt-3 pb-2",
        room,
    ])
}

fn close_room_of(has_close_button: bool) -> &'static str {
    if has_close_button {
        return "pe-12";
    }
    ""
}

fn body_class_of(layout: PickerSurface) -> String {
    let is_side = layout == PickerSurface::Popover;
    let direction = column_of(is_side);
    cn(&["flex min-h-0", direction])
}

fn column_of(is_side: bool) -> &'static str {
    if is_side {
        return "";
    }
    "flex-col"
}

fn compare_class_of(layout: PickerSurface) -> String {
    let is_side = layout == PickerSurface::Popover;
    let side = side_column_of(is_side);
    cn(&[
        "bg-foreground/[0.025] dark:bg-foreground/[0.04] m-1.5 mt-0 rounded-lg p-3",
        side,
    ])
}

fn side_column_of(is_side: bool) -> &'static str {
    if is_side {
        return "w-[17rem] shrink-0 self-start";
    }
    ""
}

/// In a dialog the width belongs to the dialog; only a popover grows
/// sideways for Compare.
fn size_axis_of(layout: PickerSurface) -> SizeAxis {
    if layout == PickerSurface::Popover {
        return SizeAxis::Both;
    }
    SizeAxis::Height
}

fn option_id_of(base_id: &str, model_id: &str) -> String {
    format!("{base_id}-option-{model_id}")
}

/// Arrow keys move the highlight by one row.
fn step_of(key: &str) -> isize {
    match key {
        "ArrowDown" => 1,
        "ArrowUp" => -1,
        _ => 0,
    }
}

#[derive(Clone, Copy)]
struct PanelActions {
    move_by: Callback<isize>,
    highlight: Callback<&'static str>,
    search: Callback<String>,
    pick_highlighted: Callback<()>,
    compare: Callback<bool>,
}

/// Runs what the keys of the panel do while it is shown, for a
/// demonstration. Does nothing while no panel is shown.
#[derive(Clone, Copy)]
struct ModelPickerHandle {
    actions: StoredValue<Option<PanelActions>>,
}

impl Default for ModelPickerHandle {
    fn default() -> Self {
        Self {
            actions: StoredValue::new(None),
        }
    }
}

impl ModelPickerHandle {
    fn act(&self, run: impl FnOnce(PanelActions)) {
        let stored = self.actions.try_get_value().flatten();
        let Some(actions) = stored else {
            return;
        };
        run(actions);
    }
}

/// The highlight under the active row, gliding from the one active before.
#[component]
fn Highlight(travel: TravelGroup, #[prop(into)] transition: Signal<Transition>) -> impl IntoView {
    let mark = use_travel(travel, transition);
    view! { <span node_ref=mark.node() aria-hidden="true" class=HIGHLIGHT></span> }.into_any()
}

/// The models of one lab, under the lab's name.
#[component]
fn ModelGroupRows(
    lab: Lab,
    base_id: StoredValue<String>,
    #[prop(into)] picked_id: Signal<&'static str>,
    #[prop(into)] active_id: Signal<Option<&'static str>>,
    query: RwSignal<String>,
    highlight: TravelGroup,
    on_activate: Callback<&'static str>,
    on_pick: Callback<&'static str>,
) -> impl IntoView {
    let heading_id = format!("{}-lab-{}", base_id.get_value(), lab.id.key());
    let labelled_by = heading_id.clone();
    let heading_class = cn(&[MENU_LABEL, "flex items-center gap-1.5"]);
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = Signal::derive(move || highlight_travel_of(should_reduce_motion.get()));
    let models = Memo::new(move |_| query.with(|typed| models_of_lab(lab.id, typed)));
    let typed = Signal::derive(move || query.get());
    let row = move |model: ModelOption| {
        let option_id = base_id.with_value(|base| option_id_of(base, model.id));
        let is_active = move || active_id.get() == Some(model.id);
        let is_picked = move || picked_id.get() == model.id;
        let selected = move || is_active().to_string();
        // A mark present on the row's first render is simply there, as
        // inside `AnimatePresence initial={false}`. Effects run after
        // mount, and never on the server.
        let has_rendered = StoredValue::new(false);
        Effect::new(move |_| has_rendered.set_value(true));
        let is_first_render = move || !has_rendered.get_value();
        view! {
            <div
                id=option_id
                role="option"
                aria-selected=selected
                on:pointermove=move |_| on_activate.run(model.id)
                on:mousedown=|event: ev::MouseEvent| event.prevent_default()
                on:click=move |_| on_pick.run(model.id)
                class=ROW
            >
                <Show when=is_active>
                    <Highlight travel=highlight transition=travel />
                </Show>
                <span class="relative flex min-w-0 flex-1 flex-col gap-1">
                    <span class="flex items-baseline gap-2">
                        <span class="shrink-0 text-[13px] font-medium">
                            <Marked text=model.name query=typed />
                        </span>
                        <span class="text-muted-foreground min-w-0 truncate text-xs">
                            {model.hint}
                        </span>
                    </span>
                    <ModelFacts model=model />
                    <CapabilityChips model=model />
                </span>
                <Show when=is_picked>
                    <DrawnCheck
                        label="Current model"
                        class="relative mt-0.5"
                        starts_at_rest=is_first_render()
                    />
                </Show>
            </div>
        }
        .into_any()
    };
    view! {
        <div role="group" aria-labelledby=labelled_by>
            <p id=heading_id class=heading_class>
                <LabTile lab=lab.id size=BrandTileSize::Sm />
                {lab.name}
            </p>
            <For each=move || models.get() key=|model| model.id children=row />
        </div>
    }
    .into_any()
}

/// The search, the models lab by lab, and the comparison of the picked
/// model with the highlighted one.
#[component]
fn ModelPanel(
    #[prop(into)] picked_id: Signal<&'static str>,
    on_pick: Callback<&'static str>,
    layout: PickerSurface,
    search_ref: NodeRef<InputElement>,
    handle: ModelPickerHandle,
    #[prop(into)] is_demonstrated: Signal<bool>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let active_id = RwSignal::new(picked_id.get_untracked());
    let is_comparing = RwSignal::new(false);
    let list = NodeRef::<Div>::new();
    let base_id = StoredValue::new(use_id());
    let list_id = base_id.with_value(|base| format!("{base}-list"));
    let highlight = use_travel_group();
    let visible = Memo::new(move |_| query.with(|typed| visible_of(typed)));
    let shown_labs = Memo::new(move |_| query.with(|typed| shown_labs_of(typed)));
    let active = Memo::new(move |_| {
        let id = active_id.get();
        visible.with(|shown| active_of(shown, id))
    });
    let active_model_id = Signal::derive(move || active.get().map(|model| model.id));
    let active_option_id = Signal::derive(move || {
        let model = active.get()?;
        let option_id = base_id.with_value(|base| option_id_of(base, model.id));
        Some(option_id)
    });
    let picked = Signal::derive(move || model_of(picked_id.get()));
    let other = Signal::derive(move || {
        let shown_active = active.get();
        let shown_picked = picked.get();
        visible.with(|shown| compare_other_of(shown_active, shown_picked, shown))
    });
    let is_empty = move || visible.with(Vec::is_empty);
    let results = Memo::new(move |_| {
        let count = visible.with(Vec::len);
        query.with(|typed| results_line_of(count, typed))
    });
    let spoken = Signal::derive(move || {
        let line = results.get();
        spoken_unless(is_demonstrated.get(), &line).to_string()
    });
    let panel_class = move || {
        let width = panel_width_of(is_comparing.get(), layout);
        cn(&["flex flex-col", width])
    };
    let typed = Signal::derive(move || query.get());
    let pick_highlighted = move || {
        let Some(model) = active.get_untracked() else {
            return;
        };
        on_pick.run(model.id);
    };
    let move_active = move |step: isize| {
        let shown = visible.get_untracked();
        let current_id = active_model_id.get_untracked();
        let current_index = shown.iter().position(|model| Some(model.id) == current_id);
        let Some(next_index) = wrapped_index_of(current_index, step, shown.len()) else {
            return;
        };
        let next = shown[next_index];
        active_id.set(next.id);
    };
    let change_query = move |next: String| {
        query.set(next);
        let Some(element) = list.get_untracked() else {
            return;
        };
        element.set_scroll_top(0);
    };
    let clear_search = move || {
        query.set(String::new());
        let Some(field) = search_ref.get_untracked() else {
            return;
        };
        let _ = field.focus();
    };
    let handle_search_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let step = step_of(&key);
        if step != 0 {
            event.prevent_default();
            move_active(step);
            return;
        }
        if key == "Enter" {
            event.prevent_default();
            pick_highlighted();
        }
    };
    handle.actions.set_value(Some(PanelActions {
        move_by: Callback::new(move_active),
        highlight: Callback::new(move |id: &'static str| active_id.set(id)),
        search: Callback::new(change_query),
        pick_highlighted: Callback::new(move |()| pick_highlighted()),
        compare: Callback::new(move |is_on: bool| is_comparing.set(is_on)),
    }));
    on_cleanup(move || {
        let _ = handle.actions.try_update_value(|actions| *actions = None);
    });
    use_active_row_in_view(list_id.clone(), active_option_id);
    let controls = list_id.clone();
    let group = move |lab: Lab| {
        view! {
            <ModelGroupRows
                lab=lab
                base_id=base_id
                picked_id=picked_id
                active_id=active_model_id
                query=query
                highlight=highlight
                on_activate=Callback::new(move |id: &'static str| active_id.set(id))
                on_pick=on_pick
            />
        }
    };
    let header = view! {
        <div class=header_class_of(layout)>
            <p class="text-sm font-medium">"Choose a model"</p>
            <label class="text-muted-foreground flex cursor-pointer items-center gap-2 text-xs">
                "Compare"
                <Switch
                    checked=is_comparing
                    on_checked_change=Callback::new(move |checked: bool| {
                        is_comparing.set(checked)
                    })
                />
            </label>
        </div>
    }
    .into_any();
    let search = view! {
        <div class="relative px-3 pb-2">
            <SearchIcon class="text-muted-foreground pointer-events-none absolute start-5.5 top-4 size-4 -translate-y-1/2" />
            <Input
                node_ref=search_ref
                attr:role="combobox"
                attr:aria-expanded="true"
                attr:aria-controls=controls
                attr:aria-activedescendant=move || active_option_id.get()
                attr:aria-autocomplete="list"
                attr:aria-label="Search models"
                value=typed
                on_value_change=Callback::new(change_query)
                on:keydown=handle_search_keys
                attr:placeholder="Search by name, lab or skill"
                class="ps-8"
            />
        </div>
    }
    .into_any();
    let body = view! {
        <div class=body_class_of(layout)>
            <div class="min-w-0 flex-1">
                <div
                    node_ref=list
                    id=list_id
                    role="listbox"
                    aria-label="Models"
                    class="relative max-h-72 overflow-y-auto px-1.5 pb-1.5"
                >
                    <For each=move || shown_labs.get() key=|lab| lab.id children=group />
                    <Show when=is_empty>
                        <div class="flex flex-col items-center gap-2 px-4 py-6 text-center">
                            <p class="text-muted-foreground text-[13px]">
                                {move || results.get()}
                            </p>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                on_click=Callback::new(move |_| clear_search())
                            >
                                <XIcon />
                                "Clear the search"
                            </Button>
                        </div>
                    </Show>
                </div>
            </div>
            <Show when=move || is_comparing.get()>
                <div class=compare_class_of(layout)>
                    <CompareTable picked=picked other=other />
                </div>
            </Show>
        </div>
    }
    .into_any();
    view! {
        <AnimatedSize axis=size_axis_of(layout)>
            <div class=panel_class>
                {header}
                {search}
                {body}
                <p class="text-muted-foreground px-3 pt-1 pb-3 text-[11px]">
                    "Context, speed and price are illustrative"
                </p>
            </div>
            <LiveRegion message=spoken />
        </AnimatedSize>
    }
}

/// The lab's tile, the model's name and the chevron of the picker's
/// trigger.
#[component]
fn TriggerFace(#[prop(into)] model: Signal<ModelOption>) -> impl IntoView {
    let tile = move || {
        let shown = model.get();
        view! { <LabTile lab=shown.lab /> }
    };
    let name = Signal::derive(move || model.get().name.to_string());
    view! {
        {tile}
        <WordRoll text=name />
        <ChevronsUpDownIcon class="text-muted-foreground size-3.5" />
    }
    .into_any()
}

fn trigger_label_of(model: ModelOption) -> String {
    format!("Model: {}, change", model.name)
}

/// A model picker: a dialog under 640px and a popover above unless
/// `opens_as` says which, or a panel in the page.
#[component]
fn ModelPicker(
    #[prop(into)] value: Signal<&'static str>,
    on_value_change: Callback<&'static str>,
    #[prop(into)] opens_as: Signal<Option<PickerSurface>>,
    handle: ModelPickerHandle,
    #[prop(into)] is_demonstrated: Signal<bool>,
) -> impl IntoView {
    let is_open = RwSignal::new(false);
    let is_inline_open = RwSignal::new(true);
    let search_ref = NodeRef::<InputElement>::new();
    let panel_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let inline_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_wide = use_is_wide();
    let surface = Memo::new(move |_| surface_of(opens_as.get(), is_wide.get()));
    let picked = Signal::derive(move || model_of(value.get()));
    let trigger_label = move || trigger_label_of(picked.get());
    let pick = Callback::new(move |model_id: &'static str| {
        on_value_change.run(model_id);
        is_open.set(false);
    });
    let panel = move |layout: PickerSurface| {
        view! {
            <ModelPanel
                picked_id=value
                on_pick=pick
                layout=layout
                search_ref=search_ref
                handle=handle
                is_demonstrated=is_demonstrated
            />
        }
        .into_any()
    };
    let focus_search = Callback::new(move |_: Option<InteractionType>| {
        let Some(field) = search_ref.get_untracked() else {
            return InitialFocusTarget::FirstTabbable;
        };
        InitialFocusTarget::Element(field.into())
    });
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&trigger_look, TRIGGER_CLASS]);
    move || match surface.get() {
        PickerSurface::Inline => {
            let presence = use_presence(is_inline_open, inline_motion);
            let panel_id = panel_id.clone();
            let controls = panel_id.clone();
            let expanded = move || is_inline_open.get().to_string();
            view! {
                <div class="flex flex-col gap-2">
                    <div>
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Outline
                            class=TRIGGER_CLASS
                            attr:aria-label=trigger_label
                            attr:aria-expanded=expanded
                            attr:aria-controls=controls
                            on_click=Callback::new(move |_| is_inline_open.update(|open| *open = !*open))
                        >
                            <TriggerFace model=picked />
                        </Button>
                    </div>
                    <Show when=move || presence.is_mounted()>
                        <div
                            id=panel_id.clone()
                            role="group"
                            aria-label="Choose a model"
                            class="overflow-hidden"
                            style=move || presence.style()
                            node_ref=presence.node()
                        >
                            <div class="bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-lg">
                                {panel(PickerSurface::Inline)}
                            </div>
                        </div>
                    </Show>
                </div>
            }
            .into_any()
        }
        PickerSurface::Dialog => {
            let trigger_class = trigger_class.clone();
            view! {
                <Dialog open=is_open on_open_change=Callback::new(move |open: bool| is_open.set(open))>
                    <DialogTrigger class=trigger_class attr:aria-label=trigger_label>
                        <TriggerFace model=picked />
                    </DialogTrigger>
                    <DialogContent
                        initial_focus=focus_search
                        class="max-w-md p-0"
                        content_class="gap-0"
                        animate_size=false
                    >
                        <DialogTitle class="sr-only">"Choose a model"</DialogTitle>
                        {panel(PickerSurface::Dialog)}
                    </DialogContent>
                </Dialog>
            }
            .into_any()
        }
        PickerSurface::Popover => {
            let trigger_class = trigger_class.clone();
            view! {
                <Popover
                    open=is_open
                    on_open_change=Callback::new(move |(open, _): (bool, OpenChangeReason)| {
                        is_open.set(open)
                    })
                >
                    <PopoverTrigger class=trigger_class attr:aria-label=trigger_label>
                        <TriggerFace model=picked />
                    </PopoverTrigger>
                    <PopoverContent initial_focus=focus_search align=Align::Start class="w-auto p-0">
                        <PopoverTitle class="sr-only">"Choose a model"</PopoverTitle>
                        {panel(PickerSurface::Popover)}
                    </PopoverContent>
                </Popover>
            }
            .into_any()
        }
    }
}

fn surface_segments() -> Vec<Segment> {
    vec![
        Segment::new("inline", "Inline"),
        Segment::new("auto", "Auto"),
        Segment::new("popover", "Popover"),
        Segment::new("dialog", "Dialog"),
    ]
}

/// The surface a choice of the segments names; `auto` leaves it to the
/// width of the window.
fn as_of(choice: &str) -> Option<PickerSurface> {
    match choice {
        "inline" => Some(PickerSurface::Inline),
        "popover" => Some(PickerSurface::Popover),
        "dialog" => Some(PickerSurface::Dialog),
        _ => None,
    }
}

fn summary_of(model: ModelOption) -> String {
    let lab = lab_of(model.lab);
    let context = context_label_of(model.context_tokens);
    format!("By {}, {context} context", lab.name)
}

fn steps_of(picker: ModelPickerHandle) -> Vec<AutoplayStep> {
    let move_down = move || picker.act(|actions| actions.move_by.run(1));
    let mut steps = vec![
        AutoplayStep::new(1400.0, move_down),
        AutoplayStep::new(520.0, move_down),
        AutoplayStep::new(520.0, move_down),
    ];
    let prefixes = prefixes_of(DEMO_SEARCH);
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, 900, 110) as f64;
        steps.push(AutoplayStep::new(after, move || {
            picker.act(|actions| actions.search.run(typed.clone()))
        }));
    }
    steps.extend([
        AutoplayStep::new(900.0, move || {
            picker.act(|actions| actions.pick_highlighted.run(()))
        }),
        AutoplayStep::new(1300.0, move || {
            picker.act(|actions| actions.search.run(String::new()))
        }),
        AutoplayStep::new(800.0, move || {
            picker.act(|actions| actions.compare.run(true))
        }),
        AutoplayStep::new(2200.0, move || {
            picker.act(|actions| actions.compare.run(false))
        }),
        AutoplayStep::new(600.0, hold),
    ]);
    steps
}

/// A model picker that opens inline, as a popover or as a dialog: a
/// search, models lab by lab with their context, speed and price, and a
/// comparison with the picked model.
#[component]
pub fn Prompt03() -> impl IntoView {
    let model_id = RwSignal::new(START_MODEL);
    let surface = RwSignal::new(String::from("inline"));
    let picker = ModelPickerHandle::default();
    let summary = Signal::derive(move || summary_of(model_of(model_id.get())));
    let reset_demo = move || {
        model_id.set(START_MODEL);
        picker.act(|actions| actions.compare.run(false));
        picker.act(|actions| actions.search.run(String::new()));
        picker.act(|actions| actions.highlight.run(START_MODEL));
    };
    let steps = Signal::derive(move || steps_of(picker));
    let options = AutoplayOptions::new()
        .loop_after(2400.0)
        .on_reset(reset_demo);
    let demo = use_autoplay::<Div>(steps, options);
    use_kept_height(demo.node_ref);
    let spoken = Signal::derive(move || {
        let model = model_of(model_id.get());
        let note = format!("{} picked", model.name);
        spoken_unless(demo.is_autoplaying.get(), &note).to_string()
    });
    let opens_as = Signal::derive(move || surface.with(|choice| as_of(choice)));
    let segments = surface_segments();

    view! {
        <div node_ref=demo.node_ref class="flex w-full max-w-[24rem] flex-col gap-3">
            <div class="bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                <div class="flex flex-col gap-1.5">
                    <p class="text-muted-foreground text-xs">"Answers come from"</p>
                    <div>
                        <ModelPicker
                            value=model_id
                            on_value_change=Callback::new(move |id: &'static str| model_id.set(id))
                            opens_as=opens_as
                            handle=picker
                            is_demonstrated=demo.is_autoplaying
                        />
                    </div>
                </div>
                <p class="text-muted-foreground text-xs">
                    <WordRoll text=summary />
                </p>
            </div>
            <div class="flex flex-wrap items-center justify-between gap-x-3 gap-y-1.5 px-1">
                <p class="text-muted-foreground text-xs">"Opens as"</p>
                <Segments
                    value=surface
                    segments=segments
                    on_value_change=Callback::new(move |next: String| surface.set(next))
                    label="Opens as"
                    class="w-64 max-w-full"
                    item_class="px-1.5"
                />
            </div>
            <LiveRegion message=spoken />
        </div>
    }
}
