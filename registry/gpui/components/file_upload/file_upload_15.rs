use gpui::{DragMoveEvent, ExternalPaths, Role};
use ndekoui_gpui::file_drop::{FileData, FileInput, files_of, use_window_file_drop};
use ndekoui_gpui::icons::{
    CheckIcon, FileSpreadsheetIcon, FileTextIcon, ImageIcon, UploadIcon, XIcon,
};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_moving_look,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::Ticker;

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

const SHEET_POSES: [Target; VISIBLE_SHEETS] = [
    Target {
        x: Some(0.0),
        y: Some(-10.0),
        css: &[("transform", "rotate(0deg)")],
        ..Target::NONE
    },
    Target {
        x: Some(-12.0),
        y: Some(-6.0),
        css: &[("transform", "rotate(-5deg)")],
        ..Target::NONE
    },
    Target {
        x: Some(12.0),
        y: Some(-4.0),
        css: &[("transform", "rotate(5deg)")],
        ..Target::NONE
    },
];

const FALL_FROM: Target = Target {
    opacity: Some(0.0),
    y: Some(-86.0),
    css: &[("transform", "rotate(-10deg)")],
    ..Target::NONE
};

const FALLEN: Target = Target {
    opacity: Some(1.0),
    y: Some(0.0),
    css: &[("transform", "rotate(0deg)")],
    ..Target::NONE
};

/// Where a sheet that leaves stops, under the top of the folder.
const EXIT_Y: f64 = 10.0;

fn tab_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .top_0()
        .h_5()
        .w_16()
        .rounded_t(theme().radius_md)
        .bg(mix(theme().primary, theme().card, 0.32))
}

fn back_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top_3()
        .bottom_0()
        .rounded(theme().radius_lg)
        .rounded_tl_none()
        .bg(mix(theme().primary, theme().card, 0.32))
}

fn sheet_place_look(slot: usize) -> Look {
    let layer = 10 - slot;
    Look::new()
        .absolute()
        .left_6()
        .right_6()
        .bottom_3()
        .h(rems(4.5))
        .origin(0.5, 1.0)
        .z(layer as i32)
}

fn sheet_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .size_full()
        .origin(0.5, 1.0)
        .flex_col()
        .gap_1p5()
        .rounded(theme().radius_md)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn flap_look() -> Look {
    Look::new()
        .ring(theme().hairline, theme().primary.opacity(0.3))
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .z(20)
        .flex()
        .h(rems(4.75))
        .origin(0.5, 1.0)
        .flex_col()
        .items_start()
        .justify_end()
        .rounded(theme().radius_lg)
        .p_3()
        .text_left()
        .bg(mix(theme().primary, theme().card, 0.14))
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .group_data("folder", "tipped", |look| {
            // A turn of 24 degrees toward the reader, seen from 500 px: every box is drawn upright.
            look.scale_x(1.03).scale_y(0.97)
        })
}

fn drop_zone_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .pt_12()
        .pb_4()
        .transition(Moves::COLORS, 200, Curve::OutStrong)
        .when_data("over", |look| {
            look.border_color(theme().primary.opacity(0.5))
                .bg(theme().primary.opacity(0.04))
        })
}

#[derive(Clone, Debug, PartialEq)]
struct UploadEntry {
    id: String,
    name: String,
    bytes: u64,
    starts_done: bool,
}

