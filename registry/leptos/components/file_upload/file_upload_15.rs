use std::time::Duration;

use leptos::ev;
use leptos::html::{Div, Input};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use ndekoui_leptos::file_drop::{File, take_picked_files};
use ndekoui_leptos::icons::{
    CheckIcon, FileSpreadsheetIcon, FileTextIcon, ImageIcon, UploadIcon, XIcon,
};
use ndekoui_leptos::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::motion_presets::{row_presence_of, spring_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::progress::Progress;

const MAX_ENTRIES: usize = 6;

const VISIBLE_SHEETS: usize = 3;

const TICK_MS: u64 = 200;

const LOOP_AFTER_MS: f64 = 2600.0;

const FILES_TYPE: &str = "Files";

const SPREADSHEET_EXTENSIONS: [&str; 2] = [".xlsx", ".csv"];

const PICTURE_EXTENSIONS: [&str; 6] = [".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg"];

const DEMO_REPORT: DemoFile = DemoFile {
    name: "Q3 report.pdf",
    bytes: 1_240_000,
};

const DEMO_PHOTO: DemoFile = DemoFile {
    name: "Team photo.png",
    bytes: 3_410_000,
};

const DEMO_BUDGET: DemoFile = DemoFile {
    name: "Budget.xlsx",
    bytes: 310_000,
};

/// Where each of the visible sheets rests in the folder, the newest first,
/// as motion writes its transform, and where it sinks as it leaves.
const SHEET_POSES: [SheetPose; VISIBLE_SHEETS] = [
    SheetPose {
        rest: &[("opacity", "1"), ("transform", "translateY(-10px)")],
        exit: &[("opacity", "0"), ("transform", "translateY(10px)")],
    },
    SheetPose {
        rest: &[
            ("opacity", "1"),
            (
                "transform",
                "translateX(-12px) translateY(-6px) rotate(-5deg)",
            ),
        ],
        exit: &[
            ("opacity", "0"),
            (
                "transform",
                "translateX(-12px) translateY(10px) rotate(-5deg)",
            ),
        ],
    },
    SheetPose {
        rest: &[
            ("opacity", "1"),
            (
                "transform",
                "translateX(12px) translateY(-4px) rotate(5deg)",
            ),
        ],
        exit: &[
            ("opacity", "0"),
            (
                "transform",
                "translateX(12px) translateY(10px) rotate(5deg)",
            ),
        ],
    },
];

const FALL_FROM: Target = Target {
    css: &[
        ("opacity", "0"),
        ("transform", "translateY(-96px) rotate(-10deg)"),
    ],
    ..Target::NONE
};

const TAB: &str = "absolute start-0 top-0 h-5 w-16 rounded-t-md bg-[color-mix(in_oklab,var(--primary)_32%,var(--card))]";

const BACK: &str = "absolute inset-x-0 top-3 bottom-0 rounded-lg rounded-ss-none bg-[color-mix(in_oklab,var(--primary)_32%,var(--card))]";

const SHEET: &str = "bg-card hairline-ring ring-border absolute inset-x-6 bottom-3 flex h-[4.5rem] origin-bottom flex-col gap-1.5 rounded-md p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const FLAP: &str = "hairline-ring ring-primary/30 absolute inset-x-0 bottom-0 z-20 flex h-[4.75rem] origin-bottom flex-col items-start justify-end rounded-lg p-3 text-start bg-[color-mix(in_oklab,var(--primary)_14%,var(--card))] transition-transform duration-300 ease-(--ease-out-strong) [transform:perspective(500px)_rotateX(0deg)] group-data-[tipped=true]/folder:[transform:perspective(500px)_rotateX(-24deg)]";

const DROP_ZONE: &str = "hairline-border border-foreground/20 relative flex flex-col items-center gap-3 rounded-xl border-dashed px-4 pt-12 pb-4 transition-[background-color,border-color] duration-200 ease-(--ease-out-strong) data-[over=true]:border-primary/50 data-[over=true]:bg-primary/[0.04]";

/// A file of the folder's list.
#[derive(Clone, Debug, PartialEq)]
struct UploadEntry {
    id: String,
    name: String,
    bytes: u64,
    starts_done: bool,
}

/// A file the demonstration drops in.
#[derive(Clone, Copy)]
struct DemoFile {
    name: &'static str,
    bytes: u64,
}

/// A file a person picks or drops.
struct PickedFile {
    name: String,
    bytes: u64,
}

/// A look given as CSS text, as motion writes it.
type CssLook = &'static [(&'static str, &'static str)];

#[derive(Clone, Copy)]
struct SheetPose {
    rest: CssLook,
    exit: CssLook,
}

#[derive(Clone, Copy)]
enum KindIcon {
    Spreadsheet,
    Picture,
    Text,
}

fn entry_of(name: &str, bytes: u64, starts_done: bool, id: String) -> UploadEntry {
    UploadEntry {
        id,
        name: name.to_string(),
        bytes,
        starts_done,
    }
}

fn demo_entry_of(file: &DemoFile, starts_done: bool) -> UploadEntry {
    let id = file.name.to_string();
    entry_of(file.name, file.bytes, starts_done, id)
}

fn resting_entries() -> Vec<UploadEntry> {
    let files = [DEMO_REPORT, DEMO_PHOTO, DEMO_BUDGET];
    files.iter().map(|file| demo_entry_of(file, true)).collect()
}

fn file_count_of(count: usize) -> String {
    if count == 0 {
        return "No files yet".to_string();
    }
    if count == 1 {
        return "1 file".to_string();
    }
    format!("{count} files")
}

fn size_label_of(bytes: u64) -> String {
    let megabytes = bytes as f64 / 1_000_000.0;
    if megabytes >= 1.0 {
        return format!("{megabytes:.1} MB");
    }
    let kilobytes = (bytes as f64 / 1000.0).round();
    format!("{kilobytes} KB")
}

fn has_extension(name: &str, extensions: &[&str]) -> bool {
    extensions.iter().any(|extension| name.ends_with(extension))
}

fn kind_of(name: &str) -> KindIcon {
    let lower = name.to_lowercase();
    if has_extension(&lower, &SPREADSHEET_EXTENSIONS) {
        return KindIcon::Spreadsheet;
    }
    if has_extension(&lower, &PICTURE_EXTENSIONS) {
        return KindIcon::Picture;
    }
    KindIcon::Text
}

fn kind_icon_of(kind: KindIcon) -> AnyView {
    match kind {
        KindIcon::Spreadsheet => view! { <FileSpreadsheetIcon class="size-4" /> }.into_any(),
        KindIcon::Picture => view! { <ImageIcon class="size-4" /> }.into_any(),
        KindIcon::Text => view! { <FileTextIcon class="size-4" /> }.into_any(),
    }
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
}

fn is_file_drag(event: &ev::DragEvent) -> bool {
    let Some(transfer) = event.data_transfer() else {
        return false;
    };
    let types = transfer.types();
    let files_type = JsValue::from_str(FILES_TYPE);
    types.includes(&files_type, 0)
}

fn picked_file_of(file: &File) -> PickedFile {
    PickedFile {
        name: file.name(),
        bytes: file.size() as u64,
    }
}

fn dropped_files_of(event: &ev::DragEvent) -> Vec<PickedFile> {
    let transfer = event.data_transfer();
    let list = transfer.and_then(|transfer| transfer.files());
    let Some(list) = list else {
        return Vec::new();
    };
    let count = list.length();
    let files = (0..count).filter_map(|index| list.get(index));
    files.map(|file| picked_file_of(&file)).collect()
}

/// The last sheets of the folder, the newest at the end.
fn sheet_entries_of(entries: &[UploadEntry]) -> Vec<UploadEntry> {
    let skipped = entries.len().saturating_sub(VISIBLE_SHEETS);
    entries[skipped..].to_vec()
}

/// The slot of a sheet, 0 for the newest, while it is still shown.
fn slot_of(sheets: &[UploadEntry], entry_id: &str) -> Option<usize> {
    let index = sheets.iter().position(|sheet| sheet.id == entry_id)?;
    let last_index = sheets.len() - 1;
    Some(last_index - index)
}

fn pose_of(slot: usize) -> SheetPose {
    let bounded = slot.min(VISIBLE_SHEETS - 1);
    SHEET_POSES[bounded]
}

fn sheet_motion_of(pose: SheetPose, transition: Transition) -> PresenceMotion {
    PresenceMotion {
        initial: FALL_FROM,
        animate: Target {
            css: pose.rest,
            ..Target::NONE
        },
        exit: Target {
            css: pose.exit,
            ..Target::NONE
        },
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
}

/// A sheet that stays moves to its new pose with `transition` once the
/// page is live, as motion animates a changed `animate`. The presence's own
/// transition, written after it, wins while the sheet falls in or leaves.
fn layer_style_of(slot: usize, is_live: bool, transition: Transition) -> String {
    let z_index = 10 - slot;
    let layer = format!("z-index:{z_index}");
    if !is_live {
        return layer;
    }
    let timing = transition.css_timing();
    let transform = timing.transition("transform");
    let opacity = timing.transition("opacity");
    format!("{layer};transition:{transform}, {opacity}")
}

fn step_of(name: &str) -> u32 {
    let length = name.encode_utf16().count();
    let remainder = length % 5;
    7 + remainder as u32
}

fn start_progress_of(starts_done: bool) -> u32 {
    if starts_done {
        return 100;
    }
    0
}

fn next_progress_of(current: u32, step: u32) -> u32 {
    let next = current + step;
    next.min(100)
}

/// A sheet of paper in the folder: it falls in, settles into its slot and
/// sinks out as newer sheets push it back.
#[component]
fn Sheet(
    entry: UploadEntry,
    presence: PresenceRow,
    sheets: Signal<Vec<UploadEntry>>,
    is_live: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let entry_id = entry.id.clone();
    // A sheet that leaves keeps the slot it had.
    let slot = Memo::new(move |previous: Option<&usize>| {
        let found = sheets.with(|shown| slot_of(shown, &entry_id));
        let kept = previous.copied().unwrap_or_default();
        found.unwrap_or(kept)
    });
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let motion = Signal::derive(move || {
        let pose = pose_of(slot.get());
        sheet_motion_of(pose, transition.get())
    });
    let presence = use_row_presence(presence, motion);
    let style = move || {
        let lead = layer_style_of(slot.get(), is_live.get(), transition.get());
        let look = presence.style();
        format!("{lead};{look}")
    };
    view! {
        <span aria-hidden="true" class=SHEET style=style node_ref=presence.node()>
            <span class="truncate text-[10px] leading-none font-medium">{entry.name}</span>
            <span class="bg-foreground/10 h-1 w-3/4 rounded-full" />
            <span class="bg-foreground/10 h-1 rounded-full" />
        </span>
    }
}

/// The folder: its newest sheets inside, and a flap that tips back while
/// files are over it.
#[component]
fn Folder(
    entries: RwSignal<Vec<UploadEntry>>,
    is_tipped: Signal<bool>,
    is_live: Signal<bool>,
) -> impl IntoView {
    let sheets = Signal::derive(move || entries.with(|all| sheet_entries_of(all)));
    let rows = use_presence_list(
        sheets,
        |entry: &UploadEntry| entry.id.clone(),
        PresenceMode::Sync,
    );
    let count_text = move || entries.with(|all| file_count_of(all.len()));
    view! {
        <div
            aria-hidden="true"
            data-tipped=move || bool_text(is_tipped.get())
            class="group/folder relative h-28 w-40 shrink-0"
        >
            <span class=TAB />
            <span class=BACK />
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <Sheet entry=row.item presence=row.presence sheets=sheets is_live=is_live />
            </For>
            <span class=FLAP>
                <span class="text-[13px] font-medium">"Project files"</span>
                <span class="text-foreground/70 text-xs tabular-nums">{count_text}</span>
            </span>
        </div>
    }
}

/// One file of the list, its bar filling while the piece is on screen.
#[component]
fn UploadRow(
    entry: UploadEntry,
    presence: PresenceRow,
    is_running: Signal<bool>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let progress = RwSignal::new(start_progress_of(entry.starts_done));
    let is_done = Memo::new(move |_| progress.get() >= 100);
    let step = step_of(&entry.name);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let is_still = is_done.get() || !is_running.get();
        if is_still {
            return;
        }
        let advance = move |current: &mut u32| *current = next_progress_of(*current, step);
        let tick = move || progress.update(advance);
        let delay = Duration::from_millis(TICK_MS);
        let interval = set_interval_with_handle(tick, delay).ok();
        on_cleanup(move || {
            if let Some(interval) = interval {
                interval.clear();
            }
        });
    });
    let progress_value = Signal::derive(move || f64::from(progress.get()));
    let percent_text = move || format!("{}%", progress.get());
    let kind = kind_of(&entry.name);
    let size_label = size_label_of(entry.bytes);
    let uploading_label = format!("Uploading {}", entry.name);
    let remove_label = format!("Remove {}", entry.name);
    let removed_id = entry.id;
    let remove = move |_| on_remove.run(removed_id.clone());
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="bg-foreground/[0.04] my-0.5 flex items-center gap-3 rounded-xl p-2 pe-1">
                <span
                    aria-hidden="true"
                    class="keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg"
                >
                    {kind_icon_of(kind)}
                </span>
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    <div class="flex items-baseline justify-between gap-2">
                        <span class="truncate text-[13px] font-medium">{entry.name}</span>
                        <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                            {size_label}
                        </span>
                    </div>
                    <Progress
                        value=progress_value
                        attr:aria-label=uploading_label
                        class="gap-0"
                        children=Box::new(|| ().into_any())
                    />
                </div>
                <span class="text-muted-foreground flex w-8 shrink-0 justify-center text-xs tabular-nums">
                    <Show when=move || is_done.get() fallback=percent_text>
                        <CheckIcon class="text-success-foreground size-4" />
                    </Show>
                </span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=remove_label
                    on_click=remove
                    class="text-muted-foreground hover:text-foreground"
                >
                    <XIcon />
                </Button>
            </div>
        </li>
    }
}

