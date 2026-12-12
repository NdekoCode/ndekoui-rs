use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::{FileData, use_window_file_drop};
use ndekoui_dioxus::icons::{
    CheckIcon, FileSpreadsheetIcon, FileTextIcon, ImageIcon, UploadIcon, XIcon,
};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence,
};
use ndekoui_dioxus::time::Ticker;
use ndekoui_dioxus::use_prefers_reduced_motion;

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

fn kind_icon_of(kind: KindIcon) -> Element {
    match kind {
        KindIcon::Spreadsheet => rsx! {
            FileSpreadsheetIcon { class: "size-4" }
        },
        KindIcon::Picture => rsx! {
            ImageIcon { class: "size-4" }
        },
        KindIcon::Text => rsx! {
            FileTextIcon { class: "size-4" }
        },
    }
}

fn bool_text(value: bool) -> &'static str {
    if value {
        return "true";
    }
    "false"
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

/// Fills the bar by `step` every tick, until the task is cancelled.
async fn fill_bar(mut progress: Signal<u32>, step: u32) {
    let mut ticker = Ticker::every_ms(TICK_MS);
    while ticker.next().await {
        let current = *progress.peek();
        progress.set(next_progress_of(current, step));
    }
}

fn stop(mut filler: CopyValue<Option<Task>>) {
    let running = filler.take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// Fills the bar while the piece is on screen and the file is not done.
fn use_bar_filling(progress: Signal<u32>, step: u32, is_done: bool, is_running: bool) {
    let mut filler = use_hook(|| CopyValue::new(None::<Task>));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&is_done, &is_running), move |(is_done, is_running)| {
        stop(filler);
        let is_still = is_done || !is_running;
        if is_still {
            return;
        }
        let task = spawn(fill_bar(progress, step));
        filler.set(Some(task));
    });
    use_effect(follow);
    use_drop(move || stop(filler));
}

fn add_files(
    mut entries: Signal<Vec<UploadEntry>>,
    mut added_count: CopyValue<u32>,
    files: &[FileData],
) {
    let mut added = Vec::new();
    for file in files {
        let number = added_count.cloned() + 1;
        added_count.set(number);
        let name = file.name();
        let id = format!("{name}-{number}");
        added.push(entry_of(&name, file.size(), false, id));
    }
    entries.with_mut(|current| {
        current.extend(added);
        current.truncate(MAX_ENTRIES);
    });
}

fn add_demo_files(
    mut entries: Signal<Vec<UploadEntry>>,
    mut is_demo_tipped: Signal<bool>,
    files: &[DemoFile],
) {
    let added = files.iter().map(|file| demo_entry_of(file, false));
    entries.with_mut(|current| current.extend(added));
    is_demo_tipped.set(false);
}

/// A sheet of paper in the folder: it falls in, settles into its slot and
/// sinks out as newer sheets push it back.
#[component]
fn Sheet(
    entry: UploadEntry,
    presence: PresenceRow,
    sheets: Vec<UploadEntry>,
    is_live: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    // A sheet that leaves keeps the slot it had.
    let mut kept_slot = use_hook(|| CopyValue::new(0_usize));
    let found = slot_of(&sheets, &entry.id);
    if let Some(slot) = found {
        kept_slot.set(slot);
    }
    let slot = kept_slot.cloned();
    let transition = spring_of(should_reduce_motion());
    let pose = pose_of(slot);
    let motion = sheet_motion_of(pose, transition);
    let presence = use_row_presence(presence, motion);
    let lead = layer_style_of(slot, is_live, transition);
    let look = presence.style();
    let style = format!("{lead};{look}");
    rsx! {
        span {
            aria_hidden: "true",
            class: SHEET,
            style,
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "truncate text-[10px] leading-none font-medium", "{entry.name}" }
            span { class: "bg-foreground/10 h-1 w-3/4 rounded-full" }
            span { class: "bg-foreground/10 h-1 rounded-full" }
        }
    }
}

/// The folder: its newest sheets inside, and a flap that tips back while
/// files are over it.
#[component]
fn Folder(entries: Vec<UploadEntry>, is_tipped: bool, is_live: bool) -> Element {
    let sheets = sheet_entries_of(&entries);
    let list = use_presence_list(
        &sheets,
        |entry: &UploadEntry| entry.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    let count_text = file_count_of(entries.len());
    rsx! {
        div {
            aria_hidden: "true",
            "data-tipped": bool_text(is_tipped),
            class: "group/folder relative h-28 w-40 shrink-0",
            span { class: TAB }
            span { class: BACK }
            for row in rows {
                Sheet {
                    key: "{row.key}",
                    entry: row.item,
                    presence: row.presence,
                    sheets: sheets.clone(),
                    is_live,
                }
            }
            span { class: FLAP,
                span { class: "text-[13px] font-medium", "Project files" }
                span { class: "text-foreground/70 text-xs tabular-nums", "{count_text}" }
            }
        }
    }
}

/// One file of the list, its bar filling while the piece is on screen.
#[component]
fn UploadRow(
    entry: UploadEntry,
    presence: PresenceRow,
    is_running: bool,
    on_remove: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let progress = use_signal(|| start_progress_of(entry.starts_done));
    let percent = progress();
    let is_done = percent >= 100;
    let step = step_of(&entry.name);
    use_bar_filling(progress, step, is_done, is_running);
    let kind = kind_of(&entry.name);
    let size_label = size_label_of(entry.bytes);
    let uploading_label = format!("Uploading {}", entry.name);
    let remove_label = format!("Remove {}", entry.name);
    let removed_id = entry.id.clone();
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "bg-foreground/[0.04] my-0.5 flex items-center gap-3 rounded-xl p-2 pe-1",
                span {
                    aria_hidden: "true",
                    class: "keycap-3d text-muted-foreground flex size-9 shrink-0 items-center justify-center rounded-lg",
                    {kind_icon_of(kind)}
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    div { class: "flex items-baseline justify-between gap-2",
                        span { class: "truncate text-[13px] font-medium", "{entry.name}" }
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{size_label}"
                        }
                    }
                    Progress {
                        value: f64::from(percent),
                        aria_label: uploading_label,
                        class: "gap-0",
                    }
                }
                span { class: "text-muted-foreground flex w-8 shrink-0 justify-center text-xs tabular-nums",
                    if is_done {
                        CheckIcon { class: "text-success-foreground size-4" }
                    } else {
                        "{percent}%"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: remove_label,
                    onclick: move |_| on_remove.call(removed_id.clone()),
                    class: "text-muted-foreground hover:text-foreground",
                    XIcon {}
                }
            }
        }
    }
}