#[derive(Clone, Copy)]
struct DemoFile {
    name: &'static str,
    bytes: u64,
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

fn kind_icon_of(kind: KindIcon) -> AnyElement {
    match kind {
        KindIcon::Spreadsheet => FileSpreadsheetIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        KindIcon::Picture => ImageIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
        KindIcon::Text => FileTextIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn sheet_entries_of(entries: &[UploadEntry]) -> Vec<UploadEntry> {
    let skipped = entries.len().saturating_sub(VISIBLE_SHEETS);
    entries[skipped..].to_vec()
}

fn slot_of(sheets: &[UploadEntry], entry_id: &str) -> Option<usize> {
    let index = sheets.iter().position(|sheet| sheet.id == entry_id)?;
    let last_index = sheets.len() - 1;
    Some(last_index - index)
}

fn pose_of(slot: usize) -> Target {
    let bounded = slot.min(VISIBLE_SHEETS - 1);
    SHEET_POSES[bounded]
}

fn sheet_motion_of(pose: Target, transition: Transition) -> PresenceMotion {
    let rest_y = pose.y.unwrap_or_default();
    PresenceMotion {
        initial: FALL_FROM,
        animate: FALLEN,
        exit: Target {
            opacity: Some(0.0),
            y: Some(EXIT_Y - rest_y),
            ..FALLEN
        },
        transition,
        delay: 0.0,
        exit_transition: transition,
        exit_delay: 0.0,
    }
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

async fn fill_bar(progress: Signal<u32>, step: u32) {
    let mut ticker = Ticker::every_ms(TICK_MS);
    while ticker.next().await {
        let current = *progress.peek();
        progress.set(next_progress_of(current, step));
    }
}

fn stop(filler: CopyValue<Option<Task>>) {
    let running = std::mem::take(&mut *filler.write());
    if let Some(task) = running {
        task.cancel();
    }
}

#[track_caller]
fn use_bar_filling(
    window: &mut Window,
    cx: &mut App,
    progress: Signal<u32>,
    step: u32,
    is_done: bool,
    is_running: bool,
) {
    let filler = use_hook(window, cx, || CopyValue::new(None::<Task>));
    use_reactive_effect(window, cx, (is_done, is_running), {
        let filler = filler.clone();
        move |(is_done, is_running)| {
            stop(filler);
            let is_still = is_done || !is_running;
            if is_still {
                return;
            }
            let task = spawn(fill_bar(progress, step));
            filler.set(Some(task));
        }
    });
    use_drop(window, cx, move || stop(filler));
}

fn add_files(entries: Signal<Vec<UploadEntry>>, added_count: CopyValue<u32>, files: &[FileData]) {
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
    entries: Signal<Vec<UploadEntry>>,
    is_demo_tipped: Signal<bool>,
    files: &[DemoFile],
) {
    let added = files.iter().map(|file| demo_entry_of(file, false));
    entries.with_mut(|current| current.extend(added));
    is_demo_tipped.set(false);
}

struct Sheet {
    key: Key,
    entry: UploadEntry,
    presence: PresenceRow,
    sheets: Vec<UploadEntry>,
}

component!(Sheet);

impl Sheet {
    #[track_caller]
    pub fn new(entry: UploadEntry, presence: PresenceRow, sheets: Vec<UploadEntry>) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            sheets,
        }
    }
}

impl RenderOnce for Sheet {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            sheets,
            ..
        } = self;

        let should_reduce_motion = prefers_reduced_motion(cx);
        let kept_slot = use_hook(window, cx, || CopyValue::new(0_usize));
        let found = slot_of(&sheets, &entry.id);
        if let Some(slot) = found {
            kept_slot.set(slot);
        }
        let slot = kept_slot.cloned();
        let transition = spring_of(should_reduce_motion);
        let pose = pose_of(slot);
        let motion = sheet_motion_of(pose, transition);
        let presence = use_row_presence(window, cx, presence, motion);
        let slot_look = use_moving_look(window, cx, &pose, &transition, 0.0, should_reduce_motion);
        let sheet = div()
            .look(cn([sheet_look(), slot_look]))
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_size(px(10.0))
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(entry.name.clone()),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .w_3_4()
                        .rounded_full(),
                ),
            )
            .child(
                div().look(
                    Look::new()
                        .bg(theme().foreground.opacity(0.1))
                        .h_1()
                        .rounded_full(),
                ),
            );
        div()
            .look(cn([sheet_place_look(slot), presence.look()]))
            .child(sheet)
            .carried(presence)
    }
}

