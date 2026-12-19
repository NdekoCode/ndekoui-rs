use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    ArrowUpIcon, CalendarIcon, ChevronDownIcon, CircleAlertIcon, CircleCheckIcon, FileTextIcon,
    FolderIcon, HandIcon, ImageIcon, ListChecksIcon, LoaderIcon, MicIcon, PaperclipIcon,
    PencilIcon, PlugIcon, TableIcon, UploadCloudIcon, XIcon,
};
use ndekoui_dioxus::menu::MenuCheckboxItem;
use ndekoui_dioxus::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::time::now_ms;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::parts::clock::ClockSince;
use super::parts::lab_tile::LabTile;
use super::parts::labs::{LabId, MODELS, ModelOption, model_of};
use super::parts::use_autosize::{is_send_key, use_autosize};
use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_agent_run::ClockGateContext;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::{Timeouts, use_timeouts};
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, pressed_solid_of, spoken_unless, use_press,
};
use crate::components::lib::motion_presets::{fade_presence, rise_presence_of, spring_of};
use crate::components::lib::recipes::MENU_ITEM;
use crate::components::lib::words::{append_word, count_of, words_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::brand_tile::BrandTileSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuGroupLabel,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger, Side,
};
use crate::components::ui::level_bars::LevelBars;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::textarea::Textarea;

/// How far the agent may go before it changes a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PermissionMode {
    Ask,
    Accept,
    Plan,
}

const MODES: [PermissionMode; 3] = [
    PermissionMode::Ask,
    PermissionMode::Accept,
    PermissionMode::Plan,
];

fn mode_key_of(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Ask => "ask",
        PermissionMode::Accept => "accept",
        PermissionMode::Plan => "plan",
    }
}

/// `isPermissionMode`: the mode a radio value names, if any.
fn mode_of_key(key: &str) -> Option<PermissionMode> {
    MODES.into_iter().find(|mode| mode_key_of(*mode) == key)
}

fn mode_label_of(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Ask => "Ask before edits",
        PermissionMode::Accept => "Accept edits",
        PermissionMode::Plan => "Plan only",
    }
}

fn mode_hint_of(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Ask => "Asks you before it changes a file",
        PermissionMode::Accept => "Changes files and tells you after",
        PermissionMode::Plan => "Writes a plan and changes nothing",
    }
}

/// `MODE_PHRASE`: how the working notice says the mode.
fn mode_phrase_of(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Ask => "it asks before each edit",
        PermissionMode::Accept => "it edits files as it goes",
        PermissionMode::Plan => "it only writes a plan",
    }
}

fn mode_icon_of(mode: PermissionMode, class: &'static str) -> Element {
    match mode {
        PermissionMode::Ask => rsx! {
            HandIcon { class }
        },
        PermissionMode::Accept => rsx! {
            PencilIcon { class }
        },
        PermissionMode::Plan => rsx! {
            ListChecksIcon { class }
        },
    }
}

/// `MODE_LABELS`: every label, so the trigger keeps the widest width.
fn mode_labels() -> Vec<String> {
    let labels = MODES.into_iter().map(mode_label_of);
    labels.map(String::from).collect()
}

const FAMILY_LAB: LabId = LabId::Anthropic;

/// `FAMILY_MODELS`: the models of one lab the composer offers.
fn family_models() -> Vec<ModelOption> {
    let models = MODELS.into_iter();
    models.filter(|model| model.lab == FAMILY_LAB).collect()
}

fn family_labels() -> Vec<String> {
    let models = family_models();
    let names = models.into_iter().map(|model| model.name);
    names.map(String::from).collect()
}

/// `isFamilyModel`: the model id a radio value names, if it is offered.
fn family_id_of(value: &str) -> Option<&'static str> {
    let models = family_models();
    let found = models.into_iter().find(|model| model.id == value)?;
    Some(found.id)
}

/// The apps the agent may reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppId {
    Calendar,
    Drive,
    Tracker,
}

#[derive(Clone, Copy)]
struct ConnectedApp {
    id: AppId,
    name: &'static str,
    hint: &'static str,
}

const APPS: [ConnectedApp; 3] = [
    ConnectedApp {
        id: AppId::Calendar,
        name: "Calendar",
        hint: "Reads your meetings",
    },
    ConnectedApp {
        id: AppId::Drive,
        name: "Drive",
        hint: "Opens shared documents",
    },
    ConnectedApp {
        id: AppId::Tracker,
        name: "Tracker",
        hint: "Reads and files issues",
    },
];

fn app_icon_of(id: AppId) -> Element {
    match id {
        AppId::Calendar => rsx! {
            CalendarIcon {}
        },
        AppId::Drive => rsx! {
            FolderIcon {}
        },
        AppId::Tracker => rsx! {
            TableIcon {}
        },
    }
}

const SWITCH_TRACK: &str = "bg-foreground/15 dark:bg-foreground/20 group-data-checked/app:bg-primary flex h-4 w-7 shrink-0 items-center rounded-full p-0.5 transition-colors duration-200";

const SWITCH_THUMB: &str = "block size-3 rounded-full bg-white shadow-[0_1px_2px_rgb(0_0_0/0.2)] transition-transform duration-200 ease-(--ease-out-strong) group-data-checked/app:translate-x-3 rtl:group-data-checked/app:-translate-x-3";

/// The classes a quiet menu trigger adds to its ghost button.
const QUIET_TRIGGER: &str = "text-muted-foreground hover:text-foreground gap-1.5 px-2";

const FOLDER_TRIGGER: &str = "max-w-full gap-1.5 px-2.5";

/// `withApp`: the apps with `id` turned on or off, a turned-on app last.
fn with_app(apps: &[AppId], id: AppId, is_on: bool) -> Vec<AppId> {
    let others = apps.iter().copied().filter(|app| *app != id);
    let mut next: Vec<AppId> = others.collect();
    if is_on {
        next.push(id);
    }
    next
}

fn toggle_app(mut apps: Signal<Vec<AppId>>, id: AppId, is_on: bool) {
    let current = apps.peek().clone();
    let next = with_app(&current, id, is_on);
    apps.set(next);
}

fn apps_label_of(count: usize) -> String {
    let apps = count_of(count, "app", None);
    format!("Connected apps, {apps} on")
}

/// Whether a file shows as a thumbnail or as a named row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttachmentKind {
    Image,
    File,
}

/// A file the prompt carries.
#[derive(Clone, Debug, PartialEq)]
struct Attachment {
    id: String,
    name: String,
    size: u64,
    kind: AttachmentKind,
    is_uploading: bool,
    /// An object URL for the thumbnail, revoked when the file is removed
    /// or sent.
    preview_url: Option<String>,
}

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * 1024.0;

/// `formatBytes`: 820 B, 12 KB, 1.4 MB.
fn format_bytes(size: u64) -> String {
    let bytes = size as f64;
    if bytes < KILOBYTE {
        return format!("{size} B");
    }
    if bytes < MEGABYTE {
        let kilobytes = (bytes / KILOBYTE).round();
        return format!("{kilobytes} KB");
    }
    let whole_megabytes = bytes / MEGABYTE;
    let tenths = (whole_megabytes * 10.0).round();
    let megabytes = tenths / 10.0;
    format!("{megabytes} MB")
}