/// Files dropped on a folder fall in as sheets of paper while the flap
/// tips back, and each one uploads in the list below.
#[component]
pub fn FileUpload15() -> impl IntoView {
    let entries = RwSignal::new(resting_entries());
    let is_over = RwSignal::new(false);
    let is_demo_tipped = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let is_live = RwSignal::new(false);
    let input_ref = NodeRef::<Input>::new();
    let drag_depth = StoredValue::new(0_u32);
    let added_count = StoredValue::new(0_u32);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_live.set(true));
    let is_tipped = Signal::derive(move || is_over.get() || is_demo_tipped.get());
    let is_full = Signal::derive(move || entries.with(Vec::len) >= MAX_ENTRIES);
    let add_files = move |files: &[PickedFile]| {
        let mut added = Vec::new();
        for file in files {
            added_count.update_value(|count| *count += 1);
            let number = added_count.get_value();
            let id = format!("{}-{number}", file.name);
            added.push(entry_of(&file.name, file.bytes, false, id));
        }
        entries.update(|current| {
            current.extend(added);
            current.truncate(MAX_ENTRIES);
        });
    };
    let add_demo_files = move |files: &[DemoFile]| {
        let added = files.iter().map(|file| demo_entry_of(file, false));
        entries.update(|current| current.extend(added));
        is_demo_tipped.set(false);
    };
    let add_from_person = move |files: Vec<PickedFile>| {
        add_files(&files);
        let count_text = file_count_of(files.len());
        announcement.set(format!("{count_text} added to the folder"));
    };
    let remove_entry = Callback::new(move |id: String| {
        entries.update(|current| current.retain(|entry| entry.id != id));
    });
    let enter_zone = move |event: ev::DragEvent| {
        if !is_file_drag(&event) {
            return;
        }
        drag_depth.update_value(|depth| *depth += 1);
        is_over.set(true);
    };
    let leave_zone = move |_: ev::DragEvent| {
        drag_depth.update_value(|depth| *depth = depth.saturating_sub(1));
        let depth = drag_depth.get_value();
        if depth == 0 {
            is_over.set(false);
        }
    };
    let over_zone = move |event: ev::DragEvent| {
        if !is_file_drag(&event) {
            return;
        }
        event.prevent_default();
    };
    let drop_on_zone = move |event: ev::DragEvent| {
        event.prevent_default();
        drag_depth.set_value(0);
        is_over.set(false);
        let dropped = dropped_files_of(&event);
        add_from_person(dropped);
    };
    let pick_files = move |event: ev::Event| {
        let picked = take_picked_files(&event);
        let chosen = picked.iter().map(picked_file_of).collect();
        add_from_person(chosen);
    };
    let choose_files = move |_| {
        let Some(input) = input_ref.get_untracked() else {
            return;
        };
        input.click();
    };
    let start_over = move || {
        entries.set(resting_entries());
        is_demo_tipped.set(false);
    };
    let steps = vec![
        AutoplayStep::new(2600.0, move || entries.set(Vec::new())),
        AutoplayStep::new(900.0, move || is_demo_tipped.set(true)),
        AutoplayStep::new(1000.0, move || add_demo_files(&[DEMO_REPORT])),
        AutoplayStep::new(1500.0, move || is_demo_tipped.set(true)),
        AutoplayStep::new(1000.0, move || add_demo_files(&[DEMO_PHOTO, DEMO_BUDGET])),
        AutoplayStep::new(5200.0, || {}),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(start_over);
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    let is_running = autoplay.is_in_view;
    let rows = use_presence_list(
        entries,
        |entry: &UploadEntry| entry.id.clone(),
        PresenceMode::Sync,
    );
    view! {
        <div node_ref=autoplay.node_ref class="flex min-h-[27rem] w-full max-w-sm flex-col gap-3">
            <div
                data-over=move || bool_text(is_over.get())
                on:dragenter=enter_zone
                on:dragleave=leave_zone
                on:dragover=over_zone
                on:drop=drop_on_zone
                class=DROP_ZONE
            >
                <input
                    node_ref=input_ref
                    type="file"
                    multiple=true
                    tabindex="-1"
                    aria-hidden="true"
                    on:change=pick_files
                    class="sr-only"
                />
                <Folder entries=entries is_tipped=is_tipped is_live=is_live.into() />
                <div class="flex flex-col items-center gap-1 text-center">
                    <p class="text-[13px] font-medium">"Drop files on the folder"</p>
                    <p class="text-muted-foreground text-xs">"Up to " {MAX_ENTRIES} " files"</p>
                </div>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    disabled=is_full
                    on_click=choose_files
                >
                    <UploadIcon class="size-3.5 opacity-60" />
                    "Choose files"
                </Button>
            </div>
            <ul aria-label="Files in the folder" class="flex flex-col">
                <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                    <UploadRow
                        entry=row.item
                        presence=row.presence
                        is_running=is_running
                        on_remove=remove_entry
                    />
                </For>
            </ul>
            <LiveRegion message=announcement />
        </div>
    }
}