struct Folder {
    key: Key,
    entries: Vec<UploadEntry>,
    is_tipped: bool,
}

component!(Folder);

impl Folder {
    #[track_caller]
    pub fn new(entries: Vec<UploadEntry>) -> Self {
        Self {
            key: Key::here(),
            entries,
            is_tipped: false,
        }
    }

    pub fn is_tipped(mut self, is_tipped: bool) -> Self {
        self.is_tipped = is_tipped;
        self
    }
}

impl RenderOnce for Folder {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entries, is_tipped, ..
        } = self;

        let sheets = sheet_entries_of(&entries);
        let list = use_presence_list(
            window,
            cx,
            &sheets,
            |entry: &UploadEntry| entry.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        let count_text = file_count_of(entries.len());
        div()
            .look(
                Look::new()
                    .group("folder")
                    .relative()
                    .h(rems(7.0))
                    .w_40()
                    .flex_shrink_0(),
            )
            .data("tipped", is_tipped)
            .data("aria-hidden", true)
            .child(div().look(tab_look()))
            .child(div().look(back_look()))
            .children(
                rows.into_iter().map(|row| {
                    Sheet::new(row.item, row.presence, sheets.clone()).key(row.key.clone())
                }),
            )
            .child(
                div()
                    .look(flap_look())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Project files"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground.opacity(0.7))
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count_text),
                    ),
            )
    }
}

struct UploadRow {
    key: Key,
    entry: UploadEntry,
    presence: PresenceRow,
    is_running: bool,
    on_remove: EventHandler<String>,
}

component!(UploadRow);

impl UploadRow {
    #[track_caller]
    pub fn new(entry: UploadEntry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            is_running: false,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn is_running(mut self, is_running: bool) -> Self {
        self.is_running = is_running;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for UploadRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            is_running,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let progress = use_signal(window, cx, || start_progress_of(entry.starts_done));
        let percent = progress();
        let is_done = percent >= 100;
        let step = step_of(&entry.name);
        use_bar_filling(window, cx, progress, step, is_done, is_running);
        let kind = kind_of(&entry.name);
        let size_label = size_label_of(entry.bytes);
        let uploading_label = format!("Uploading {}", entry.name);
        let remove_label = format!("Remove {}", entry.name);
        let removed_id = entry.id.clone();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .my_0p5()
                            .flex()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_xl)
                            .p_2()
                            .pr_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .keycap_3d()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .size_9()
                                    .flex_shrink_0()
                                    .items_center()
                                    .justify_center()
                                    .rounded(theme().radius_lg),
                            )
                            .data("aria-hidden", true)
                            .child(kind_icon_of(kind)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .items_baseline()
                                            .justify_between()
                                            .gap_2(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .truncate()
                                                    .text_size(px(13.0))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(entry.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .flex_shrink_0()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(size_label),
                                    ),
                            )
                            .child(
                                Progress::new()
                                    .look(Look::new().gap_0())
                                    .value(f64::from(percent))
                                    .aria_label(uploading_label),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .flex()
                                    .w_8()
                                    .flex_shrink_0()
                                    .justify_center()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .map(|parent| {
                                if is_done {
                                    return parent.child(CheckIcon::new().look(
                                        Look::new().text_color(theme().success_foreground).size_4(),
                                    ));
                                }
                                parent.child(format!("{percent}%"))
                            }),
                    )
                    .child(
                        Button::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .hover(|look| look.text_color(theme().foreground)),
                            )
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label(remove_label)
                            .on_click(move |_| on_remove.call(removed_id.clone()))
                            .child(XIcon::new()),
                    ),
            )
            .carried(presence)
    }
}

pub struct FileUpload15 {
    key: Key,
}

component!(FileUpload15);
ndekoui_gpui::default_new!(FileUpload15);