const UPLOAD_MS: u64 = 1100;

/// How long the closed ring keeps its check before the tile shows what it
/// holds.
const CHECK_HOLD_MS: u64 = 900;

const RING_RADIUS: &str = "7";

const RING_CHECK: &str = "M5.7 9.2 8 11.4 12.4 6.6";

/// The dashes of a stroke at `pathLength: 1`, as motion writes them.
const DRAWN: &str = "1 1";

/// The ring's dashes at `pathLength: 0.04`.
const RING_START: &str = "0.04 1";

/// The check's dashes at `pathLength: 0`.
const CHECK_START: &str = "0 1";

/// The ring closes over the upload, along `[0.4, 0, 0.2, 1]`.
const RING_TRANSITION: &str = "transition: stroke-dasharray 1100ms cubic-bezier(0.4, 0, 0.2, 1)";

/// `CHECK_DRAW`: 0.24s along `[0.23, 1, 0.32, 1]`.
const CHECK_TRANSITION: &str = "transition: stroke-dasharray 240ms cubic-bezier(0.23, 1, 0.32, 1)";

/// Where a tile stands after its upload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UploadPhase {
    Uploading,
    Confirming,
    Settled,
}

fn upload_phase_of(is_uploading: bool, is_confirming: bool) -> UploadPhase {
    if is_uploading {
        return UploadPhase::Uploading;
    }
    if is_confirming {
        return UploadPhase::Confirming;
    }
    UploadPhase::Settled
}

/// The upload flag as last seen, and how many uploads have finished.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct UploadTrack {
    was_uploading: bool,
    finished: u32,
}

fn next_track_of(last: UploadTrack, is_uploading: bool) -> UploadTrack {
    let has_finished = last.was_uploading && !is_uploading;
    let mut finished = last.finished;
    if has_finished {
        finished += 1;
    }
    UploadTrack {
        was_uploading: is_uploading,
        finished,
    }
}

/// `useUploadPhase`: after the upload, the tile confirms it for a moment
/// before it settles. The finished upload is seen in the render that
/// gets the flag, so the ring never shows the settled look between the
/// two.
fn use_upload_phase(is_uploading: bool) -> UploadPhase {
    let mut track = use_hook(|| {
        CopyValue::new(UploadTrack {
            was_uploading: is_uploading,
            finished: 0,
        })
    });
    let settled = use_signal(|| 0_u32);
    let timeouts = use_timeouts();
    let last = *track.peek();
    let next = next_track_of(last, is_uploading);
    let has_finished = next.finished > last.finished;
    if has_finished {
        let finished = next.finished;
        let mut settled = settled;
        timeouts.schedule(move || settled.set(finished), CHECK_HOLD_MS);
    }
    if next != last {
        track.set(next);
    }
    let is_confirming = next.finished > settled();
    upload_phase_of(is_uploading, is_confirming)
}

/// Lets a stroke that mounted undrawn draw: the page computes its start
/// first, so the transition runs from it.
fn start_drawing(event: MountedEvent, is_drawing: Signal<bool>) {
    let mounted = event.data();
    let mut is_drawing = is_drawing;
    spawn(async move {
        let _ = mounted.get_client_rect().await;
        is_drawing.set(true);
    });
}

fn dashes_of(is_drawn: bool, start: &'static str) -> &'static str {
    if is_drawn {
        return DRAWN;
    }
    start
}

fn draw_style_of(plays: bool, transition: &'static str) -> Option<&'static str> {
    if !plays {
        return None;
    }
    Some(transition)
}

fn glyph_key_of(shows_ring: bool) -> &'static str {
    if shows_ring {
        return "ring";
    }
    "file"
}

fn thumbnail_style_of(preview_url: Option<&str>) -> Option<String> {
    let url = preview_url?;
    let style = format!("background-image:url(\"{url}\")");
    Some(style)
}

fn upload_word_of(attachment: &Attachment) -> String {
    if attachment.is_uploading {
        return "Uploading".to_string();
    }
    format_bytes(attachment.size)
}

/// The tiles fade and grow in and out of their place.
const TILE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const TILE_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

/// `layoutSpring` moves the tiles' look as well as their place.
fn tile_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let spring = spring_of(should_reduce_motion);
    PresenceMotion {
        initial: TILE_HIDDEN,
        animate: TILE_SHOWN,
        exit: TILE_HIDDEN,
        transition: spring,
        delay: 0.0,
        exit_transition: spring,
        exit_delay: 0.0,
    }
}

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// motion's default for opacity, which the ring layer takes.
const DEFAULT_FADE: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const RING_LAYER_MOTION: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: DEFAULT_FADE,
    delay: 0.0,
    exit_transition: DEFAULT_FADE,
    exit_delay: 0.0,
};

const DROP_FADE: Transition = Transition::tween(0.15, EASE_IN_OUT);

const DROP_MOTION: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    transition: DROP_FADE,
    delay: 0.0,
    exit_transition: DROP_FADE,
    exit_delay: 0.0,
};

const THUMBNAIL: &str = "bg-foreground/[0.06] hairline-ring ring-border flex size-full items-center justify-center overflow-hidden rounded-lg bg-cover bg-center";

const RING_LAYER: &str =
    "bg-card/70 text-primary absolute inset-0 flex items-center justify-center rounded-lg";

const FILE_TILE: &str = "bg-card hairline-ring ring-border flex h-11 max-w-56 items-center gap-2 rounded-lg ps-1.5 pe-1 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 dark:ring-foreground/15 has-[textarea:focus]:ring-ring/25 relative flex flex-col rounded-xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-150 has-[textarea:focus]:ring-[3px]";

const FIELD: &str = "max-h-none min-h-10 border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const FOOTER: &str = "flex flex-wrap items-center gap-1 transition-opacity duration-150";

const DROP_LAYER: &str = "bg-card/90 hairline-border border-primary/50 pointer-events-none absolute inset-1 flex flex-col items-center justify-center gap-1.5 rounded-[calc(var(--radius-xl)-0.25rem)] border-dashed";

const NOTICE: &str = "text-muted-foreground flex items-start gap-2 px-1 pt-1 text-[13px] leading-5";

const PLACEHOLDER: &str = "Ask to plan, edit or explain. Paste or drop files";

/// The Dictate key, found in the composer to give it the focus back.
const MIC_BUTTON: &str = "button[aria-label=\"Dictate\"]";

/// The Done key, the last of the recording strip.
const DONE_BUTTON: &str = ".h-8 > button:last-child";

