use dioxus::prelude::*;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{CheckIcon, DownloadIcon, LoaderCircleIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_presence, use_row_presence,
    use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

pub const REPORT_SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

const FIRST_LOAD_MS: u64 = 900;

const UPDATE_MS: u64 = 450;

const EXPORTED_NOTICE_MS: u64 = 1600;

const FORMULA_PREFIXES: [char; 4] = ['=', '+', '-', '@'];

/// Makes the file from what Rust sends, as React's `downloadCsv` does, and hands it to the
/// download bar.
const DOWNLOAD_SCRIPT: &str = r#"
const [fileName, text] = await dioxus.recv();
const file = new Blob([text], { type: "text/csv;charset=utf-8" });
const url = URL.createObjectURL(file);
const link = document.createElement("a");
link.href = url;
link.download = fileName;
link.click();
window.setTimeout(() => URL.revokeObjectURL(url), 0);
"#;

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
pub struct SimulatedLoad<Query: 'static> {
    pub requested: Signal<Query>,
    pub loaded: Signal<Option<Query>>,
}

impl<Query> SimulatedLoad<Query>
where
    Query: Clone + PartialEq + 'static,
{
    pub fn is_first_load(&self) -> bool {
        let loaded = self.loaded.read();
        loaded.is_none()
    }

    pub fn is_updating(&self) -> bool {
        let requested = self.requested.cloned();
        let loaded = self.loaded.cloned();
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
    Query: Clone + PartialEq + 'static,
{
    let requested = use_signal(|| initial_query);
    let mut loaded = use_signal(|| None::<Query>);
    let is_first_load = use_memo(move || loaded.read().is_none());
    use_cleanup_effect(move || {
        let query = requested.cloned();
        let first = is_first_load();
        let delay = load_delay_of(first);
        let timer = start_timeout(move || loaded.set(Some(query)), delay);
        on_cleanup(move || timer.clear());
    });
    SimulatedLoad { requested, loaded }
}

/// One choice of the period switch: the tab's value and its label.
#[derive(Clone, Copy, PartialEq)]
pub struct PeriodOption {
    pub id: &'static str,
    pub label: &'static str,
}

/// The bar above a report: its title, what it covers, and its actions.
#[component]
pub fn ReportToolbar(title: &'static str, meta: String, children: Element) -> Element {
    rsx! {
        div { class: "hairline-b border-border flex flex-wrap items-center gap-x-3 gap-y-2 px-4 py-3 md:px-6",
            div { class: "flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-0.5",
                h1 { class: "truncate text-lg font-semibold text-balance", "{title}" }
                span { class: "text-muted-foreground text-xs tabular-nums", "{meta}" }
            }
            div { class: "ml-auto flex items-center gap-2", {children} }
        }
    }
}

/// Says that a newer result is on its way while the previous one stays on screen.
#[component]
fn UpdatingNote(is_updating: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = note_variants_of(should_reduce_motion());
    let presence = use_presence(is_updating, motion);
    rsx! {
        span { role: "status", class: "text-muted-foreground flex text-xs",
            if presence.is_mounted() {
                span {
                    class: "flex items-center gap-1.5",
                    style: presence.style(),
                    "data-ndekoui-presence": presence.mark(),
                    onmounted: move |event| presence.on_mounted(event),
                    LoaderCircleIcon { class: "size-3.5 animate-spin" }
                    "Updating"
                }
            }
        }
    }
}

/// The periods of a report as a segmented switch, with a note while the new period loads.
#[component]
pub fn PeriodSwitch(
    label: &'static str,
    options: &'static [PeriodOption],
    value: &'static str,
    is_updating: bool,
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let change_value = move |next_value: String| {
        let option = options.iter().find(|candidate| candidate.id == next_value);
        let Some(option) = option else {
            return;
        };
        on_value_change.call(option.id);
    };
    rsx! {
        div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
            Tabs { value: "{value}", on_value_change: change_value,
                TabsList { variant: TabsListVariant::Segmented, aria_label: label,
                    for option in options.iter() {
                        TabsTab { key: "{option.id}", value: option.id, "{option.label}" }
                    }
                }
            }
            UpdatingNote { is_updating }
        }
    }
}

fn export_glyph_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "exported";
    }
    "export"
}

fn export_glyph_icon(key: &str) -> Element {
    match key {
        "exported" => rsx! {
            CheckIcon {}
        },
        _ => rsx! {
            DownloadIcon {}
        },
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
pub fn ExportButton(disabled: bool, on_export: EventHandler<()>) -> Element {
    let mut is_exported = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = swap_variants_of(should_reduce_motion());
    let glyph = export_glyph_of(is_exported());
    let label = export_label_of(is_exported());
    let glyph_swap = use_swap(&glyph, |glyph: &&'static str| *glyph);
    let label_swap = use_swap(&label, |label: &&'static str| *label);
    let glyph_rows = glyph_swap.rows();
    let label_rows = label_swap.rows();
    use_cleanup_effect(move || {
        if !is_exported() {
            return;
        }
        let timer = start_timeout(move || is_exported.set(false), EXPORTED_NOTICE_MS);
        on_cleanup(move || timer.clear());
    });
    rsx! {
        Button {
            variant: ButtonVariant::Outline,
            disabled,
            onclick: move |_| {
                on_export.call(());
                is_exported.set(true);
            },
            for row in glyph_rows {
                GlyphRow {
                    key: "{row.key}",
                    glyph: row.item,
                    presence: row.presence,
                    motion,
                }
            }
            for row in label_rows {
                LabelRow {
                    key: "{row.key}",
                    label: row.item,
                    presence: row.presence,
                    motion,
                }
            }
        }
    }
}

/// The icon of the export button, entering and leaving its place.
#[component]
fn GlyphRow(glyph: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {export_glyph_icon(glyph)}
        }
    }
}

/// The label of the export button, entering and leaving its place.
#[component]
fn LabelRow(label: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{label}"
        }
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

/// Builds the file in the browser and hands it to the download bar: nothing leaves the page.
pub fn download_csv(file_name: &str, rows: &[Vec<String>]) {
    let lines: Vec<String> = rows.iter().map(|row| csv_line_of(row)).collect();
    let text = lines.join("\n");
    let file = (file_name.to_string(), text);
    let script = document::eval(DOWNLOAD_SCRIPT);
    let _ = script.send(file);
}
