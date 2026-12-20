use leptos::ev;
use leptos::html::{Div, Input};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{ClipboardEvent, Element, FileList, HtmlElement, Url};
use ndekoui_leptos::file_drop::{File, take_picked_files};
use ndekoui_leptos::icons::{
    ArrowUpIcon, CalendarIcon, ChevronDownIcon, CircleAlertIcon, CircleCheckIcon, FileTextIcon,
    FolderIcon, HandIcon, ImageIcon, ListChecksIcon, LoaderIcon, MicIcon, PaperclipIcon,
    PencilIcon, PlugIcon, TableIcon, UploadCloudIcon, XIcon,
};
use ndekoui_leptos::menu::MenuCheckboxItem;
use ndekoui_leptos::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_layout_slide, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::position::Side;
use ndekoui_leptos::time::now_ms;
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use super::parts::clock::ClockSince;
use super::parts::lab_tile::LabTile;
use super::parts::labs::{LabId, MODELS, ModelOption, model_of};
use super::parts::use_autosize::{is_send_key, textarea_of, use_autosize};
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
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger,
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

fn mode_icon_of(mode: PermissionMode, class: &'static str) -> AnyView {
    match mode {
        PermissionMode::Ask => view! { <HandIcon class=class /> }.into_any(),
        PermissionMode::Accept => view! { <PencilIcon class=class /> }.into_any(),
        PermissionMode::Plan => view! { <ListChecksIcon class=class /> }.into_any(),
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

fn app_icon_of(id: AppId) -> AnyView {
    match id {
        AppId::Calendar => view! { <CalendarIcon /> }.into_any(),
        AppId::Drive => view! { <FolderIcon /> }.into_any(),
        AppId::Tracker => view! { <TableIcon /> }.into_any(),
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

fn next_track_of(last: Option<&UploadTrack>, is_uploading: bool) -> UploadTrack {
    let Some(last) = last else {
        return UploadTrack {
            was_uploading: is_uploading,
            finished: 0,
        };
    };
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
/// before it settles. The finished upload is seen in the same pass as the
/// flag, so the ring never shows the settled look between the two.
fn use_upload_phase(is_uploading: Signal<bool>) -> Signal<UploadPhase> {
    let track = Memo::new(move |last: Option<&UploadTrack>| {
        let now = is_uploading.get();
        next_track_of(last, now)
    });
    let settled = RwSignal::new(0_u32);
    let timeouts = use_timeouts();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let finished = track.get().finished;
        let has_finished = finished > 0;
        if !has_finished {
            return;
        }
        timeouts.schedule(move || settled.set(finished), CHECK_HOLD_MS);
    });
    Signal::derive(move || {
        let current = track.get();
        let is_confirming = current.finished > settled.get();
        upload_phase_of(is_uploading.get(), is_confirming)
    })
}

/// Whether a stroke that mounted undrawn draws now: false for its first
/// frames, so the page paints the start before the transition runs.
fn use_drawing() -> RwSignal<bool> {
    let is_drawing = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        request_animation_frame(move || {
            request_animation_frame(move || {
                let _ = is_drawing.try_set(true);
            });
        });
    });
    is_drawing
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
fn notice_icon_of(tone: NoticeTone) -> AnyView {
    match tone {
        NoticeTone::Working => {
            view! { <LoaderIcon class="text-muted-foreground size-4 animate-spin" /> }.into_any()
        }
        NoticeTone::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        NoticeTone::Stopped => view! {
            <span class="flex size-4 items-center justify-center">
                <span class="bg-muted-foreground size-2 rounded-[2px]"></span>
            </span>
        }
        .into_any(),
        NoticeTone::Refusal => {
            view! { <CircleAlertIcon class="text-warning-foreground size-4" /> }.into_any()
        }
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

const FILES_TYPE: &str = "Files";

fn seed_notice() -> Notice {
    notice_of(NoticeTone::Done, "Answered")
}

/// What a picked, pasted or dropped file brings; a demonstration attaches
/// one without a file behind it.
struct Incoming {
    name: String,
    size: u64,
    kind: AttachmentKind,
    file: Option<File>,
}

fn demo_file() -> Incoming {
    Incoming {
        name: "q3-invoices.csv".to_string(),
        size: 86_400,
        kind: AttachmentKind::File,
        file: None,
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

fn kind_of(file: &File) -> AttachmentKind {
    let media_type = file.type_();
    let is_image = media_type.starts_with("image/");
    if is_image {
        return AttachmentKind::Image;
    }
    AttachmentKind::File
}

fn incoming_of(file: File) -> Incoming {
    let size = file.size() as u64;
    Incoming {
        name: file.name(),
        size,
        kind: kind_of(&file),
        file: Some(file),
    }
}

fn preview_url_of(incoming: &Incoming) -> Option<String> {
    let file = incoming.file.as_ref()?;
    if incoming.kind != AttachmentKind::Image {
        return None;
    }
    Url::create_object_url_with_blob(file).ok()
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

fn has_dragged_files(event: &ev::DragEvent) -> bool {
    let Some(transfer) = event.data_transfer() else {
        return false;
    };
    let types = transfer.types();
    let files_type = JsValue::from_str(FILES_TYPE);
    types.includes(&files_type, 0)
}

fn files_of(list: &FileList) -> Vec<File> {
    let count = list.length();
    let files = (0..count).filter_map(|index| list.get(index));
    files.collect()
}

fn dropped_files_of(event: &ev::DragEvent) -> Vec<File> {
    let transfer = event.data_transfer();
    let list = transfer.and_then(|transfer| transfer.files());
    let Some(list) = list else {
        return Vec::new();
    };
    files_of(&list)
}

fn pasted_files_of(event: &ClipboardEvent) -> Vec<File> {
    let transfer = event.clipboard_data();
    let list = transfer.and_then(|transfer| transfer.files());
    let Some(list) = list else {
        return Vec::new();
    };
    files_of(&list)
}

fn revoke_preview(attachment: &Attachment) {
    if let Some(url) = &attachment.preview_url {
        let _ = Url::revoke_object_url(url);
    }
}

fn send_key_label_of(is_answering: bool) -> &'static str {
    if is_answering {
        return "Stop the answer";
    }
    "Send the prompt"
}

fn send_glyph_of(is_answering: bool) -> AnyView {
    if is_answering {
        return view! { <span aria-hidden="true" class="size-2.5 rounded-[2px] bg-current"></span> }
            .into_any();
    }
    view! { <ArrowUpIcon /> }.into_any()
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

fn ids_of(attachments: &[Attachment]) -> Vec<String> {
    let ids = attachments.iter().map(|item| item.id.clone());
    ids.collect()
}

fn find_attachment(attachments: &[Attachment], id: &str) -> Option<Attachment> {
    let found = attachments.iter().find(|item| item.id == id);
    found.cloned()
}

/// The attachment while its id is in the list, the last one seen while
/// its tile leaves.
fn kept_attachment_of(
    found: Option<Attachment>,
    last: Option<&Attachment>,
    first: &Attachment,
) -> Attachment {
    if let Some(found) = found {
        return found;
    }
    let kept = last.unwrap_or(first);
    kept.clone()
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

/// Gives the focus to the control `selector` finds in the composer, once
/// the page has drawn it.
fn focus_in(shell: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || {
        let Some(shell) = shell.get_untracked() else {
            return;
        };
        let found = shell.query_selector(selector).ok().flatten();
        let Some(found) = found else {
            return;
        };
        let Ok(target) = found.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = target.focus();
    });
}

/// `caretToEnd`: puts the caret after the last character once the page
/// shows the new text.
fn caret_to_end(shell: NodeRef<Div>) {
    request_animation_frame(move || {
        let Some(shell) = shell.get_untracked() else {
            return;
        };
        let host: &Element = &shell;
        let Some(field) = textarea_of(host) else {
            return;
        };
        let text = field.value();
        let length = text.encode_utf16().count();
        let end = length as u32;
        let _ = field.focus();
        let _ = field.set_selection_range(end, end);
    });
}

/// The composer's state and what changes it.
#[derive(Clone, Copy)]
struct Composer {
    draft: RwSignal<String>,
    attachments: RwSignal<Vec<Attachment>>,
    mode: RwSignal<PermissionMode>,
    model_id: RwSignal<&'static str>,
    apps: RwSignal<Vec<AppId>>,
    folder: RwSignal<&'static str>,
    phase: RwSignal<Phase>,
    recording_since: RwSignal<f64>,
    notice: RwSignal<Option<Notice>>,
    is_dragging_files: RwSignal<bool>,
    timeouts: Timeouts,
    shell: NodeRef<Div>,
    file_input: NodeRef<Input>,
    /// The object URLs made for thumbnails, revoked when the piece goes.
    previews: StoredValue<Vec<String>>,
    drag_depth: StoredValue<u32>,
    id_counter: StoredValue<u64>,
    sent_draft: StoredValue<String>,
    /// Whether the demonstration plays, once the autoplay is set up.
    demonstrated: StoredValue<Signal<bool>>,
}

impl Composer {
    fn new() -> Self {
        Self {
            draft: RwSignal::new(SEED_DRAFT.to_string()),
            attachments: RwSignal::new(seed_attachments()),
            mode: RwSignal::new(PermissionMode::Ask),
            model_id: RwSignal::new(SEED_MODEL),
            apps: RwSignal::new(vec![AppId::Calendar, AppId::Tracker]),
            folder: RwSignal::new(FOLDERS[0]),
            phase: RwSignal::new(Phase::Idle),
            recording_since: RwSignal::new(0.0),
            notice: RwSignal::new(Some(seed_notice())),
            is_dragging_files: RwSignal::new(false),
            timeouts: use_timeouts(),
            shell: NodeRef::new(),
            file_input: NodeRef::new(),
            previews: StoredValue::new(Vec::new()),
            drag_depth: StoredValue::new(0),
            id_counter: StoredValue::new(0),
            sent_draft: StoredValue::new(String::new()),
            demonstrated: StoredValue::new(Signal::stored(false)),
        }
    }

    fn is_demonstrated(self) -> bool {
        let demonstrated = self.demonstrated.get_value();
        demonstrated.get_untracked()
    }

    fn is_busy(self) -> bool {
        self.phase.get_untracked() != Phase::Idle
    }

    fn can_send(self) -> bool {
        let draft = self.draft.get_untracked();
        self.attachments
            .with_untracked(|attachments| can_send_of(&draft, attachments))
    }

    fn next_id(self) -> String {
        self.id_counter.update_value(|counter| *counter += 1);
        let number = self.id_counter.get_value();
        format!("file-{number}")
    }

    fn finish_upload(self, id: &str) {
        self.attachments.update(|current| {
            for item in current.iter_mut() {
                if item.id == id {
                    item.is_uploading = false;
                }
            }
        });
    }

    fn attach(self, incoming: Vec<Incoming>) {
        let count = self.attachments.with_untracked(Vec::len);
        let room = MAX_FILES.saturating_sub(count);
        let mut accepted: Vec<Attachment> = Vec::new();
        let mut too_large_name: Option<String> = None;
        let mut has_overflow = false;
        for item in incoming {
            let is_too_large = item.size > MAX_BYTES;
            if is_too_large {
                too_large_name = Some(item.name);
                continue;
            }
            let is_out_of_room = accepted.len() >= room;
            if is_out_of_room {
                has_overflow = true;
                continue;
            }
            let preview_url = preview_url_of(&item);
            if let Some(url) = &preview_url {
                let kept = url.clone();
                self.previews.update_value(|urls| urls.push(kept));
            }
            let id = self.next_id();
            accepted.push(Attachment {
                id,
                name: item.name,
                size: item.size,
                kind: item.kind,
                is_uploading: true,
                preview_url,
            });
        }
        let added = accepted.clone();
        self.attachments.update(|current| current.extend(added));
        for (index, item) in accepted.into_iter().enumerate() {
            let stagger = index as u64 * 250;
            let id = item.id;
            let delay = UPLOAD_MS + stagger;
            self.timeouts
                .schedule(move || self.finish_upload(&id), delay);
        }
        let refusal = refusal_of(too_large_name.as_deref(), has_overflow);
        if let Some(text) = refusal {
            self.notice.set(Some(notice_of(NoticeTone::Refusal, text)));
        }
    }

    fn add_files(self, files: Vec<File>) {
        let incoming = files.into_iter().map(incoming_of);
        self.attach(incoming.collect());
    }

    fn remove_attachment(self, id: &str) {
        let removed = self
            .attachments
            .with_untracked(|attachments| find_attachment(attachments, id));
        if let Some(removed) = removed {
            revoke_preview(&removed);
        }
        self.attachments
            .update(|current| current.retain(|item| item.id != id));
        self.notice.set(None);
    }

    fn open_picker(self) {
        let Some(input) = self.file_input.get_untracked() else {
            return;
        };
        input.click();
    }

    fn pick_files(self, event: &ev::Event) {
        let files = take_picked_files(event);
        if files.is_empty() {
            return;
        }
        self.add_files(files);
    }

    fn paste_files(self, event: &ClipboardEvent) {
        let files = pasted_files_of(event);
        if files.is_empty() {
            return;
        }
        event.prevent_default();
        self.add_files(files);
    }

    fn enter_drag(self, event: &ev::DragEvent) {
        if !has_dragged_files(event) {
            return;
        }
        event.prevent_default();
        self.drag_depth.update_value(|depth| *depth += 1);
        self.is_dragging_files.set(true);
    }

    fn hold_drag(self, event: &ev::DragEvent) {
        if has_dragged_files(event) {
            event.prevent_default();
        }
    }

    fn leave_drag(self, event: &ev::DragEvent) {
        if !has_dragged_files(event) {
            return;
        }
        self.drag_depth
            .update_value(|depth| *depth = depth.saturating_sub(1));
        let depth = self.drag_depth.get_value();
        if depth == 0 {
            self.is_dragging_files.set(false);
        }
    }

    fn drop_files(self, event: &ev::DragEvent) {
        if !has_dragged_files(event) {
            return;
        }
        event.prevent_default();
        self.drag_depth.set_value(0);
        self.is_dragging_files.set(false);
        let files = dropped_files_of(event);
        if self.is_busy() {
            return;
        }
        self.add_files(files);
    }

    fn start_recording(self) {
        self.notice.set(None);
        self.recording_since.set(now_ms());
        self.phase.set(Phase::Recording);
        if self.is_demonstrated() {
            return;
        }
        focus_in(self.shell, DONE_BUTTON);
    }

    fn cancel_recording(self) {
        self.phase.set(Phase::Idle);
        focus_in(self.shell, MIC_BUTTON);
    }

    fn finish_recording(self) {
        self.phase.set(Phase::Idle);
        let words = words_of(TRANSCRIPT);
        let word_count = words.len() as u64;
        let draft = self.draft;
        for (index, word) in words.into_iter().enumerate() {
            let position = index as u64 + 1;
            let delay = position * WORD_GAP_MS;
            let append = move || {
                let current = draft.get_untracked();
                let next = append_word(&current, &word);
                draft.set(next);
            };
            self.timeouts.schedule(append, delay);
        }
        if self.is_demonstrated() {
            return;
        }
        let stream_end = (word_count + 1) * WORD_GAP_MS;
        let shell = self.shell;
        self.timeouts
            .schedule(move || caret_to_end(shell), stream_end);
        caret_to_end(shell);
    }

    fn send(self) {
        if !self.can_send() {
            return;
        }
        if self.is_busy() {
            return;
        }
        self.timeouts.clear_all();
        let draft = self.draft.get_untracked();
        self.sent_draft.set_value(draft);
        let mode = self.mode.get_untracked();
        let phrase = mode_phrase_of(mode);
        let model_id = self.model_id.get_untracked();
        let model = model_of(model_id);
        let folder = self.folder.get_untracked();
        self.phase.set(Phase::Answering);
        let working = format!("{} is working in {folder}, {phrase}", model.name);
        self.notice
            .set(Some(notice_of(NoticeTone::Working, working)));
        let sent = self.attachments.get_untracked();
        let answer = move || self.finish_answer(&sent, model.name);
        self.timeouts.schedule(answer, ANSWER_MS);
    }

    fn finish_answer(self, sent: &[Attachment], model_name: &str) {
        for attachment in sent {
            revoke_preview(attachment);
        }
        self.phase.set(Phase::Idle);
        self.draft.set(String::new());
        self.attachments.set(Vec::new());
        let answered = format!("{model_name} answered");
        self.notice.set(Some(notice_of(NoticeTone::Done, answered)));
    }

    fn stop(self) {
        self.timeouts.clear_all();
        self.phase.set(Phase::Idle);
        let sent = self.sent_draft.get_value();
        self.draft.set(sent);
        let stopped = notice_of(
            NoticeTone::Stopped,
            "Stopped. Your prompt is back in the field",
        );
        self.notice.set(Some(stopped));
        caret_to_end(self.shell);
    }

    fn press_send_key(self) {
        let is_answering = self.phase.get_untracked() == Phase::Answering;
        if is_answering {
            self.stop();
            return;
        }
        self.send();
    }

    fn handle_field_keys(self, event: &ev::KeyboardEvent) {
        if !is_send_key(event) {
            return;
        }
        event.prevent_default();
        self.send();
    }

    /// Escape drops the recording or stops the answer. Keys of a menu's
    /// popup never reach the composer, so every key here is its own.
    fn handle_escape(self, event: &ev::KeyboardEvent) {
        if event.key() != "Escape" {
            return;
        }
        let phase = self.phase.get_untracked();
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

    fn reset(self) {
        self.timeouts.clear_all();
        self.attachments.set(seed_attachments());
        self.draft.set(SEED_DRAFT.to_string());
        self.mode.set(PermissionMode::Ask);
        self.model_id.set(SEED_MODEL);
        self.phase.set(Phase::Idle);
        self.notice.set(Some(seed_notice()));
    }

    fn revoke_previews(self) {
        let urls = self.previews.try_get_value().unwrap_or_default();
        for url in urls {
            let _ = Url::revoke_object_url(&url);
        }
    }
}

/// The permission mode, picked from a menu above its trigger.
#[component]
fn PermissionModeMenu(
    mode: RwSignal<PermissionMode>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let label = Signal::derive(move || mode_label_of(mode.get()).to_string());
    let aria_label = move || format!("Permission mode: {}", label.get());
    let mode_value = Signal::derive(move || mode_key_of(mode.get()).to_string());
    let icon = move || mode_icon_of(mode.get(), "size-3.5");
    let change = Callback::new(move |next: String| {
        if let Some(next) = mode_of_key(&next) {
            mode.set(next);
        }
    });
    let trigger_class = trigger_class_of(ButtonVariant::Ghost, QUIET_TRIGGER);
    let mode_items = move || {
        MODES
            .into_iter()
            .map(|item_mode| {
                view! {
                    <DropdownMenuRadioItem
                        value=mode_key_of(item_mode)
                        close_on_click=true
                        class="h-auto items-start py-1.5"
                    >
                        {mode_icon_of(item_mode, "mt-0.5")}
                        <span class="flex min-w-0 flex-col">
                            <span>{mode_label_of(item_mode)}</span>
                            <span class="text-muted-foreground text-xs">
                                {mode_hint_of(item_mode)}
                            </span>
                        </span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class disabled=disabled attr:aria-label=aria_label>
                <Swap swap_key=mode_value>{icon}</Swap>
                <WordRoll text=label labels=mode_labels() />
                <ChevronDownIcon class="size-3.5 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-64">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Before the agent changes files"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=mode_value on_value_change=change>
                        {mode_items}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// The model of the lab's family, picked from a menu above its trigger.
#[component]
fn ModelMenu(
    model_id: RwSignal<&'static str>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let name = Signal::derive(move || {
        let model = model_of(model_id.get());
        model.name.to_string()
    });
    let aria_label = move || format!("Model: {}", name.get());
    let tile = move || {
        let model = model_of(model_id.get());
        view! { <LabTile lab=model.lab size=BrandTileSize::Sm /> }
    };
    let value = Signal::derive(move || model_id.get().to_string());
    let change = Callback::new(move |next: String| {
        if let Some(id) = family_id_of(&next) {
            model_id.set(id);
        }
    });
    let trigger_class = trigger_class_of(ButtonVariant::Ghost, QUIET_TRIGGER);
    let model_items = move || {
        family_models()
            .into_iter()
            .map(|option| {
                view! {
                    <DropdownMenuRadioItem
                        value=option.id
                        close_on_click=true
                        class="h-auto items-start py-1.5"
                    >
                        <LabTile lab=option.lab size=BrandTileSize::Sm class="mt-0.5" />
                        <span class="flex min-w-0 flex-col">
                            <span>{option.name}</span>
                            <span class="text-muted-foreground text-xs">{option.hint}</span>
                        </span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class disabled=disabled attr:aria-label=aria_label>
                {tile}
                <WordRoll text=name labels=family_labels() />
                <ChevronDownIcon class="size-3.5 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-64">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Model"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=value on_value_change=change>
                        {model_items}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// The apps the agent may reach, each turned on or off by a switch row.
#[component]
fn ConnectedAppsMenu(
    apps: RwSignal<Vec<AppId>>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let count = Signal::derive(move || apps.with(Vec::len));
    let number = Signal::derive(move || count.get() as f64);
    let aria_label = move || apps_label_of(count.get());
    let trigger_class = trigger_class_of(ButtonVariant::Ghost, QUIET_TRIGGER);
    // The popup draws its items again each time it opens.
    let item_class = StoredValue::new(cn(&[MENU_ITEM, "group/app h-auto py-1.5"]));
    let app_items = move || {
        APPS.into_iter()
            .map(|app| {
                let is_on = Signal::derive(move || apps.with(|current| current.contains(&app.id)));
                let toggle = Callback::new(move |checked: bool| {
                    let current = apps.get_untracked();
                    let next = with_app(&current, app.id, checked);
                    apps.set(next);
                });
                view! {
                    <MenuCheckboxItem
                        checked=is_on
                        on_checked_change=toggle
                        class=item_class.get_value()
                    >
                        {app_icon_of(app.id)}
                        <span class="flex min-w-0 flex-1 flex-col">
                            <span>{app.name}</span>
                            <span class="text-muted-foreground text-xs">{app.hint}</span>
                        </span>
                        <span aria-hidden="true" class=SWITCH_TRACK>
                            <span class=SWITCH_THUMB></span>
                        </span>
                    </MenuCheckboxItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class disabled=disabled attr:aria-label=aria_label>
                <PlugIcon class="size-3.5" />
                <MotionNumber value=number />
                <ChevronDownIcon class="size-3.5 opacity-60" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-64">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Connected apps"</DropdownMenuGroupLabel>
                    {app_items}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// The folder the agent works in.
#[component]
fn FolderMenu(
    folder: RwSignal<&'static str>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let value = Signal::derive(move || folder.get().to_string());
    let aria_label = move || format!("Working folder: {}", value.get());
    let change = Callback::new(move |next: String| {
        if let Some(found) = folder_of(&next) {
            folder.set(found);
        }
    });
    let trigger_class = trigger_class_of(ButtonVariant::Outline, FOLDER_TRIGGER);
    let folder_items = move || {
        FOLDERS
            .into_iter()
            .map(|option| {
                view! {
                    <DropdownMenuRadioItem value=option close_on_click=true>
                        <FolderIcon />
                        <span class="truncate font-mono text-xs">{option}</span>
                    </DropdownMenuRadioItem>
                }
            })
            .collect_view()
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger class=trigger_class disabled=disabled attr:aria-label=aria_label>
                <FolderIcon class="text-muted-foreground size-3.5" />
                <span class="min-w-0 truncate font-mono text-[11px]">
                    <Swap swap_key=value>{move || folder.get()}</Swap>
                </span>
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Top class="w-60">
                <DropdownMenuGroup>
                    <DropdownMenuGroupLabel>"Working folder"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=value on_value_change=change>
                        {folder_items}
                    </DropdownMenuRadioGroup>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
    .into_any()
}

/// The check that draws itself inside the closed ring.
#[component]
fn RingCheck() -> impl IntoView {
    let reduces = use_prefers_reduced_motion().get_untracked();
    let is_drawing = use_drawing();
    let dashes = move || {
        let is_drawn = reduces || is_drawing.get();
        dashes_of(is_drawn, CHECK_START)
    };
    let style = move || draw_style_of(is_drawing.get(), CHECK_TRANSITION);
    view! {
        <path
            d=RING_CHECK
            fill="none"
            stroke-width="1.75"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="stroke-current"
            pathLength="1"
            stroke-dashoffset="0"
            stroke-dasharray=dashes
            style=style
        ></path>
    }
}

/// A ring that closes over the upload; once `is_done`, a check draws
/// itself inside it.
#[component]
fn UploadRing(#[prop(into)] is_done: Signal<bool>) -> impl IntoView {
    let reduces = use_prefers_reduced_motion().get_untracked();
    let is_drawing = use_drawing();
    let dashes = move || {
        let is_drawn = reduces || is_drawing.get();
        dashes_of(is_drawn, RING_START)
    };
    let style = move || {
        let plays = !reduces && is_drawing.get();
        draw_style_of(plays, RING_TRANSITION)
    };
    view! {
        <svg aria-hidden="true" viewBox="0 0 18 18" class="size-[18px]">
            <g transform="rotate(-90 9 9)">
                <circle
                    cx="9"
                    cy="9"
                    r=RING_RADIUS
                    fill="none"
                    stroke-width="2"
                    class="stroke-current opacity-25"
                ></circle>
                <circle
                    cx="9"
                    cy="9"
                    r=RING_RADIUS
                    fill="none"
                    stroke-width="2"
                    stroke-linecap="round"
                    class="stroke-current"
                    pathLength="1"
                    stroke-dashoffset="0"
                    stroke-dasharray=dashes
                    style=style
                ></circle>
            </g>
            <Show when=move || is_done.get()>
                <RingCheck />
            </Show>
        </svg>
    }
    .into_any()
}

fn file_glyph_of(shows_ring: bool, is_confirmed: Signal<bool>) -> AnyView {
    if shows_ring {
        return view! { <UploadRing is_done=is_confirmed /> }.into_any();
    }
    view! { <FileTextIcon class="size-3.5" /> }.into_any()
}

/// A file of the prompt: a thumbnail for an image, a named row for any
/// other file, with the ring of its upload while it lasts.
#[component]
fn AttachmentTile(
    attachment: Memo<Attachment>,
    on_remove: Callback<String>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let is_uploading = Signal::derive(move || attachment.with(|item| item.is_uploading));
    let phase = use_upload_phase(is_uploading);
    let shows_ring = Signal::derive(move || phase.get() != UploadPhase::Settled);
    let is_confirmed = Signal::derive(move || phase.get() == UploadPhase::Confirming);
    let detail = Signal::derive(move || attachment.with(upload_word_of));
    let remove_label = move || attachment.with(|item| format!("Remove {}", item.name));
    let remove = move |_: ev::MouseEvent| {
        let id = attachment.with_untracked(|item| item.id.clone());
        on_remove.run(id);
    };
    let is_image = attachment.with_untracked(|item| item.kind == AttachmentKind::Image);
    if is_image {
        let image_label =
            move || attachment.with(|item| format!("{}, {}", item.name, detail.get()));
        let thumbnail_style =
            move || attachment.with(|item| thumbnail_style_of(item.preview_url.as_deref()));
        let has_preview = move || attachment.with(|item| item.preview_url.is_some());
        let ring = use_presence(shows_ring, Signal::stored(RING_LAYER_MOTION));
        return view! {
            <div class="group/tile relative size-11">
                <span role="img" aria-label=image_label style=thumbnail_style class=THUMBNAIL>
                    <Show when=move || !has_preview()>
                        <ImageIcon class="text-muted-foreground size-4" />
                    </Show>
                    <Show when=move || ring.is_mounted()>
                        <span class=RING_LAYER style=move || ring.style() node_ref=ring.node()>
                            <UploadRing is_done=is_confirmed />
                        </span>
                    </Show>
                </span>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    attr:aria-label=remove_label
                    disabled=disabled
                    on_click=remove
                    class="absolute -end-1.5 -top-1.5 size-5"
                >
                    <XIcon class="size-3" />
                </Button>
            </div>
        }
        .into_any();
    }
    let glyph_key = Signal::derive(move || glyph_key_of(shows_ring.get()).to_string());
    let glyph = move || file_glyph_of(shows_ring.get(), is_confirmed);
    let name = move || attachment.with(|item| item.name.clone());
    view! {
        <div class=FILE_TILE>
            <span
                aria-hidden="true"
                class="text-primary bg-primary/10 flex size-7 shrink-0 items-center justify-center rounded-md"
            >
                <Swap swap_key=glyph_key>{glyph}</Swap>
            </span>
            <span class="min-w-0 flex-1">
                <span class="block truncate text-xs font-medium">{name}</span>
                <span class="text-muted-foreground block text-xs tabular-nums">
                    <Swap swap_key=detail>{move || detail.get()}</Swap>
                </span>
            </span>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=remove_label
                disabled=disabled
                on_click=remove
                class="text-muted-foreground"
            >
                <XIcon class="size-3.5" />
            </Button>
        </div>
    }
    .into_any()
}

/// One tile of the list, fading and growing in and out of its place. It
/// follows its attachment by id, and keeps the last one while it leaves.
#[component]
fn AttachmentRow(
    id: String,
    presence: PresenceRow,
    attachments: RwSignal<Vec<Attachment>>,
    on_remove: Callback<String>,
    #[prop(into)] disabled: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || tile_motion_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let first = attachments.with_untracked(|all| find_attachment(all, &id));
    let Some(first) = first else {
        return ().into_any();
    };
    let attachment = Memo::new(move |last: Option<&Attachment>| {
        let found = attachments.with(|all| find_attachment(all, &id));
        kept_attachment_of(found, last, &first)
    });
    view! {
        <li style=move || presence.style() node_ref=presence.node()>
            <AttachmentTile attachment=attachment on_remove=on_remove disabled=disabled />
        </li>
    }
    .into_any()
}

/// The files of the prompt. A file that goes leaves the flow at once, and
/// the others slide to their new places.
#[component]
fn AttachmentList(composer: Composer) -> impl IntoView {
    let attachments = composer.attachments;
    let should_reduce_motion = use_prefers_reduced_motion();
    let slide = use_layout_slide();
    let first_ids = attachments.with_untracked(|items| ids_of(items));
    let drawn_ids = RwSignal::new(first_ids);
    // The tiles are measured before the page shows the new order, then
    // slide there.
    Effect::new(move |_| {
        let next = attachments.with(|items| ids_of(items));
        let is_same = drawn_ids.with_untracked(|drawn| *drawn == next);
        if is_same {
            return;
        }
        let reduce = should_reduce_motion.get_untracked();
        let glide = spring_of(reduce);
        slide.slide_on_change(glide, reduce);
        drawn_ids.set(next);
    });
    let rows = use_presence_list(drawn_ids, String::clone, PresenceMode::PopLayout);
    let is_busy = Signal::derive(move || composer.phase.get() != Phase::Idle);
    let remove = Callback::new(move |id: String| composer.remove_attachment(&id));
    let list_classes = move || {
        let has_attachments = attachments.with(|items| !items.is_empty());
        cn(&["flex flex-wrap gap-2", attachment_space_of(has_attachments)])
    };
    view! {
        <ul aria-label="Attachments" class=list_classes node_ref=slide.node()>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <AttachmentRow
                    id=row.item
                    presence=row.presence
                    attachments=attachments
                    on_remove=remove
                    disabled=is_busy
                />
            </For>
        </ul>
    }
    .into_any()
}

fn blink_class_of(is_blinking: bool) -> &'static str {
    if is_blinking {
        return "animate-pulse";
    }
    ""
}

/// The red dot of a recording, blinking while the composer is on screen.
#[component]
fn RecordingDot(#[prop(into)] is_blinking: Signal<bool>) -> impl IntoView {
    let classes = move || {
        let blink = blink_class_of(is_blinking.get());
        cn(&["bg-destructive size-2 shrink-0 rounded-full", blink])
    };
    view! { <span aria-hidden="true" class=classes></span> }
}

/// The strip that lies over the footer while the microphone records: the
/// level, the time, Cancel and Done.
#[component]
fn RecordingStrip(
    composer: Composer,
    #[prop(into)] is_done_pressed: Signal<bool>,
) -> impl IntoView {
    let gate = use_context::<ClockGateContext>();
    let is_on_screen = match gate {
        Some(ClockGateContext(is_open)) => is_open,
        None => Signal::stored(true),
    };
    let done_classes = Signal::derive(move || pressed_solid_of(is_done_pressed.get()).to_string());
    view! {
        <div class="flex h-8 items-center gap-2.5 ps-2">
            <RecordingDot is_blinking=is_on_screen />
            <LevelBars
                is_active=is_on_screen
                count=28
                seed=0.6
                class="min-w-0 flex-1 justify-end overflow-hidden"
            />
            <ClockSince
                started_at=composer.recording_since
                is_running=true
                class="text-muted-foreground w-9 shrink-0 text-end text-xs"
            />
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                on_click=move |_| composer.cancel_recording()
                class="text-muted-foreground"
            >
                "Cancel"
            </Button>
            <Button
                size=ButtonSize::Sm
                on_click=move |_| composer.finish_recording()
                class=done_classes
            >
                "Done"
            </Button>
        </div>
    }
    .into_any()
}

/// The controls under the field. It keeps its place while the recording
/// strip lies over it, so nothing resizes when one becomes the other.
#[component]
fn FooterBar(composer: Composer, pressed: Signal<Option<PressKey>>) -> impl IntoView {
    let phase = composer.phase;
    let is_recording = Signal::derive(move || phase.get() == Phase::Recording);
    let is_answering = Signal::derive(move || phase.get() == Phase::Answering);
    let is_busy = Signal::derive(move || phase.get() != Phase::Idle);
    let can_send = Signal::derive(move || {
        let draft = composer.draft.get();
        composer
            .attachments
            .with(|attachments| can_send_of(&draft, attachments))
    });
    let is_key_disabled = Signal::derive(move || {
        let is_enabled = is_answering.get() || can_send.get();
        !is_enabled
    });
    let footer_classes = move || cn(&[FOOTER, footer_class_of(is_recording.get())]);
    let attach_classes = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Attach);
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let mic_classes = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Mic);
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let send_classes = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(PressKey::Send);
        pressed_solid_of(is_pressed).to_string()
    });
    let send_label = move || send_key_label_of(is_answering.get());
    let answering_key = Signal::derive(move || is_answering.get().to_string());
    let send_glyph = move || send_glyph_of(is_answering.get());
    view! {
        <div inert=move || is_recording.get() class=footer_classes>
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::Icon
                attr:aria-label="Attach files"
                disabled=is_busy
                on_click=move |_| composer.open_picker()
                class=attach_classes
            >
                <PaperclipIcon />
            </Button>
            <PermissionModeMenu mode=composer.mode disabled=is_busy />
            <ModelMenu model_id=composer.model_id disabled=is_busy />
            <ConnectedAppsMenu apps=composer.apps disabled=is_busy />
            <FolderMenu folder=composer.folder disabled=is_busy />
            <span class="ms-auto flex items-center gap-1">
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    attr:aria-label="Dictate"
                    disabled=is_busy
                    on_click=move |_| composer.start_recording()
                    class=mic_classes
                >
                    <MicIcon />
                </Button>
                <Button
                    size=ButtonSize::Icon
                    attr:aria-label=send_label
                    disabled=is_key_disabled
                    focusable_when_disabled=true
                    on_click=move |_| composer.press_send_key()
                    class=send_classes
                >
                    <Swap swap_key=answering_key>{send_glyph}</Swap>
                </Button>
            </span>
        </div>
    }
    .into_any()
}

/// The field with its files and its controls. Files dropped on it or
/// pasted into the field are attached.
#[component]
fn ComposerShell(composer: Composer, pressed: Signal<Option<PressKey>>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_recording = Signal::derive(move || composer.phase.get() == Phase::Recording);
    let draft = composer.draft;
    let draft_text = Signal::derive(move || draft.get());
    use_autosize(composer.shell, draft_text, MAX_FIELD_HEIGHT);
    let strip_motion = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let strip = use_presence(is_recording, strip_motion);
    let drop_layer = use_presence(composer.is_dragging_files, Signal::stored(DROP_MOTION));
    let is_done_pressed = Signal::derive(move || pressed.get() == Some(PressKey::Done));
    view! {
        <div
            node_ref=composer.shell
            on:dragenter=move |event: ev::DragEvent| composer.enter_drag(&event)
            on:dragover=move |event: ev::DragEvent| composer.hold_drag(&event)
            on:dragleave=move |event: ev::DragEvent| composer.leave_drag(&event)
            on:drop=move |event: ev::DragEvent| composer.drop_files(&event)
            class=SHELL
        >
            <AnimatedSize>
                <AttachmentList composer=composer />
                <Textarea
                    value=draft_text
                    on_value_change=move |text: String| draft.set(text)
                    on:keydown=move |event: ev::KeyboardEvent| composer.handle_field_keys(&event)
                    on:paste=move |event: ClipboardEvent| composer.paste_files(&event)
                    attr:rows="1"
                    attr:readonly=move || is_recording.get()
                    attr:aria-label="Prompt"
                    attr:placeholder=PLACEHOLDER
                    class=FIELD
                />
                <input
                    node_ref=composer.file_input
                    type="file"
                    multiple=true
                    tabindex="-1"
                    aria-hidden="true"
                    class="hidden"
                    on:change=move |event: ev::Event| composer.pick_files(&event)
                />
            </AnimatedSize>
            <div class="relative pt-1">
                <FooterBar composer=composer pressed=pressed />
                <Show when=move || strip.is_mounted()>
                    <div class="absolute inset-x-0 bottom-0" style=move || strip.style() node_ref=strip.node()>
                        <RecordingStrip composer=composer is_done_pressed=is_done_pressed />
                    </div>
                </Show>
            </div>
            <Show when=move || drop_layer.is_mounted()>
                <div class=DROP_LAYER style=move || drop_layer.style() node_ref=drop_layer.node()>
                    <UploadCloudIcon class="text-primary-ink size-5" />
                    <p class="text-[13px] font-medium">"Drop to attach"</p>
                    <p class="text-muted-foreground text-xs">{drop_limits_of()}</p>
                </div>
            </Show>
        </div>
    }
    .into_any()
}

/// One notice, fading in and out of the line under the composer.
#[component]
fn NoticeRow(notice: Notice, presence: PresenceRow) -> impl IntoView {
    let presence = use_row_presence(presence, Signal::stored(fade_presence()));
    view! {
        <p class=NOTICE style=move || presence.style() node_ref=presence.node()>
            <span class="mt-0.5 shrink-0">{notice_icon_of(notice.tone)}</span>
            {notice.text}
        </p>
    }
}

/// The line under the composer: a new notice takes the place of the last.
#[component]
fn NoticeLine(notice: RwSignal<Option<Notice>>) -> impl IntoView {
    let items = Signal::derive(move || notice_list_of(notice.get()));
    let rows = use_presence_list(items, notice_key_of, PresenceMode::PopLayout);
    view! {
        <AnimatedSize>
            <For each=move || rows.rows() key=|row| row.key.clone() let:row>
                <NoticeRow notice=row.item presence=row.presence />
            </For>
        </AnimatedSize>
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
    vec![
        AutoplayStep::new(1500.0, move || press.run(PressKey::Attach)),
        AutoplayStep::new(lead, move || composer.attach(vec![demo_file()])),
        AutoplayStep::new(upload_settle as f64, move || {
            composer.mode.set(PermissionMode::Accept)
        }),
        AutoplayStep::new(1300.0, move || composer.mode.set(PermissionMode::Ask)),
        AutoplayStep::new(900.0, move || composer.model_id.set(OPUS_MODEL)),
        AutoplayStep::new(1100.0, move || press.run(PressKey::Mic)),
        AutoplayStep::new(lead, move || composer.start_recording()),
        AutoplayStep::new(2400.0, move || press.run(PressKey::Done)),
        AutoplayStep::new(lead, move || composer.finish_recording()),
        AutoplayStep::new(send_after as f64, move || press.run(PressKey::Send)),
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
pub fn Prompt02() -> impl IntoView {
    let composer = Composer::new();
    let (pressed, press) = use_press::<PressKey>();
    let steps = demo_steps(composer, press);
    let options = AutoplayOptions::new()
        .loop_after(2600.0)
        .on_reset(move || composer.reset());
    let autoplay = use_autoplay::<Div>(steps, options);
    use_kept_height(autoplay.node_ref);
    composer.demonstrated.set_value(autoplay.is_autoplaying);
    on_cleanup(move || composer.revoke_previews());
    let is_autoplaying = autoplay.is_autoplaying;
    let message = Signal::derive(move || {
        let announcement = composer.notice.with(announcement_of);
        spoken_unless(is_autoplaying.get(), &announcement).to_string()
    });
    view! {
        <div
            node_ref=autoplay.node_ref
            on:keydown=move |event: ev::KeyboardEvent| composer.handle_escape(&event)
            class="flex w-full max-w-2xl flex-col gap-2"
        >
            <ClockGate is_active=autoplay.is_in_view>
                <ComposerShell composer=composer pressed=pressed />
                <NoticeLine notice=composer.notice />
            </ClockGate>
            <LiveRegion message=message />
        </div>
    }
}