/// The composer's page script. Rust cannot read the types of a drag nor
/// the files of a paste, nor make the URL of a thumbnail, so the script
/// follows the drags, pastes and picks of files and sends each file as
/// `[name, size, isImage, previewUrl]`. It also moves the focus and the
/// caret, and revokes the URLs it made.
const COMPOSER_SCRIPT: &str = r#"
const field = document.querySelector('__FIELD__');
const shell = field?.closest('[data-slot="animated-size"]')?.parentElement;
if (!shell) {
  return;
}
const input = shell.querySelector('input[type="file"]');
const previews = new Set();
let depth = 0;
function hasFiles(event) {
  const types = Array.from(event.dataTransfer?.types ?? []);
  return types.includes('Files');
}
function describe(file) {
  const isImage = file.type.startsWith('image/');
  if (!isImage) {
    return [file.name, file.size, false, null];
  }
  const preview = URL.createObjectURL(file);
  previews.add(preview);
  return [file.name, file.size, true, preview];
}
function sendFiles(kind, list) {
  const files = Array.from(list).map(describe);
  dioxus.send([kind, files]);
}
function enter(event) {
  if (!hasFiles(event)) {
    return;
  }
  event.preventDefault();
  depth += 1;
  dioxus.send(['enter', []]);
}
function over(event) {
  if (hasFiles(event)) {
    event.preventDefault();
  }
}
function leave(event) {
  if (!hasFiles(event)) {
    return;
  }
  depth = Math.max(0, depth - 1);
  if (depth === 0) {
    dioxus.send(['leave', []]);
  }
}
function drop(event) {
  if (!hasFiles(event)) {
    return;
  }
  event.preventDefault();
  depth = 0;
  sendFiles('drop', event.dataTransfer.files);
}
function paste(event) {
  const list = event.clipboardData?.files;
  if (!list || list.length === 0) {
    return;
  }
  event.preventDefault();
  sendFiles('paste', list);
}
function pick() {
  if (input.files) {
    sendFiles('pick', input.files);
  }
  input.value = '';
}
const LISTENERS = [
  [shell, 'dragenter', enter],
  [shell, 'dragover', over],
  [shell, 'dragleave', leave],
  [shell, 'drop', drop],
  [field, 'paste', paste],
  [input, 'change', pick],
];
for (const [target, name, listener] of LISTENERS) {
  target?.addEventListener(name, listener);
}
while (true) {
  const [kind, value] = await dioxus.recv();
  if (kind === 'close') {
    for (const [target, name, listener] of LISTENERS) {
      target?.removeEventListener(name, listener);
    }
    previews.forEach((url) => URL.revokeObjectURL(url));
    previews.clear();
    return;
  }
  if (kind === 'revoke') {
    URL.revokeObjectURL(value);
    previews.delete(value);
  }
  if (kind === 'pick') {
    input?.click();
  }
  if (kind === 'focus') {
    requestAnimationFrame(() => shell.querySelector(value)?.focus());
  }
  if (kind === 'caret') {
    requestAnimationFrame(() => {
      const end = field.value.length;
      field.focus();
      field.setSelectionRange(end, end);
    });
  }
}
"#;

/// Where the script takes the selector of the field.
const FIELD_SLOT: &str = "__FIELD__";

/// A file as the script sends it: name, size, whether it is an image, and
/// its thumbnail URL.
type SentFile = (String, f64, bool, Option<String>);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    Idle,
    Recording,
    Answering,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoticeTone {
    Working,
    Done,
    Stopped,
    Refusal,
}

fn tone_key_of(tone: NoticeTone) -> &'static str {
    match tone {
        NoticeTone::Working => "working",
        NoticeTone::Done => "done",
        NoticeTone::Stopped => "stopped",
        NoticeTone::Refusal => "refusal",
    }
}

/// `NOTICE_ICON`.
fn notice_icon_of(tone: NoticeTone) -> Element {
    match tone {
        NoticeTone::Working => rsx! {
            LoaderIcon { class: "text-muted-foreground size-4 animate-spin" }
        },
        NoticeTone::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        NoticeTone::Stopped => rsx! {
            span { class: "flex size-4 items-center justify-center",
                span { class: "bg-muted-foreground size-2 rounded-[2px]" }
            }
        },
        NoticeTone::Refusal => rsx! {
            CircleAlertIcon { class: "text-warning-foreground size-4" }
        },
    }
}

/// The line under the composer.
#[derive(Clone, Debug, PartialEq)]
struct Notice {
    tone: NoticeTone,
    text: String,
}

fn notice_of(tone: NoticeTone, text: impl Into<String>) -> Notice {
    Notice {
        tone,
        text: text.into(),
    }
}

fn notice_key_of(notice: &Notice) -> String {
    let tone = tone_key_of(notice.tone);
    format!("{tone}:{}", notice.text)
}

fn notice_list_of(notice: Option<Notice>) -> Vec<Notice> {
    let Some(notice) = notice else {
        return Vec::new();
    };
    vec![notice]
}

fn announcement_of(notice: &Option<Notice>) -> String {
    let Some(notice) = notice else {
        return String::new();
    };
    notice.text.clone()
}

const FOLDERS: [&str; 4] = [
    "~/projects/atlas",
    "~/projects/atlas/web",
    "~/projects/atlas/api",
    "~/notes",
];

/// `isFolderIn`: the folder a radio value names, if it is offered.
fn folder_of(value: &str) -> Option<&'static str> {
    FOLDERS.into_iter().find(|folder| *folder == value)
}

fn seed_attachments() -> Vec<Attachment> {
    vec![
        Attachment {
            id: "seed-whiteboard".to_string(),
            name: "whiteboard.png".to_string(),
            size: 482_000,
            kind: AttachmentKind::Image,
            is_uploading: false,
            preview_url: None,
        },
        Attachment {
            id: "seed-roadmap".to_string(),
            name: "atlas-roadmap.md".to_string(),
            size: 12_400,
            kind: AttachmentKind::File,
            is_uploading: false,
            preview_url: None,
        },
    ]
}

const MAX_FILES: usize = 4;

const MAX_BYTES: u64 = 10 * 1024 * 1024;

const ANSWER_MS: u64 = 3200;

const WORD_GAP_MS: u64 = 70;

const MAX_FIELD_HEIGHT: f64 = 200.0;

const TRANSCRIPT: &str = "Keep the old settings page live until the launch";

const SEED_DRAFT: &str = "Plan the billing move with the roadmap attached.";

const SEED_MODEL: &str = "claude-sonnet";

const OPUS_MODEL: &str = "claude-opus";

fn seed_notice() -> Notice {
    notice_of(NoticeTone::Done, "Answered")
}

/// What a picked, pasted or dropped file brings; a demonstration attaches
/// one without a file behind it.
struct Incoming {
    name: String,
    size: u64,
    kind: AttachmentKind,
    preview_url: Option<String>,
}

fn demo_file() -> Incoming {
    Incoming {
        name: "q3-invoices.csv".to_string(),
        size: 86_400,
        kind: AttachmentKind::File,
        preview_url: None,
    }
}

fn kind_of(is_image: bool) -> AttachmentKind {
    if is_image {
        return AttachmentKind::Image;
    }
    AttachmentKind::File
}