/// Files dropped on a folder fall in as sheets of paper while the flap
/// tips back, and each one uploads in the list below.
///
/// Dioxus does not hand a drag's types to Rust, so any drag over the zone
/// tips the folder where React waits for one that carries files, and a
/// drop that brings no file adds nothing.
#[component]
pub fn FileUpload15() -> Element {
    let mut entries = use_signal(resting_entries);
    let mut is_over = use_signal(|| false);
    let mut is_demo_tipped = use_signal(|| false);
    let mut announcement = use_signal(String::new);
    let mut is_live = use_signal(|| false);
    let mut drag_depth = use_hook(|| CopyValue::new(0_u32));
    let added_count = use_hook(|| CopyValue::new(0_u32));
    // The page's drags stay unfollowed: only the file input is used.
    let picker = use_window_file_drop(true);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || is_live.set(true));
    let mut add_from_person = move |files: Vec<FileData>| {
        add_files(entries, added_count, &files);
        let count_text = file_count_of(files.len());
        announcement.set(format!("{count_text} added to the folder"));
    };
    let remove_entry = move |id: String| {
        entries.with_mut(|current| current.retain(|entry| entry.id != id));
    };
    let autoplay = use_autoplay(
        vec![
            AutoplayStep::new(2600.0, move || entries.set(Vec::new())),
            AutoplayStep::new(900.0, move || is_demo_tipped.set(true)),
            AutoplayStep::new(1000.0, move || {
                add_demo_files(entries, is_demo_tipped, &[DEMO_REPORT]);
            }),
            AutoplayStep::new(1500.0, move || is_demo_tipped.set(true)),
            AutoplayStep::new(1000.0, move || {
                add_demo_files(entries, is_demo_tipped, &[DEMO_PHOTO, DEMO_BUDGET]);
            }),
            AutoplayStep::new(5200.0, || {}),
        ],
        AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset(move || {
                entries.set(resting_entries());
                is_demo_tipped.set(false);
            }),
    );
    let kept = use_kept_height();
    let shown_entries = entries();
    let is_tipped = is_over() || is_demo_tipped();
    let is_full = shown_entries.len() >= MAX_ENTRIES;
    let is_running = autoplay.is_in_view();
    let list = use_presence_list(
        &shown_entries,
        |entry: &UploadEntry| entry.id.clone(),
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        div {
            class: "flex min-h-[27rem] w-full max-w-sm flex-col gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            div {
                "data-over": bool_text(is_over()),
                ondragenter: move |_| {
                    let depth = drag_depth.cloned() + 1;
                    drag_depth.set(depth);
                    is_over.set(true);
                },
                ondragleave: move |_| {
                    let depth = drag_depth.cloned().saturating_sub(1);
                    drag_depth.set(depth);
                    if depth == 0 {
                        is_over.set(false);
                    }
                },
                ondragover: move |event: DragEvent| event.prevent_default(),
                ondrop: move |event: DragEvent| {
                    event.prevent_default();
                    drag_depth.set(0);
                    is_over.set(false);
                    let dropped = event.data_transfer().files();
                    if dropped.is_empty() {
                        return;
                    }
                    add_from_person(dropped);
                },
                class: DROP_ZONE,
                input {
                    r#type: "file",
                    multiple: true,
                    tabindex: "-1",
                    aria_hidden: "true",
                    class: "sr-only",
                    "data-ndekoui-file-input": picker.input_mark(),
                    onmounted: move |event| picker.on_mounted(event),
                    onchange: move |event: FormEvent| {
                        let chosen = event.files();
                        picker.clear_input();
                        add_from_person(chosen);
                    },
                }
                Folder {
                    entries: shown_entries.clone(),
                    is_tipped,
                    is_live: is_live(),
                }
                div { class: "flex flex-col items-center gap-1 text-center",
                    p { class: "text-[13px] font-medium", "Drop files on the folder" }
                    p { class: "text-muted-foreground text-xs", "Up to {MAX_ENTRIES} files" }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    disabled: is_full,
                    onclick: move |_| picker.open_picker(),
                    UploadIcon { class: "size-3.5 opacity-60" }
                    "Choose files"
                }
            }
            ul { aria_label: "Files in the folder", class: "flex flex-col",
                for row in rows {
                    UploadRow {
                        key: "{row.key}",
                        entry: row.item,
                        presence: row.presence,
                        is_running,
                        on_remove: remove_entry,
                    }
                }
            }
            LiveRegion { message: announcement() }
        }
    }
}
