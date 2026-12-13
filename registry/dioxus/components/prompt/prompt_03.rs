use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, ChevronsUpDownIcon, MinusIcon, SearchIcon, XIcon};
use ndekoui_dioxus::motion::{Transition, TravelGroup, use_presence, use_travel, use_travel_group};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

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

const TIERS: [Tier; 3] = [Tier::One, Tier::Two, Tier::Three];

const START_MODEL: &str = "claude-sonnet";

const DEMO_SEARCH: &str = "gem";

const TRIGGER_CLASS: &str = "gap-2 ps-2.5 pe-2";

const HIGHLIGHT: &str = "bg-foreground/5 absolute inset-0 rounded-md";

const ROW: &str = "relative flex cursor-default items-start gap-2.5 rounded-md px-2 py-2";

const CLOSE: &str = "close";

/// Follows the width of the window, since Dioxus desktop and mobile run
/// Rust outside the webview: sends whether it is at least 640px wide, then
/// each change, until it is told to close.
const WATCH_WIDTH: &str = r#"
const query = window.matchMedia("(min-width: 640px)");
const send = () => dioxus.send(query.matches);
send();
query.addEventListener("change", send);
await dioxus.recv();
query.removeEventListener("change", send);
"#;

/// Scrolls the list back to its top.
const SCROLL_TO_TOP: &str = r#"
const listId = await dioxus.recv();
document.getElementById(listId)?.scrollTo({ top: 0 });
"#;

const FOCUS_FIELD: &str = r#"
const fieldId = await dioxus.recv();
document.getElementById(fieldId)?.focus();
"#;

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

/// Runs a script that reads one id.
fn run_with_id(script: &str, id: String) {
    let opened = document::eval(script);
    let _ = opened.send(id);
}

fn close_watch(script: CopyValue<Option<Eval>>) {
    let stored = script.try_peek();
    let Ok(stored) = stored else {
        return;
    };
    let Some(opened) = *stored else {
        return;
    };
    let _ = opened.send(CLOSE);
}