#[allow(dead_code)]
impl FileUpload15 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for FileUpload15 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let entries = use_signal(window, cx, resting_entries);
        let is_over = use_signal(window, cx, || false);
        let is_demo_tipped = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let added_count = use_hook(window, cx, || CopyValue::new(0_u32));
        let picker = use_window_file_drop(window, cx, true);
        let has_lost_files = *is_over.peek() && !cx.has_active_drag();
        if has_lost_files {
            is_over.set(false);
        }
        let add_from_person = {
            let announcement = announcement.clone();
            let entries = entries.clone();
            move |files: Vec<FileData>| {
                add_files(entries, added_count, &files);
                let count_text = file_count_of(files.len());
                announcement.set(format!("{count_text} added to the folder"));
            }
        };
        let remove_entry = {
            let entries = entries.clone();
            move |id: String| {
                entries.with_mut(|current| current.retain(|entry| entry.id != id));
            }
        };
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(2600.0, {
                    let entries = entries.clone();
                    move || entries.set(Vec::new())
                }),
                AutoplayStep::new(900.0, {
                    let is_demo_tipped = is_demo_tipped.clone();
                    move || is_demo_tipped.set(true)
                }),
                AutoplayStep::new(1000.0, {
                    let entries = entries.clone();
                    let is_demo_tipped = is_demo_tipped.clone();
                    move || {
                        add_demo_files(entries, is_demo_tipped, &[DEMO_REPORT]);
                    }
                }),
                AutoplayStep::new(1500.0, {
                    let is_demo_tipped = is_demo_tipped.clone();
                    move || is_demo_tipped.set(true)
                }),
                AutoplayStep::new(1000.0, {
                    let entries = entries.clone();
                    let is_demo_tipped = is_demo_tipped.clone();
                    move || {
                        add_demo_files(entries, is_demo_tipped, &[DEMO_PHOTO, DEMO_BUDGET]);
                    }
                }),
                AutoplayStep::new(5200.0, || {}),
            ],
            AutoplayOptions::new().loop_after(LOOP_AFTER_MS).on_reset({
                let entries = entries.clone();
                let is_demo_tipped = is_demo_tipped.clone();
                move || {
                    entries.set(resting_entries());
                    is_demo_tipped.set(false);
                }
            }),
        );
        let kept = use_kept_height(window, cx);
        let shown_entries = entries();
        let is_tipped = is_over() || is_demo_tipped();
        let is_full = shown_entries.len() >= MAX_ENTRIES;
        let is_running = autoplay.is_in_view();
        let list = use_presence_list(
            window,
            cx,
            &shown_entries,
            |entry: &UploadEntry| entry.id.clone(),
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(27.0))
                    .w_full()
                    .max_w_96()
                    .flex_col()
                    .gap_3(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(drop_zone_look())
                    .data("over", is_over())
                    .on_drag_move(move |event: &DragMoveEvent<ExternalPaths>, _, _| {
                        let is_inside = event.bounds.contains(&event.event.position);
                        let is_known = *is_over.peek() == is_inside;
                        if !is_known {
                            is_over.set(is_inside);
                        }
                    })
                    .on_drop(move |dropped: &ExternalPaths, _, _| {
                        is_over.set(false);
                        let files = files_of(dropped.paths());
                        if files.is_empty() {
                            return;
                        }
                        add_from_person(files);
                    })
                    .child(
                        FileInput::new(picker)
                            .multiple(true)
                            .on_change(add_from_person),
                    )
                    .child(Folder::new(shown_entries.clone()).is_tipped(is_tipped))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_1()
                                    .text_center(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Drop files on the folder"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("Up to {MAX_ENTRIES} files")),
                            ),
                    )
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .disabled(is_full)
                            .on_click(move |_| picker.open_picker())
                            .child(UploadIcon::new().look(Look::new().size_3p5().opacity(0.6)))
                            .child("Choose files"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .aria_label("Files in the folder")
                    .children(rows.into_iter().map(|row| {
                        UploadRow::new(row.item, row.presence)
                            .key(row.key.clone())
                            .is_running(is_running)
                            .on_remove(remove_entry)
                    })),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