fn incoming_of(sent: SentFile) -> Incoming {
    let (name, size, is_image, preview_url) = sent;
    Incoming {
        name,
        size: size as u64,
        kind: kind_of(is_image),
        preview_url,
    }
}

/// The controls a demonstration shows held down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Attach,
    Mic,
    Done,
    Send,
}

fn footer_class_of(is_recording: bool) -> &'static str {
    if is_recording {
        return "opacity-0";
    }
    "opacity-100"
}

fn refusal_of(too_large_name: Option<&str>, has_overflow: bool) -> Option<String> {
    if let Some(name) = too_large_name {
        let limit = format_bytes(MAX_BYTES);
        let refusal = format!("“{name}” is over {limit}. Attach a smaller copy");
        return Some(refusal);
    }
    if has_overflow {
        let files = count_of(MAX_FILES, "file", None);
        let refusal = format!("{files} fit in one prompt. Remove one to add another");
        return Some(refusal);
    }
    None
}

fn send_key_label_of(is_answering: bool) -> &'static str {
    if is_answering {
        return "Stop the answer";
    }
    "Send the prompt"
}

fn send_glyph_of(is_answering: bool) -> Element {
    if is_answering {
        return rsx! {
            span {
                aria_hidden: "true",
                class: "size-2.5 rounded-[2px] bg-current",
            }
        };
    }
    rsx! {
        ArrowUpIcon {}
    }
}

fn attachment_space_of(has_attachments: bool) -> &'static str {
    if has_attachments {
        return "px-1 pt-1.5 pb-2";
    }
    ""
}

fn is_any_uploading(attachments: &[Attachment]) -> bool {
    attachments.iter().any(|item| item.is_uploading)
}

/// `canSend`: something to send, and no file still on its way.
fn can_send_of(draft: &str, attachments: &[Attachment]) -> bool {
    let has_text = !draft.trim().is_empty();
    let has_attachments = !attachments.is_empty();
    let has_content = has_text || has_attachments;
    let is_uploading = is_any_uploading(attachments);
    has_content && !is_uploading
}

fn ids_of(attachments: &[Attachment]) -> String {
    let ids: Vec<&str> = attachments.iter().map(|item| item.id.as_str()).collect();
    ids.join(" ")
}

fn find_attachment(attachments: &[Attachment], id: &str) -> Option<Attachment> {
    let found = attachments.iter().find(|item| item.id == id);
    found.cloned()
}

fn drop_limits_of() -> String {
    let files = count_of(MAX_FILES, "file", None);
    let limit = format_bytes(MAX_BYTES);
    format!("Up to {files}, {limit} each")
}

fn trigger_class_of(variant: ButtonVariant, caller_classes: &str) -> String {
    let button = button_variants(variant, ButtonSize::Sm);
    cn(&[&button, caller_classes])
}

fn blink_class_of(is_blinking: bool) -> &'static str {
    if is_blinking {
        return "animate-pulse";
    }
    ""
}

/// The composer's state and what changes it.
#[derive(Clone, Copy)]
struct Composer {
    draft: Signal<String>,
    attachments: Signal<Vec<Attachment>>,
    mode: Signal<PermissionMode>,
    model_id: Signal<&'static str>,
    apps: Signal<Vec<AppId>>,
    folder: Signal<&'static str>,
    phase: Signal<Phase>,
    recording_since: Signal<f64>,
    notice: Signal<Option<Notice>>,
    is_dragging_files: Signal<bool>,
    timeouts: Timeouts,
    id_counter: CopyValue<u64>,
    sent_draft: CopyValue<String>,
    /// Whether the demonstration plays, as the last render saw it.
    is_demonstrated: CopyValue<bool>,
    script: CopyValue<Option<Eval>>,
}

fn use_composer() -> Composer {
    Composer {
        draft: use_signal(|| SEED_DRAFT.to_string()),
        attachments: use_signal(seed_attachments),
        mode: use_signal(|| PermissionMode::Ask),
        model_id: use_signal(|| SEED_MODEL),
        apps: use_signal(|| vec![AppId::Calendar, AppId::Tracker]),
        folder: use_signal(|| FOLDERS[0]),
        phase: use_signal(|| Phase::Idle),
        recording_since: use_signal(|| 0.0),
        notice: use_signal(|| Some(seed_notice())),
        is_dragging_files: use_signal(|| false),
        timeouts: use_timeouts(),
        id_counter: use_hook(|| CopyValue::new(0)),
        sent_draft: use_hook(|| CopyValue::new(String::new())),
        is_demonstrated: use_hook(|| CopyValue::new(false)),
        script: use_hook(|| CopyValue::new(None)),
    }
}

impl Composer {
    /// Starts the page script once, for the field `field_selector` finds.
    fn start(mut self, field_selector: &str) {
        let is_running = self.script.peek().is_some();
        if is_running {
            return;
        }
        let source = COMPOSER_SCRIPT.replace(FIELD_SLOT, field_selector);
        let script = document::eval(&source);
        self.script.set(Some(script));
        spawn(listen(self, script));
    }

    fn tell(self, kind: &str, value: &str) {
        let script = *self.script.peek();
        let Some(script) = script else {
            return;
        };
        let _ = script.send((kind, value));
    }

    fn close(self) {
        self.tell("close", "");
    }

    fn revoke(self, preview_url: Option<&str>) {
        if let Some(url) = preview_url {
            self.tell("revoke", url);
        }
    }

    fn focus_in(self, selector: &str) {
        self.tell("focus", selector);
    }

    /// `caretToEnd`: puts the caret after the last character once the
    /// page shows the new text.
    fn caret_to_end(self) {
        self.tell("caret", "");
    }

    fn is_busy(self) -> bool {
        *self.phase.peek() != Phase::Idle
    }

    fn can_send(self) -> bool {
        let draft = self.draft.peek();
        let attachments = self.attachments.peek();
        can_send_of(&draft, &attachments)
    }

    fn next_id(mut self) -> String {
        let number = *self.id_counter.peek() + 1;
        self.id_counter.set(number);
        format!("file-{number}")
    }

    fn finish_upload(mut self, id: &str) {
        self.attachments.with_mut(|current| {
            for item in current.iter_mut() {
                if item.id == id {
                    item.is_uploading = false;
                }
            }
        });
    }

