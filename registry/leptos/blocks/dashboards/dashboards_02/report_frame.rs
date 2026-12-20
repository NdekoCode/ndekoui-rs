use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{Blob, BlobPropertyBag, HtmlElement, Url};
use ndekoui_leptos::effect::start_timeout;
use ndekoui_leptos::icons::{CheckIcon, DownloadIcon, LoaderCircleIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

pub const REPORT_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const FIRST_LOAD_MS: u64 = 900;

const UPDATE_MS: u64 = 450;

const EXPORTED_NOTICE_MS: u64 = 1600;

const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

const CSV_TYPE: &str = "text/csv;charset=utf-8";

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const NOTE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const NOTE_OUT: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const NOTE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        x: Some(-4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        x: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: NOTE_IN,
    delay: 0.0,
    exit_transition: NOTE_OUT,
    exit_delay: 0.0,
};

/// Under reduced motion both the swap and the note only fade, on the fade's own timing.
const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: NOTE_IN,
    delay: 0.0,
    exit_transition: NOTE_OUT,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn note_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    NOTE_VARIANTS
}

fn load_delay_of(is_first_load: bool) -> u64 {
    if is_first_load {
        return FIRST_LOAD_MS;
    }
    UPDATE_MS
}

/// The query asked for, and the one whose result is on screen.
#[derive(Clone, Copy)]
pub struct SimulatedLoad<Query: Send + Sync + 'static> {
    pub requested: RwSignal<Query>,
    pub loaded: RwSignal<Option<Query>>,
}

impl<Query> SimulatedLoad<Query>
where
    Query: Clone + PartialEq + Send + Sync + 'static,
{
    pub fn is_first_load(&self) -> bool {
        self.loaded.with(Option::is_none)
    }

    pub fn is_updating(&self) -> bool {
        let requested = self.requested.get();
        let loaded = self.loaded.get();
        let Some(loaded) = loaded else {
            return false;
        };
        loaded != requested
    }
}

/// Stands in for a request: the first load shows a skeleton, a later change keeps the
/// previous result on screen until the next one arrives.
pub fn use_simulated_load<Query>(initial_query: Query) -> SimulatedLoad<Query>
where
    Query: Clone + PartialEq + Send + Sync + 'static,
{
    let requested = RwSignal::new(initial_query);
    let loaded = RwSignal::new(None::<Query>);
    let is_first_load = Memo::new(move |_| loaded.with(Option::is_none));
    Effect::new(move |_| {
        let query = requested.get();
        let first = is_first_load.get();
        let delay = load_delay_of(first);
        let timer = start_timeout(move || loaded.set(Some(query)), delay);
        on_cleanup(move || timer.clear());
    });
    SimulatedLoad { requested, loaded }
}

/// One choice of the period switch: the tab's value and its label.
#[derive(Clone)]
pub struct PeriodOption {
    pub id: &'static str,
    pub label: String,
}

/// The bar above a report: its title, what it covers, and its actions.
#[component]
pub fn ReportToolbar(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] meta: Signal<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6">
            <div class="flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-0.5">
                <h1 class="truncate text-lg font-semibold text-balance">{move || title.get()}</h1>
                <span class="text-muted-foreground text-xs tabular-nums">{move || meta.get()}</span>
            </div>
            <div class="ml-auto flex items-center gap-2">{children()}</div>
        </div>
    }
}

/// Says that a newer result is on its way while the previous one stays on screen.
#[component]
fn UpdatingNote(#[prop(into)] is_updating: Signal<bool>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || note_variants_of(should_reduce_motion.get()));
    let presence = use_presence(is_updating, motion);
    view! {
        <span role="status" class="text-muted-foreground flex text-xs">
            <Show when=move || presence.is_mounted()>
                <span
                    class="flex items-center gap-1.5"
                    style=move || presence.style()
                    node_ref=presence.node()
                >
                    <LoaderCircleIcon class="size-3.5 animate-spin" />
                    "Updating"
                </span>
            </Show>
        </span>
    }
}