/// Reads the script's answers for as long as the picker lives.
async fn follow_width(is_wide: Signal<bool>, mut script: Eval) {
    let mut is_wide = is_wide;
    loop {
        let received = script.recv::<bool>().await;
        match received {
            Ok(matches) => {
                let _ = is_wide.try_write().map(|mut current| *current = matches);
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// Whether the window is at least 640px wide: true on the server, as
/// React's server snapshot.
fn use_is_wide() -> Signal<bool> {
    let is_wide = use_signal(|| true);
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run after mount, and never on the server.
    use_effect(move || {
        let is_open = script.peek().is_some();
        if is_open {
            return;
        }
        let opened = document::eval(WATCH_WIDTH);
        let mut stored = script;
        stored.set(Some(opened));
        spawn(follow_width(is_wide, opened));
    });
    use_drop(move || close_watch(script));
    is_wide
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
fn SpeedBars(speed: Tier) -> Element {
    rsx! {
        span { class: "inline-flex items-center gap-1",
            span { aria_hidden: "true", class: "flex h-3.5 items-end gap-px",
                for tier in TIERS {
                    span { class: bar_class_of(tier, speed) }
                }
            }
            span { class: "sr-only", {speed_word_of(speed)} }
        }
    }
}

fn price_tone_of(is_paid: bool) -> &'static str {
    if is_paid {
        return "text-foreground/80";
    }
    "text-foreground/20"
}

#[component]
fn PriceMarks(price: Tier) -> Element {
    rsx! {
        span { class: "inline-flex font-mono text-[11px] leading-none",
            span { aria_hidden: "true",
                for tier in TIERS {
                    span { class: price_tone_of(tier <= price), "$" }
                }
            }
            span { class: "sr-only", {price_word_of(price)} }
        }
    }
}

#[component]
fn CapabilityChips(model: ModelOption) -> Element {
    rsx! {
        span { class: "flex flex-wrap gap-1",
            for capability in model.capabilities.iter().copied() {
                Badge {
                    variant: BadgeVariant::Secondary,
                    class: "h-[18px] px-1.5 text-[11px] font-normal",
                    {capability_label_of(capability)}
                }
            }
        }
    }
}

#[component]
fn ModelFacts(model: ModelOption) -> Element {
    let context = context_label_of(model.context_tokens);
    rsx! {
        span { class: "text-muted-foreground flex flex-wrap items-center gap-x-2.5 gap-y-1 text-xs",
            span { class: "tabular-nums",
                "{context}"
                span { class: "sr-only", " tokens of context" }
            }
            SpeedBars { speed: model.speed }
            PriceMarks { price: model.price }
        }
    }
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
fn HasMark(has: bool, label: &'static str) -> Element {
    if has {
        return rsx! {
            span { class: "text-success-foreground inline-flex",
                CheckIcon { class: "size-3.5", stroke_width: 2.25 }
                span { class: "sr-only", "{label}: yes" }
            }
        };
    }
    rsx! {
        span { class: "text-muted-foreground/50 inline-flex",
            MinusIcon { class: "size-3.5" }
            span { class: "sr-only", "{label}: no" }
        }
    }
}

/// A row of the comparison.
#[derive(Clone, Copy, PartialEq)]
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

#[component]
fn FactCell(fact: Fact, model: ModelOption) -> Element {
    match fact {
        Fact::Context => {
            let context = context_label_of(model.context_tokens);
            rsx! {
                td { class: "text-foreground tabular-nums", "{context}" }
            }
        }
        Fact::Speed => rsx! {
            td {
                SpeedBars { speed: model.speed }
            }
        },
        Fact::Price => rsx! {
            td {
                PriceMarks { price: model.price }
            }
        },
        Fact::Has(capability) => {
            let has = model.capabilities.contains(&capability);
            let label = capability_label_of(capability);
            rsx! {
                td {
                    HasMark { has, label }
                }
            }
        }
    }
}

fn caption_of(picked: ModelOption, other: Option<ModelOption>) -> String {
    let other_name = other.map(|model| model.name);
    let other_name = other_name.unwrap_or("another model");
    format!("Compare {} with {other_name}", picked.name)
}

fn lead_of(index: usize) -> &'static str {
    match index {
        0 => "Current",
        1 => "Looking at",
        _ => "",
    }
}

fn columns_of(picked: ModelOption, other: Option<ModelOption>) -> Vec<ModelOption> {
    let mut columns = vec![picked];
    columns.extend(other);
    columns
}

/// The picked model beside the highlighted one, fact by fact.
#[component]
fn CompareTable(picked: ModelOption, other: Option<ModelOption>) -> Element {
    let caption = caption_of(picked, other);
    let columns = columns_of(picked, other);
    let facts = facts_of();
    rsx! {
        table { class: "w-full table-fixed text-xs",
            caption { class: "sr-only", "{caption}" }
            thead {
                tr {
                    th {
                        scope: "col",
                        class: "w-24 pb-2 text-start font-normal",
                        span { class: "sr-only", "Fact" }
                    }
                    for (index, model) in columns.iter().copied().enumerate() {
                        th {
                            key: "{index}",
                            scope: "col",
                            class: "pb-2 text-start align-bottom font-medium",
                            span { class: "text-muted-foreground block text-[11px] font-normal",
                                {lead_of(index)}
                            }
                            span { class: "flex items-center gap-1.5",
                                LabTile { lab: model.lab, size: BrandTileSize::Sm }
                                span { class: "truncate",
                                    Swap { swap_key: model.id, {model.name} }
                                }
                            }
                        }
                    }
                }
            }
            tbody { class: "text-muted-foreground",
                for fact in facts {
                    tr { class: "h-7",
                        th { scope: "row", class: "text-start font-normal", {fact_label_of(fact)} }
                        for (index, model) in columns.iter().copied().enumerate() {
                            FactCell { key: "{index}", fact, model }
                        }
                    }
                }
            }
        }
    }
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
fn step_of(key: &Key) -> isize {
    match key {
        Key::ArrowDown => 1,
        Key::ArrowUp => -1,
        _ => 0,
    }
}

#[derive(Clone, Copy, PartialEq)]
struct PanelActions {
    move_by: Callback<isize>,
    highlight: Callback<&'static str>,
    search: Callback<String>,
    pick_highlighted: Callback<()>,
    compare: Callback<bool>,
}

/// Runs what the keys of the panel do while it is shown, for a
/// demonstration. Does nothing while no panel is shown.
#[derive(Clone, Copy, PartialEq)]
struct ModelPickerHandle {
    actions: CopyValue<Option<PanelActions>>,
}

impl ModelPickerHandle {
    fn act(&self, run: impl FnOnce(PanelActions)) {
        let Some(actions) = self.actions.cloned() else {
            return;
        };
        run(actions);
    }
}

fn use_picker_handle() -> ModelPickerHandle {
    let actions = use_hook(|| CopyValue::new(None));
    ModelPickerHandle { actions }
}

/// The highlight under the active row, gliding from the one active before.
#[component]
fn Highlight(travel: TravelGroup, transition: Transition) -> Element {
    let mark = use_travel(travel, transition);
    rsx! {
        span {
            "data-ndekoui-travel": mark.mark(),
            onmounted: move |event| mark.on_mounted(event),
            aria_hidden: "true",
            class: HIGHLIGHT,
        }
    }
}

/// One model of the list: its name, hint, facts and skills.
#[component]
fn ModelRow(
    model: ModelOption,
    option_id: String,
    is_active: bool,
    is_picked: bool,
    query: String,
    highlight: TravelGroup,
    travel: Transition,
    on_activate: EventHandler<&'static str>,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let model_id = model.id;
    // A mark present on the row's first render is simply there, as inside
    // `AnimatePresence initial={false}`.
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    rsx! {
        div {
            id: option_id,
            role: "option",
            aria_selected: "{is_active}",
            onpointermove: move |_| on_activate.call(model_id),
            onmousedown: move |event: MouseEvent| event.prevent_default(),
            onclick: move |_| on_pick.call(model_id),
            class: ROW,
            if is_active {
                Highlight { travel: highlight, transition: travel }
            }
            span { class: "relative flex min-w-0 flex-1 flex-col gap-1",
                span { class: "flex items-baseline gap-2",
                    span { class: "shrink-0 text-[13px] font-medium",
                        Marked { text: model.name.to_string(), query }
                    }
                    span { class: "text-muted-foreground min-w-0 truncate text-xs", "{model.hint}" }
                }
                ModelFacts { model }
                CapabilityChips { model }
            }
            if is_picked {
                DrawnCheck {
                    label: "Current model",
                    class: "relative mt-0.5",
                    starts_at_rest,
                }
            }
        }
    }
}

/// The models of one lab, under the lab's name.
#[component]
fn ModelGroupRows(
    lab: Lab,
    base_id: String,
    picked_id: &'static str,
    active_id: Option<&'static str>,
    query: String,
    highlight: TravelGroup,
    travel: Transition,
    on_activate: EventHandler<&'static str>,
    on_pick: EventHandler<&'static str>,
) -> Element {
    let heading_id = format!("{base_id}-lab-{}", lab.id.key());
    let heading_class = cn(&[MENU_LABEL, "flex items-center gap-1.5"]);
    let models = models_of_lab(lab.id, &query);
    rsx! {
        div { role: "group", aria_labelledby: heading_id.clone(),
            p { id: heading_id, class: heading_class,
                LabTile { lab: lab.id, size: BrandTileSize::Sm }
                {lab.name}
            }
            for model in models {
                ModelRow {
                    key: "{model.id}",
                    model,
                    option_id: option_id_of(&base_id, model.id),
                    is_active: active_id == Some(model.id),
                    is_picked: picked_id == model.id,
                    query: query.clone(),
                    highlight,
                    travel,
                    on_activate,
                    on_pick,
                }
            }
        }
    }
}

/// The search, the models lab by lab, and the comparison of the picked
/// model with the highlighted one.
#[component]
fn ModelPanel(
    picked_id: &'static str,
    on_pick: EventHandler<&'static str>,
    layout: PickerSurface,
    search_id: String,
    handle: ModelPickerHandle,
    is_demonstrated: bool,
) -> Element {
    let mut query = use_signal(String::new);
    let mut active_id = use_signal(|| picked_id);
    let mut is_comparing = use_signal(|| false);
    let base_id = use_id();
    let list_id = format!("{base_id}-list");
    let highlight = use_travel_group();
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = highlight_travel_of(should_reduce_motion());
    let typed = query.cloned();
    let visible = visible_of(&typed);
    let shown_labs = shown_labs_of(&typed);
    let active = active_of(&visible, active_id());
    let active_model_id = active.map(|model| model.id);
    let active_option_id = active.map(|model| option_id_of(&base_id, model.id));
    let picked = model_of(picked_id);
    let other = compare_other_of(active, picked, &visible);
    let is_empty = visible.is_empty();
    let results = results_line_of(visible.len(), &typed);
    let spoken = spoken_unless(is_demonstrated, &results).to_string();
    let width = panel_width_of(is_comparing(), layout);
    let panel_class = cn(&["flex flex-col", width]);
    use_active_row_in_view(&list_id, active_option_id.clone());
    let scrolled_list = list_id.clone();
    let mut change_query = move |next: String| {
        query.set(next);
        run_with_id(SCROLL_TO_TOP, scrolled_list.clone());
    };
    let focused_field = search_id.clone();
    let mut clear_search = move || {
        query.set(String::new());
        run_with_id(FOCUS_FIELD, focused_field.clone());
    };
    let move_callback = use_callback(move |step: isize| {
        let typed = query.peek().clone();
        let shown = visible_of(&typed);
        let current = active_of(&shown, *active_id.peek());
        let current_id = current.map(|model| model.id);
        let current_index = shown.iter().position(|model| Some(model.id) == current_id);
        let Some(next_index) = wrapped_index_of(current_index, step, shown.len()) else {
            return;
        };
        let next = shown[next_index];
        active_id.set(next.id);
    });
    let pick_callback = use_callback(move |()| {
        let typed = query.peek().clone();
        let shown = visible_of(&typed);
        let Some(model) = active_of(&shown, *active_id.peek()) else {
            return;
        };
        on_pick.call(model.id);
    });
    let highlight_callback = use_callback(move |id: &'static str| active_id.set(id));
    let search_callback = use_callback(move |next: String| change_query(next));
    let compare_callback = use_callback(move |is_on: bool| is_comparing.set(is_on));
    let mut kept = handle.actions;
    kept.set(Some(PanelActions {
        move_by: move_callback,
        highlight: highlight_callback,
        search: search_callback,
        pick_highlighted: pick_callback,
        compare: compare_callback,
    }));
    use_drop(move || {
        let mut kept = handle.actions;
        let _ = kept.try_write().map(|mut actions| *actions = None);
    });
    let handle_search_keys = move |event: KeyboardEvent| {
        let key = event.key();
        let step = step_of(&key);
        if step != 0 {
            event.prevent_default();
            move_callback.call(step);
            return;
        }
        if key == Key::Enter {
            event.prevent_default();
            pick_callback.call(());
        }
    };
    let labs = shown_labs.into_iter().map(|lab| (lab.id.key(), lab));
    rsx! {
        AnimatedSize { axis: size_axis_of(layout),
            div { class: panel_class,
                div { class: header_class_of(layout),
                    p { class: "text-sm font-medium", "Choose a model" }
                    label { class: "text-muted-foreground flex cursor-pointer items-center gap-2 text-xs",
                        "Compare"
                        Switch {
                            checked: is_comparing(),
                            on_checked_change: move |checked: bool| is_comparing.set(checked),
                        }
                    }
                }
                div { class: "relative px-3 pb-2",
                    SearchIcon { class: "text-muted-foreground pointer-events-none absolute start-5.5 top-4 size-4 -translate-y-1/2" }
                    Input {
                        id: search_id.clone(),
                        role: "combobox",
                        aria_expanded: "true",
                        aria_controls: list_id.clone(),
                        aria_activedescendant: active_option_id,
                        aria_autocomplete: "list",
                        aria_label: "Search models",
                        value: typed.clone(),
                        on_value_change: move |next: String| search_callback.call(next),
                        onkeydown: handle_search_keys,
                        placeholder: "Search by name, lab or skill",
                        class: "ps-8",
                    }
                }
                div { class: body_class_of(layout),
                    div { class: "min-w-0 flex-1",
                        div {
                            id: list_id.clone(),
                            role: "listbox",
                            aria_label: "Models",
                            class: "relative max-h-72 overflow-y-auto px-1.5 pb-1.5",
                            for (lab_key, lab) in labs {
                                ModelGroupRows {
                                    key: "{lab_key}",
                                    lab,
                                    base_id: base_id.clone(),
                                    picked_id,
                                    active_id: active_model_id,
                                    query: typed.clone(),
                                    highlight,
                                    travel,
                                    on_activate: move |id: &'static str| active_id.set(id),
                                    on_pick,
                                }
                            }
                            if is_empty {
                                div { class: "flex flex-col items-center gap-2 px-4 py-6 text-center",
                                    p { class: "text-muted-foreground text-[13px]",
                                        "{results}"
                                    }
                                    Button {
                                        r#type: "button",
                                        variant: ButtonVariant::Outline,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| clear_search(),
                                        XIcon {}
                                        "Clear the search"
                                    }
                                }
                            }
                        }
                    }
                    if is_comparing() {
                        div { class: compare_class_of(layout),
                            CompareTable { picked, other }
                        }
                    }
                }
                p { class: "text-muted-foreground px-3 pt-1 pb-3 text-[11px]",
                    "Context, speed and price are illustrative"
                }
            }
            LiveRegion { message: spoken }
        }
    }
}

/// The lab's tile, the model's name and the chevron of the picker's
/// trigger.
#[component]
fn TriggerFace(model: ModelOption) -> Element {
    rsx! {
        LabTile { lab: model.lab }
        WordRoll { text: model.name.to_string() }
        ChevronsUpDownIcon { class: "text-muted-foreground size-3.5" }
    }
}

fn trigger_label_of(model: ModelOption) -> String {
    format!("Model: {}, change", model.name)
}

/// A model picker: a dialog under 640px and a popover above unless
/// `opens_as` says which, or a panel in the page.
#[component]
fn ModelPicker(
    value: &'static str,
    on_value_change: EventHandler<&'static str>,
    opens_as: Option<PickerSurface>,
    handle: ModelPickerHandle,
    is_demonstrated: bool,
) -> Element {
    let mut is_open = use_signal(|| false);
    let mut is_inline_open = use_signal(|| true);
    let search_id = use_id();
    let panel_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let inline_motion = row_presence_of(should_reduce_motion());
    let inline_presence = use_presence(is_inline_open(), inline_motion);
    let is_wide = use_is_wide();
    let surface = surface_of(opens_as, is_wide());
    let picked = model_of(value);
    let trigger_label = trigger_label_of(picked);
    let focus_id = search_id.clone();
    let focus_search = use_callback(move |_: Option<InteractionType>| {
        let target_id = focus_id.clone();
        InitialFocusTarget::Element(target_id)
    });
    let pick = move |model_id: &'static str| {
        on_value_change.call(model_id);
        is_open.set(false);
    };
    let trigger_look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
    let trigger_class = cn(&[&trigger_look, TRIGGER_CLASS]);
    let panel = rsx! {
        ModelPanel {
            picked_id: value,
            on_pick: pick,
            layout: surface,
            search_id: search_id.clone(),
            handle,
            is_demonstrated,
        }
    };
    match surface {
        PickerSurface::Inline => rsx! {
            div { class: "flex flex-col gap-2",
                div {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        class: TRIGGER_CLASS,
                        aria_label: trigger_label,
                        aria_expanded: "{is_inline_open}",
                        aria_controls: panel_id.clone(),
                        onclick: move |_| is_inline_open.toggle(),
                        TriggerFace { model: picked }
                    }
                }
                if inline_presence.is_mounted() {
                    div {
                        id: panel_id,
                        role: "group",
                        aria_label: "Choose a model",
                        class: "overflow-hidden",
                        style: inline_presence.style(),
                        "data-ndekoui-presence": inline_presence.mark(),
                        onmounted: move |mounted| inline_presence.on_mounted(mounted),
                        div { class: "bg-foreground/[0.03] dark:bg-foreground/[0.05] rounded-lg",
                            {panel}
                        }
                    }
                }
            }
        },
        PickerSurface::Dialog => rsx! {
            Dialog {
                open: is_open(),
                on_open_change: move |open: bool| is_open.set(open),
                DialogTrigger { class: trigger_class, aria_label: trigger_label,
                    TriggerFace { model: picked }
                }
                DialogContent {
                    initial_focus: focus_search,
                    class: "max-w-md p-0",
                    content_class: "gap-0",
                    animate_size: false,
                    DialogTitle { class: "sr-only", "Choose a model" }
                    {panel}
                }
            }
        },
        PickerSurface::Popover => rsx! {
            Popover {
                open: is_open(),
                on_open_change: move |(open, _): (bool, OpenChangeReason)| is_open.set(open),
                PopoverTrigger { class: trigger_class, aria_label: trigger_label,
                    TriggerFace { model: picked }
                }
                PopoverContent {
                    initial_focus: focus_search,
                    align: Align::Start,
                    class: "w-auto p-0",
                    PopoverTitle { class: "sr-only", "Choose a model" }
                    {panel}
                }
            }
        },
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
    let move_down = move || picker.act(|actions| actions.move_by.call(1));
    let mut steps = vec![
        AutoplayStep::new(1400.0, move_down),
        AutoplayStep::new(520.0, move_down),
        AutoplayStep::new(520.0, move_down),
    ];
    let prefixes = prefixes_of(DEMO_SEARCH);
    for (index, typed) in prefixes.into_iter().enumerate() {
        let after = key_delay_of(index, 900, 110) as f64;
        steps.push(AutoplayStep::new(after, move || {
            picker.act(|actions| actions.search.call(typed.clone()))
        }));
    }
    steps.extend([
        AutoplayStep::new(900.0, move || {
            picker.act(|actions| actions.pick_highlighted.call(()))
        }),
        AutoplayStep::new(1300.0, move || {
            picker.act(|actions| actions.search.call(String::new()))
        }),
        AutoplayStep::new(800.0, move || {
            picker.act(|actions| actions.compare.call(true))
        }),
        AutoplayStep::new(2200.0, move || {
            picker.act(|actions| actions.compare.call(false))
        }),
        AutoplayStep::new(600.0, hold),
    ]);
    steps
}

/// A model picker that opens inline, as a popover or as a dialog: a
/// search, models lab by lab with their context, speed and price, and a
/// comparison with the picked model.
#[component]
pub fn Prompt03() -> Element {
    let mut model_id = use_signal(|| START_MODEL);
    let mut surface = use_signal(|| String::from("inline"));
    let picker = use_picker_handle();
    let model = model_of(model_id());
    let summary = summary_of(model);
    let steps = steps_of(picker);
    let options = AutoplayOptions::new().loop_after(2400.0).on_reset(move || {
        model_id.set(START_MODEL);
        picker.act(|actions| actions.compare.call(false));
        picker.act(|actions| actions.search.call(String::new()));
        picker.act(|actions| actions.highlight.call(START_MODEL));
    });
    let autoplay = use_autoplay(steps, options);
    let kept = use_kept_height();
    let note = format!("{} picked", model.name);
    let spoken = spoken_unless(autoplay.is_autoplaying(), &note).to_string();
    let choice = surface.cloned();
    let opens_as = as_of(&choice);

    rsx! {
        div {
            class: "flex w-full max-w-[24rem] flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event: MountedEvent| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div { class: "bg-card hairline-ring ring-border flex flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                div { class: "flex flex-col gap-1.5",
                    p { class: "text-muted-foreground text-xs", "Answers come from" }
                    div {
                        ModelPicker {
                            value: model_id(),
                            on_value_change: move |id: &'static str| model_id.set(id),
                            opens_as,
                            handle: picker,
                            is_demonstrated: autoplay.is_autoplaying(),
                        }
                    }
                }
                p { class: "text-muted-foreground text-xs",
                    WordRoll { text: summary }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-x-3 gap-y-1.5 px-1",
                p { class: "text-muted-foreground text-xs", "Opens as" }
                Segments {
                    value: choice,
                    segments: surface_segments(),
                    on_value_change: move |next: String| surface.set(next),
                    label: "Opens as",
                    class: "w-64 max-w-full",
                    item_class: "px-1.5",
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