    fn attach(mut self, incoming: Vec<Incoming>) {
        let count = self.attachments.peek().len();
        let room = MAX_FILES.saturating_sub(count);
        let mut accepted: Vec<Attachment> = Vec::new();
        let mut too_large_name: Option<String> = None;
        let mut has_overflow = false;
        for item in incoming {
            let is_too_large = item.size > MAX_BYTES;
            if is_too_large {
                self.revoke(item.preview_url.as_deref());
                too_large_name = Some(item.name);
                continue;
            }
            let is_out_of_room = accepted.len() >= room;
            if is_out_of_room {
                self.revoke(item.preview_url.as_deref());
                has_overflow = true;
                continue;
            }
            let id = self.next_id();
            accepted.push(Attachment {
                id,
                name: item.name,
                size: item.size,
                kind: item.kind,
                is_uploading: true,
                preview_url: item.preview_url,
            });
        }
        let added = accepted.clone();
        self.attachments.with_mut(|current| current.extend(added));
        for (index, item) in accepted.into_iter().enumerate() {
            let stagger = index as u64 * 250;
            let delay = UPLOAD_MS + stagger;
            let id = item.id;
            self.timeouts
                .schedule(move || self.finish_upload(&id), delay);
        }
        let refusal = refusal_of(too_large_name.as_deref(), has_overflow);
        if let Some(text) = refusal {
            self.notice.set(Some(notice_of(NoticeTone::Refusal, text)));
        }
    }

    fn remove_attachment(mut self, id: &str) {
        let removed = find_attachment(&self.attachments.peek(), id);
        if let Some(removed) = removed {
            self.revoke(removed.preview_url.as_deref());
        }
        self.attachments
            .with_mut(|current| current.retain(|item| item.id != id));
        self.notice.set(None);
    }

    fn open_picker(self) {
        self.tell("pick", "");
    }

    /// What the page script reports: a drag of files coming or going, or
    /// files dropped, pasted or picked.
    fn receive(mut self, kind: &str, files: Vec<SentFile>) {
        let incoming: Vec<Incoming> = files.into_iter().map(incoming_of).collect();
        if kind == "enter" {
            self.is_dragging_files.set(true);
            return;
        }
        if kind == "leave" {
            self.is_dragging_files.set(false);
            return;
        }
        if kind == "drop" {
            self.is_dragging_files.set(false);
            if self.is_busy() {
                for item in &incoming {
                    self.revoke(item.preview_url.as_deref());
                }
                return;
            }
        }
        self.attach(incoming);
    }

    fn start_recording(mut self) {
        self.notice.set(None);
        self.recording_since.set(now_ms());
        self.phase.set(Phase::Recording);
        let is_demonstrated = *self.is_demonstrated.peek();
        if is_demonstrated {
            return;
        }
        self.focus_in(DONE_BUTTON);
    }

    fn cancel_recording(mut self) {
        self.phase.set(Phase::Idle);
        self.focus_in(MIC_BUTTON);
    }

    fn finish_recording(mut self) {
        self.phase.set(Phase::Idle);
        let words = words_of(TRANSCRIPT);
        let word_count = words.len() as u64;
        let mut draft = self.draft;
        for (index, word) in words.into_iter().enumerate() {
            let position = index as u64 + 1;
            let delay = position * WORD_GAP_MS;
            let append = move || {
                let current = draft.peek().clone();
                let next = append_word(&current, &word);
                draft.set(next);
            };
            self.timeouts.schedule(append, delay);
        }
        let is_demonstrated = *self.is_demonstrated.peek();
        if is_demonstrated {
            return;
        }
        let stream_end = (word_count + 1) * WORD_GAP_MS;
        self.timeouts
            .schedule(move || self.caret_to_end(), stream_end);
        self.caret_to_end();
    }

    fn send(mut self) {
        if !self.can_send() {
            return;
        }
        if self.is_busy() {
            return;
        }
        self.timeouts.clear_all();
        let draft = self.draft.peek().clone();
        self.sent_draft.set(draft);
        let mode = *self.mode.peek();
        let phrase = mode_phrase_of(mode);
        let model_id = *self.model_id.peek();
        let model = model_of(model_id);
        let folder = *self.folder.peek();
        self.phase.set(Phase::Answering);
        let working = format!("{} is working in {folder}, {phrase}", model.name);
        self.notice
            .set(Some(notice_of(NoticeTone::Working, working)));
        let sent = self.attachments.peek().clone();
        let answer = move || self.finish_answer(&sent, model.name);
        self.timeouts.schedule(answer, ANSWER_MS);
    }

    fn finish_answer(mut self, sent: &[Attachment], model_name: &str) {
        for attachment in sent {
            self.revoke(attachment.preview_url.as_deref());
        }
        self.phase.set(Phase::Idle);
        self.draft.set(String::new());
        self.attachments.set(Vec::new());
        let answered = format!("{model_name} answered");
        self.notice.set(Some(notice_of(NoticeTone::Done, answered)));
    }

    fn stop(mut self) {
        self.timeouts.clear_all();
        self.phase.set(Phase::Idle);
        let sent = self.sent_draft.peek().clone();
        self.draft.set(sent);
        let stopped = notice_of(
            NoticeTone::Stopped,
            "Stopped. Your prompt is back in the field",
        );
        self.notice.set(Some(stopped));
        self.caret_to_end();
    }

    fn press_send_key(self) {
        let is_answering = *self.phase.peek() == Phase::Answering;
        if is_answering {
            self.stop();
            return;
        }
        self.send();
    }

    fn handle_field_keys(self, event: &KeyboardEvent) {
        if !is_send_key(event) {
            return;
        }
        event.prevent_default();
        self.send();
    }

    /// Escape drops the recording or stops the answer. Keys of a menu's
    /// popup never reach the composer, so every key here is its own.
    fn handle_escape(self, event: &KeyboardEvent) {
        if event.key() != Key::Escape {
            return;
        }
        let phase = *self.phase.peek();
        if phase == Phase::Recording {
            event.prevent_default();
            self.cancel_recording();
            return;
        }
        if phase == Phase::Answering {
            event.prevent_default();
            self.stop();
        }
    }

    fn reset(mut self) {
        self.timeouts.clear_all();
        self.attachments.set(seed_attachments());
        self.draft.set(SEED_DRAFT.to_string());
        self.mode.set(PermissionMode::Ask);
        self.model_id.set(SEED_MODEL);
        self.phase.set(Phase::Idle);
        self.notice.set(Some(seed_notice()));
    }
}