/// The periods of a report as a segmented switch, with a note while the new period loads.
#[component]
pub fn PeriodSwitch(
    label: &'static str,
    options: &'static [PeriodOption],
    #[prop(into)] value: Signal<&'static str>,
    #[prop(into)] is_updating: Signal<bool>,
    on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let tab_value = Signal::derive(move || {
        let current = value.get();
        current.to_string()
    });
    let change_value = move |next_value: String| {
        let option = options.iter().find(|candidate| candidate.id == next_value);
        let Some(option) = option else {
            return;
        };
        on_value_change.run(option.id);
    };
    let tabs = move || {
        let tabs = options.iter().map(|option| {
            view! { <TabsTab value=option.id>{option.label.clone()}</TabsTab> }
        });
        tabs.collect_view()
    };
    view! {
        <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
            <Tabs value=tab_value on_value_change=change_value>
                <TabsList variant=TabsListVariant::Segmented attr:aria-label=label>
                    {tabs}
                </TabsList>
            </Tabs>
            <UpdatingNote is_updating=is_updating />
        </div>
    }
}

fn export_glyph_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "exported";
    }
    "export"
}

fn export_glyph_icon(key: &str) -> AnyView {
    match key {
        "exported" => view! { <CheckIcon /> }.into_any(),
        _ => view! { <DownloadIcon /> }.into_any(),
    }
}

fn export_label_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Downloaded";
    }
    "Export CSV"
}

/// Exports the report, then says so for a moment: the icon and the label swap together.
#[component]
pub fn ExportButton(
    #[prop(into)] disabled: Signal<bool>,
    on_export: Callback<()>,
) -> impl IntoView {
    let is_exported = RwSignal::new(false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || swap_variants_of(should_reduce_motion.get()));
    let glyph = Signal::derive(move || export_glyph_of(is_exported.get()));
    let label = Signal::derive(move || export_label_of(is_exported.get()));
    let glyph_swap = use_swap(glyph, |glyph: &&'static str| *glyph);
    let label_swap = use_swap(label, |label: &&'static str| *label);
    Effect::new(move |_| {
        if !is_exported.get() {
            return;
        }
        let timer = start_timeout(move || is_exported.set(false), EXPORTED_NOTICE_MS);
        on_cleanup(move || timer.clear());
    });
    view! {
        <Button
            variant=ButtonVariant::Outline
            disabled=disabled
            on_click=move |_| {
                on_export.run(());
                is_exported.set(true);
            }
        >
            <For each=move || glyph_swap.rows() key=|row| row.key let:row>
                <GlyphRow glyph=row.item presence=row.presence motion=motion />
            </For>
            <For each=move || label_swap.rows() key=|row| row.key let:row>
                <LabelRow label=row.item presence=row.presence motion=motion />
            </For>
        </Button>
    }
}

/// The icon of the export button, entering and leaving its place.
#[component]
fn GlyphRow(
    glyph: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span class="flex" style=move || presence.style() node_ref=presence.node()>
            {export_glyph_icon(glyph)}
        </span>
    }
}

/// The label of the export button, entering and leaving its place.
#[component]
fn LabelRow(
    label: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    view! {
        <span style=move || presence.style() node_ref=presence.node()>
            {label}
        </span>
    }
}

/// Spreadsheet apps run a cell that starts with these characters as a formula.
fn neutralized_cell_of(value: &str) -> String {
    let starts_like_formula = value.starts_with(FORMULA_PREFIXES);
    if starts_like_formula {
        return format!("'{value}");
    }
    value.to_string()
}

fn csv_cell_of(value: &str) -> String {
    let neutralized = neutralized_cell_of(value);
    let escaped = neutralized.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

fn csv_line_of(row: &[String]) -> String {
    let cells: Vec<String> = row.iter().map(|cell| csv_cell_of(cell)).collect();
    cells.join(",")
}

/// `URL.createObjectURL(new Blob([text], { type }))`.
fn csv_url_of(text: &str) -> Option<String> {
    let part = JsValue::from_str(text);
    let parts = Array::of1(&part);
    let options = BlobPropertyBag::new();
    options.set_type(CSV_TYPE);
    let file = Blob::new_with_str_sequence_and_options(&parts, &options).ok()?;
    Url::create_object_url_with_blob(&file).ok()
}

/// Builds the file in the browser and hands it to the download bar: nothing leaves the page.
pub fn download_csv(file_name: &str, rows: &[Vec<String>]) {
    let lines: Vec<String> = rows.iter().map(|row| csv_line_of(row)).collect();
    let text = lines.join("\n");
    let Some(url) = csv_url_of(&text) else {
        return;
    };
    let link = document().create_element("a");
    let Ok(link) = link else {
        return;
    };
    let _ = link.set_attribute("href", &url);
    let _ = link.set_attribute("download", file_name);
    let link = link.dyn_into::<HtmlElement>();
    let Ok(link) = link else {
        return;
    };
    link.click();
    start_timeout(
        move || {
            let _ = Url::revoke_object_url(&url);
        },
        0,
    );
}