/// Reads what the page script reports for as long as it runs.
async fn listen(composer: Composer, mut script: Eval) {
    loop {
        let received = script.recv::<(String, Vec<SentFile>)>().await;
        match received {
            Ok((kind, files)) => composer.receive(&kind, files),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// The permission mode, picked from a menu above its trigger.
#[component]
fn PermissionModeMenu(mode: Signal<PermissionMode>, disabled: bool) -> Element {
    let current = mode();
    let label = mode_label_of(current);
    let aria_label = format!("Permission mode: {label}");
    let trigger_class = trigger_class_of(ButtonVariant::Ghost, QUIET_TRIGGER);
    let mut mode = mode;
    let change = move |next: String| {
        if let Some(next) = mode_of_key(&next) {
            mode.set(next);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, disabled, aria_label,
                Swap { swap_key: mode_key_of(current), {mode_icon_of(current, "size-3.5")} }
                WordRoll { text: label, labels: mode_labels() }
                ChevronDownIcon { class: "size-3.5 opacity-60" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-64",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Before the agent changes files" }
                    DropdownMenuRadioGroup { value: mode_key_of(current), on_value_change: change,
                        for item_mode in MODES {
                            DropdownMenuRadioItem {
                                key: "{mode_key_of(item_mode)}",
                                value: mode_key_of(item_mode),
                                close_on_click: true,
                                class: "h-auto items-start py-1.5",
                                {mode_icon_of(item_mode, "mt-0.5")}
                                span { class: "flex min-w-0 flex-col",
                                    span { "{mode_label_of(item_mode)}" }
                                    span { class: "text-muted-foreground text-xs",
                                        "{mode_hint_of(item_mode)}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The model of the lab's family, picked from a menu above its trigger.
#[component]
fn ModelMenu(model_id: Signal<&'static str>, disabled: bool) -> Element {
    let model = model_of(model_id());
    let aria_label = format!("Model: {}", model.name);
    let trigger_class = trigger_class_of(ButtonVariant::Ghost, QUIET_TRIGGER);
    let mut model_id = model_id;
    let change = move |next: String| {
        if let Some(id) = family_id_of(&next) {
            model_id.set(id);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, disabled, aria_label,
                LabTile { lab: model.lab, size: BrandTileSize::Sm }
                WordRoll { text: model.name, labels: family_labels() }
                ChevronDownIcon { class: "size-3.5 opacity-60" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-64",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Model" }
                    DropdownMenuRadioGroup { value: model.id, on_value_change: change,
                        for option in family_models() {
                            DropdownMenuRadioItem {
                                key: "{option.id}",
                                value: option.id,
                                close_on_click: true,
                                class: "h-auto items-start py-1.5",
                                LabTile {
                                    lab: option.lab,
                                    size: BrandTileSize::Sm,
                                    class: "mt-0.5",
                                }
                                span { class: "flex min-w-0 flex-col",
                                    span { "{option.name}" }
                                    span { class: "text-muted-foreground text-xs", "{option.hint}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The apps the agent may reach, each turned on or off by a switch row.
#[component]
fn ConnectedAppsMenu(apps: Signal<Vec<AppId>>, disabled: bool) -> Element {
    let current = apps();
    let count = current.len();
    let aria_label = apps_label_of(count);
    let trigger_class = trigger_class_of(ButtonVariant::Ghost, QUIET_TRIGGER);
    let item_class = cn(&[MENU_ITEM, "group/app h-auto py-1.5"]);
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, disabled, aria_label,
                PlugIcon { class: "size-3.5" }
                MotionNumber { value: count as f64 }
                ChevronDownIcon { class: "size-3.5 opacity-60" }
            }
            DropdownMenuContent { side: Side::Top, class: "w-64",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Connected apps" }
                    for app in APPS {
                        MenuCheckboxItem {
                            key: "{app.name}",
                            class: item_class.clone(),
                            checked: current.contains(&app.id),
                            on_checked_change: move |checked: bool| toggle_app(apps, app.id, checked),
                            {app_icon_of(app.id)}
                            span { class: "flex min-w-0 flex-1 flex-col",
                                span { "{app.name}" }
                                span { class: "text-muted-foreground text-xs", "{app.hint}" }
                            }
                            span { aria_hidden: "true", class: SWITCH_TRACK,
                                span { class: SWITCH_THUMB }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The folder the agent works in.
#[component]
fn FolderMenu(folder: Signal<&'static str>, disabled: bool) -> Element {
    let current = folder();
    let aria_label = format!("Working folder: {current}");
    let trigger_class = trigger_class_of(ButtonVariant::Outline, FOLDER_TRIGGER);
    let mut folder = folder;
    let change = move |next: String| {
        if let Some(found) = folder_of(&next) {
            folder.set(found);
        }
    };
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger { class: trigger_class, disabled, aria_label,
                FolderIcon { class: "text-muted-foreground size-3.5" }
                span { class: "min-w-0 truncate font-mono text-[11px]",
                    Swap { swap_key: current, "{current}" }
                }
            }
            DropdownMenuContent { side: Side::Top, class: "w-60",
                DropdownMenuGroup {
                    DropdownMenuGroupLabel { "Working folder" }
                    DropdownMenuRadioGroup { value: current, on_value_change: change,
                        for option in FOLDERS {
                            DropdownMenuRadioItem {
                                key: "{option}",
                                value: option,
                                close_on_click: true,
                                FolderIcon {}
                                span { class: "truncate font-mono text-xs", "{option}" }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The check that draws itself inside the closed ring.
#[component]
fn RingCheck() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces = *should_reduce_motion.peek();
    let is_drawing = use_signal(|| false);
    let is_drawn = reduces || is_drawing();
    let dashes = dashes_of(is_drawn, CHECK_START);
    let style = draw_style_of(is_drawing(), CHECK_TRANSITION);
    rsx! {
        path {
            d: RING_CHECK,
            fill: "none",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            class: "stroke-current",
            "pathLength": "1",
            "stroke-dashoffset": "0",
            "stroke-dasharray": dashes,
            style,
            onmounted: move |event| start_drawing(event, is_drawing),
        }
    }
}

/// A ring that closes over the upload; once `is_done`, a check draws
/// itself inside it.
#[component]
fn UploadRing(is_done: bool) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduces = *should_reduce_motion.peek();
    let is_drawing = use_signal(|| false);
    let is_drawn = reduces || is_drawing();
    let dashes = dashes_of(is_drawn, RING_START);
    let plays = !reduces && is_drawing();
    let style = draw_style_of(plays, RING_TRANSITION);
    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "0 0 18 18",
            class: "size-[18px]",
            g { transform: "rotate(-90 9 9)",
                circle {
                    cx: "9",
                    cy: "9",
                    r: RING_RADIUS,
                    fill: "none",
                    "stroke-width": "2",
                    class: "stroke-current opacity-25",
                }
                circle {
                    cx: "9",
                    cy: "9",
                    r: RING_RADIUS,
                    fill: "none",
                    "stroke-width": "2",
                    "stroke-linecap": "round",
                    class: "stroke-current",
                    "pathLength": "1",
                    "stroke-dashoffset": "0",
                    "stroke-dasharray": dashes,
                    style,
                    onmounted: move |event| start_drawing(event, is_drawing),
                }
            }
            if is_done {
                RingCheck {}
            }
        }
    }
}

fn file_glyph_of(shows_ring: bool, is_confirmed: bool) -> Element {
    if shows_ring {
        return rsx! {
            UploadRing { is_done: is_confirmed }
        };
    }
    rsx! {
        FileTextIcon { class: "size-3.5" }
    }
}

/// A file of the prompt: a thumbnail for an image, a named row for any
/// other file, with the ring of its upload while it lasts.
#[component]
fn AttachmentTile(
    attachment: Attachment,
    disabled: bool,
    on_remove: EventHandler<String>,
) -> Element {
    let phase = use_upload_phase(attachment.is_uploading);
    let shows_ring = phase != UploadPhase::Settled;
    let is_confirmed = phase == UploadPhase::Confirming;
    // The ring layer of a thumbnail; a named row swaps its glyph instead.
    let ring = use_presence(shows_ring, RING_LAYER_MOTION);
    let detail = upload_word_of(&attachment);
    let remove_label = format!("Remove {}", attachment.name);
    let id = attachment.id.clone();
    let remove = move |_: MouseEvent| on_remove.call(id.clone());
    let is_image = attachment.kind == AttachmentKind::Image;
    if is_image {
        let image_label = format!("{}, {detail}", attachment.name);
        let thumbnail_style = thumbnail_style_of(attachment.preview_url.as_deref());
        let has_preview = attachment.preview_url.is_some();
        return rsx! {
            div { class: "group/tile relative size-11",
                span {
                    role: "img",
                    aria_label: image_label,
                    style: thumbnail_style,
                    class: THUMBNAIL,
                    if !has_preview {
                        ImageIcon { class: "text-muted-foreground size-4" }
                    }
                    if ring.is_mounted() {
                        span {
                            class: RING_LAYER,
                            style: ring.style(),
                            "data-ndekoui-presence": ring.mark(),
                            onmounted: move |event| ring.on_mounted(event),
                            UploadRing { is_done: is_confirmed }
                        }
                    }
                }
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::IconSm,
                    aria_label: remove_label,
                    disabled,
                    onclick: remove,
                    class: "absolute -end-1.5 -top-1.5 size-5",
                    XIcon { class: "size-3" }
                }
            }
        };
    }
    rsx! {
        div { class: FILE_TILE,
            span {
                aria_hidden: "true",
                class: "text-primary bg-primary/10 flex size-7 shrink-0 items-center justify-center rounded-md",
                Swap { swap_key: glyph_key_of(shows_ring), {file_glyph_of(shows_ring, is_confirmed)} }
            }
            span { class: "min-w-0 flex-1",
                span { class: "block truncate text-xs font-medium", "{attachment.name}" }
                span { class: "text-muted-foreground block text-xs tabular-nums",
                    Swap { swap_key: detail.clone(), "{detail}" }
                }
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: remove_label,
                disabled,
                onclick: remove,
                class: "text-muted-foreground",
                XIcon { class: "size-3.5" }
            }
        }
    }
}

/// One tile of the list, fading and growing in and out of its place.
#[component]
fn AttachmentRow(
    attachment: Attachment,
    presence: PresenceRow,
    disabled: bool,
    on_remove: EventHandler<String>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = tile_motion_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    rsx! {
        li {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            AttachmentTile { attachment, disabled, on_remove }
        }
    }
}

/// The files of the prompt. A file that goes leaves the flow at once, and
/// the others slide to their new places.
#[component]
fn AttachmentList() -> Element {
    let composer = use_context::<Composer>();
    let attachments = (composer.attachments)();
    let is_busy = (composer.phase)() != Phase::Idle;
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let slide = use_layout_slide();
    let glide = spring_of(reduce);
    let order = ids_of(&attachments);
    // Measures the tiles before the list below changes the page.
    slide.follow(&order, &glide, reduce);
    let list = use_presence_list(
        &attachments,
        |item: &Attachment| item.id.clone(),
        PresenceMode::PopLayout,
    );
    let rows = list.rows();
    let has_attachments = !attachments.is_empty();
    let list_classes = cn(&["flex flex-wrap gap-2", attachment_space_of(has_attachments)]);
    let remove = move |id: String| composer.remove_attachment(&id);
    rsx! {
        ul {
            aria_label: "Attachments",
            class: list_classes,
            "data-ndekoui-slide": slide.mark(),
            onmounted: move |event| slide.on_mounted(event),
            for row in rows {
                AttachmentRow {
                    key: "{row.key}",
                    attachment: row.item,
                    presence: row.presence,
                    disabled: is_busy,
                    on_remove: remove,
                }
            }
        }
    }
}

/// The red dot of a recording, blinking while the composer is on screen.
#[component]
fn RecordingDot(is_blinking: bool) -> Element {
    let blink = blink_class_of(is_blinking);
    let classes = cn(&["bg-destructive size-2 shrink-0 rounded-full", blink]);
    rsx! {
        span { aria_hidden: "true", class: classes }
    }
}

/// The strip that lies over the footer while the microphone records: the
/// level, the time, Cancel and Done.
#[component]
fn RecordingStrip(is_done_pressed: bool) -> Element {
    let composer = use_context::<Composer>();
    let gate = try_use_context::<ClockGateContext>();
    let is_on_screen = match gate {
        Some(ClockGateContext(is_open)) => is_open(),
        None => true,
    };
    let started_at = (composer.recording_since)();
    let done_classes = pressed_solid_of(is_done_pressed);
    rsx! {
        div { class: "flex h-8 items-center gap-2.5 ps-2",
            RecordingDot { is_blinking: is_on_screen }
            LevelBars {
                is_active: is_on_screen,
                count: 28,
                seed: 0.6,
                class: "min-w-0 flex-1 justify-end overflow-hidden",
            }
            ClockSince {
                started_at,
                is_running: true,
                class: "text-muted-foreground w-9 shrink-0 text-end text-xs",
            }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| composer.cancel_recording(),
                class: "text-muted-foreground",
                "Cancel"
            }
            Button {
                size: ButtonSize::Sm,
                onclick: move |_| composer.finish_recording(),
                class: done_classes,
                "Done"
            }
        }
    }
}

/// The controls under the field. It keeps its place while the recording
/// strip lies over it, so nothing resizes when one becomes the other.
#[component]
fn FooterBar(pressed: Option<PressKey>) -> Element {
    let composer = use_context::<Composer>();
    let phase = (composer.phase)();
    let is_recording = phase == Phase::Recording;
    let is_answering = phase == Phase::Answering;
    let is_busy = phase != Phase::Idle;
    let draft = (composer.draft)();
    let attachments = (composer.attachments)();
    let can_send = can_send_of(&draft, &attachments);
    let is_key_enabled = is_answering || can_send;
    let footer_classes = cn(&[FOOTER, footer_class_of(is_recording)]);
    let is_attach_pressed = pressed == Some(PressKey::Attach);
    let attach_classes = cn(&["text-muted-foreground", pressed_quiet_of(is_attach_pressed)]);
    let is_mic_pressed = pressed == Some(PressKey::Mic);
    let mic_classes = cn(&["text-muted-foreground", pressed_quiet_of(is_mic_pressed)]);
    let is_send_pressed = pressed == Some(PressKey::Send);
    let send_classes = pressed_solid_of(is_send_pressed);
    let send_label = send_key_label_of(is_answering);
    let answering_key = is_answering.to_string();
    rsx! {
        div { inert: is_recording, class: footer_classes,
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Icon,
                aria_label: "Attach files",
                disabled: is_busy,
                onclick: move |_| composer.open_picker(),
                class: attach_classes,
                PaperclipIcon {}
            }
            PermissionModeMenu { mode: composer.mode, disabled: is_busy }
            ModelMenu { model_id: composer.model_id, disabled: is_busy }
            ConnectedAppsMenu { apps: composer.apps, disabled: is_busy }
            FolderMenu { folder: composer.folder, disabled: is_busy }
            span { class: "ms-auto flex items-center gap-1",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Dictate",
                    disabled: is_busy,
                    onclick: move |_| composer.start_recording(),
                    class: mic_classes,
                    MicIcon {}
                }
                Button {
                    size: ButtonSize::Icon,
                    aria_label: send_label,
                    disabled: !is_key_enabled,
                    focusable_when_disabled: true,
                    onclick: move |_| composer.press_send_key(),
                    class: send_classes,
                    Swap { swap_key: answering_key, {send_glyph_of(is_answering)} }
                }
            }
        }
    }
}

/// The field with its files and its controls. Files dropped on it or
/// pasted into the field are attached.
#[component]
fn ComposerShell(pressed: Option<PressKey>) -> Element {
    let composer = use_context::<Composer>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let is_recording = (composer.phase)() == Phase::Recording;
    let is_dragging_files = (composer.is_dragging_files)();
    let draft = (composer.draft)();
    let autosize = use_autosize(&draft, MAX_FIELD_HEIGHT);
    let field_mark = autosize.mark();
    let field_selector = autosize.selector();
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive!(|field_mark| {
        if field_mark.is_none() {
            return;
        }
        composer.start(&field_selector);
    }));
    use_drop(move || composer.close());
    let strip = use_presence(is_recording, rise_presence_of(reduce));
    let drop_layer = use_presence(is_dragging_files, DROP_MOTION);
    let is_done_pressed = pressed == Some(PressKey::Done);
    let mut draft_signal = composer.draft;
    rsx! {
        div { class: SHELL,
            AnimatedSize {
                AttachmentList {}
                Textarea {
                    value: draft,
                    on_value_change: move |text: String| draft_signal.set(text),
                    class: FIELD,
                    rows: "1",
                    aria_label: "Prompt",
                    placeholder: PLACEHOLDER,
                    readonly: is_recording,
                    "data-ndekoui-autosize": autosize.mark(),
                    onkeydown: move |event: KeyboardEvent| composer.handle_field_keys(&event),
                    onmounted: move |_| autosize.on_mounted(),
                }
                input {
                    r#type: "file",
                    multiple: true,
                    tabindex: "-1",
                    aria_hidden: "true",
                    class: "hidden",
                }
            }
            div { class: "relative pt-1",
                FooterBar { pressed }
                if strip.is_mounted() {
                    div {
                        class: "absolute inset-x-0 bottom-0",
                        style: strip.style(),
                        "data-ndekoui-presence": strip.mark(),
                        onmounted: move |event| strip.on_mounted(event),
                        RecordingStrip { is_done_pressed }
                    }
                }
            }
            if drop_layer.is_mounted() {
                div {
                    class: DROP_LAYER,
                    style: drop_layer.style(),
                    "data-ndekoui-presence": drop_layer.mark(),
                    onmounted: move |event| drop_layer.on_mounted(event),
                    UploadCloudIcon { class: "text-primary-ink size-5" }
                    p { class: "text-[13px] font-medium", "Drop to attach" }
                    p { class: "text-muted-foreground text-xs", "{drop_limits_of()}" }
                }
            }
        }
    }
}

/// One notice, fading in and out of the line under the composer.
#[component]
fn NoticeRow(notice: Notice, presence: PresenceRow) -> Element {
    let presence = use_row_presence(presence, fade_presence());
    rsx! {
        p {
            class: NOTICE,
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            span { class: "mt-0.5 shrink-0", {notice_icon_of(notice.tone)} }
            "{notice.text}"
        }
    }
}

/// The line under the composer: a new notice takes the place of the last.
#[component]
fn NoticeLine() -> Element {
    let composer = use_context::<Composer>();
    let items = notice_list_of((composer.notice)());
    let list = use_presence_list(&items, notice_key_of, PresenceMode::PopLayout);
    let rows = list.rows();
    rsx! {
        AnimatedSize {
            for row in rows {
                NoticeRow {
                    key: "{row.key}",
                    notice: row.item,
                    presence: row.presence,
                }
            }
        }
    }
}

fn demo_steps(composer: Composer, press: Callback<PressKey>) -> Vec<AutoplayStep> {
    let lead = PRESS_LEAD_MS as f64;
    let upload_settle = UPLOAD_MS + CHECK_HOLD_MS + 500;
    let words = words_of(TRANSCRIPT);
    let word_count = words.len() as u64;
    let stream_ms = (word_count + 1) * WORD_GAP_MS;
    let send_after = stream_ms + 700;
    let answer_hold = ANSWER_MS + 500;
    let mut mode = composer.mode;
    let mut model_id = composer.model_id;
    vec![
        AutoplayStep::new(1500.0, move || press.call(PressKey::Attach)),
        AutoplayStep::new(lead, move || composer.attach(vec![demo_file()])),
        AutoplayStep::new(upload_settle as f64, move || {
            mode.set(PermissionMode::Accept)
        }),
        AutoplayStep::new(1300.0, move || mode.set(PermissionMode::Ask)),
        AutoplayStep::new(900.0, move || model_id.set(OPUS_MODEL)),
        AutoplayStep::new(1100.0, move || press.call(PressKey::Mic)),
        AutoplayStep::new(lead, move || composer.start_recording()),
        AutoplayStep::new(2400.0, move || press.call(PressKey::Done)),
        AutoplayStep::new(lead, move || composer.finish_recording()),
        AutoplayStep::new(send_after as f64, move || press.call(PressKey::Send)),
        AutoplayStep::new(lead, move || composer.press_send_key()),
        AutoplayStep::new(answer_hold as f64, hold),
    ]
}

/// A coding agent's composer: files attach by picking, pasting or
/// dropping, each with its upload ring, and the footer picks the
/// permission mode, the model, the connected apps and the working folder.
/// The microphone records a dictation that lands word by word, and the
/// send key stops an answer under way.
#[component]
pub fn Prompt02() -> Element {
    let composer = use_composer();
    use_context_provider(|| composer);
    let (pressed, press) = use_press::<PressKey>();
    let autoplay = use_autoplay(
        demo_steps(composer, press),
        AutoplayOptions::new()
            .loop_after(2600.0)
            .on_reset(move || composer.reset()),
    );
    let kept = use_kept_height();
    let is_autoplaying = autoplay.is_autoplaying();
    let mut is_demonstrated = composer.is_demonstrated;
    is_demonstrated.set(is_autoplaying);
    let announcement = announcement_of(&(composer.notice)());
    let message = spoken_unless(is_autoplaying, &announcement).to_string();
    rsx! {
        div {
            class: "flex w-full max-w-2xl flex-col gap-2",
            "data-ndekoui-autoplay": autoplay.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                autoplay.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            onkeydown: move |event: KeyboardEvent| composer.handle_escape(&event),
            ClockGate { is_active: autoplay.is_in_view(),
                ComposerShell { pressed: pressed() }
                NoticeLine {}
            }
            LiveRegion { message }
        }
    }
}
