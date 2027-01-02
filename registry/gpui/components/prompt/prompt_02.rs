use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    ClickEvent, ClipboardEntry, ClipboardItem, DragMoveEvent, ExternalPaths, Image, ImageSource,
    KeyDownEvent, Role,
};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::file_drop::{FileData, FileDrop, FileInput, files_of, use_window_file_drop};
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{
    ArrowUpIcon, CalendarIcon, ChevronDownIcon, CircleAlertIcon, CircleCheckIcon, FileTextIcon,
    FolderIcon, HandIcon, ImageIcon, ListChecksIcon, LoaderIcon, MicIcon, PaperclipIcon,
    PencilIcon, PlugIcon, TableIcon, UploadCloudIcon, XIcon,
};
use ndekoui_gpui::menu::MenuCheckboxItem;
use ndekoui_gpui::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_entrance, use_layout_slide, use_moving_value, use_presence, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::paint::Shapes;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::time::now_ms;
use ndekoui_gpui::{html, page, paint};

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
use crate::components::lib::recipes::control_recipe;
use crate::components::lib::recipes::menu_item;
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

use super::parts::clock::ClockSince;
use super::parts::lab_tile::LabTile;
use super::parts::labs::{LabId, MODELS, ModelOption, model_of};
use super::parts::use_autosize::is_send_key;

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

fn mode_phrase_of(mode: PermissionMode) -> &'static str {
    match mode {
        PermissionMode::Ask => "it asks before each edit",
        PermissionMode::Accept => "it edits files as it goes",
        PermissionMode::Plan => "it only writes a plan",
    }
}

fn mode_icon_of(mode: PermissionMode, look: Look) -> AnyElement {
    match mode {
        PermissionMode::Ask => HandIcon::new().look(look).into_any_element(),
        PermissionMode::Accept => PencilIcon::new().look(look).into_any_element(),
        PermissionMode::Plan => ListChecksIcon::new().look(look).into_any_element(),
    }
}

fn mode_labels() -> Vec<String> {
    let labels = MODES.into_iter().map(mode_label_of);
    labels.map(String::from).collect()
}

const FAMILY_LAB: LabId = LabId::Anthropic;

fn family_models() -> Vec<ModelOption> {
    let models = MODELS.into_iter();
    models.filter(|model| model.lab == FAMILY_LAB).collect()
}

fn family_labels() -> Vec<String> {
    let models = family_models();
    let names = models.into_iter().map(|model| model.name);
    names.map(String::from).collect()
}

fn family_id_of(value: &str) -> Option<&'static str> {
    let models = family_models();
    let found = models.into_iter().find(|model| model.id == value)?;
    Some(found.id)
}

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

fn app_icon_of(id: AppId) -> AnyElement {
    match id {
        AppId::Calendar => CalendarIcon::new().into_any_element(),
        AppId::Drive => FolderIcon::new().into_any_element(),
        AppId::Tracker => TableIcon::new().into_any_element(),
    }
}

fn switch_track_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.15))
        .flex()
        .h_4()
        .w_7()
        .flex_shrink_0()
        .items_center()
        .rounded_full()
        .p_0p5()
        .transition(Moves::COLORS, 200, Curve::Default)
        .group_data("app", "checked", |look| look.bg(theme().primary))
        .dark(|look| look.bg(theme().foreground.opacity(0.2)))
}

fn switch_thumb_look() -> Look {
    Look::new()
        .block()
        .size_3()
        .rounded_full()
        .bg(white())
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.2)).blur_radius(px(2.0))])
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .group_data("app", "checked", |look| look.translate_x(rems(0.75)))
}

fn quiet_trigger_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .gap_1p5()
        .px_2()
        .hover(|look| look.text_color(theme().foreground))
}

fn folder_trigger_look() -> Look {
    Look::new().max_w_full().gap_1p5().px_2p5()
}

fn with_app(apps: &[AppId], id: AppId, is_on: bool) -> Vec<AppId> {
    let others = apps.iter().copied().filter(|app| *app != id);
    let mut next: Vec<AppId> = others.collect();
    if is_on {
        next.push(id);
    }
    next
}

fn toggle_app(apps: Signal<Vec<AppId>>, id: AppId, is_on: bool) {
    let current = apps.peek().clone();
    let next = with_app(&current, id, is_on);
    apps.set(next);
}

fn apps_label_of(count: usize) -> String {
    let apps = count_of(count, "app", None);
    format!("Connected apps, {apps} on")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AttachmentKind {
    Image,
    File,
}

#[derive(Clone, Debug, PartialEq)]
struct Attachment {
    id: String,
    name: String,
    size: u64,
    kind: AttachmentKind,
    is_uploading: bool,
    preview: Option<Preview>,
}

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * 1024.0;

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

const CHECK_HOLD_MS: u64 = 900;

const RING_RADIUS: &str = "7";

const RING_CHECK: &str = "M5.7 9.2 8 11.4 12.4 6.6";

const RING_START: f64 = 0.04;

const CHECK_START: f64 = 0.0;

const RING_DRAW: Transition = Transition::tween(1.1, CubicBezier::new(0.4, 0.0, 0.2, 1.0));

const CHECK_DRAW: Transition = Transition::tween(0.24, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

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

#[track_caller]
fn use_upload_phase(window: &mut Window, cx: &mut App, is_uploading: bool) -> UploadPhase {
    let track = use_hook(window, cx, || {
        CopyValue::new(UploadTrack {
            was_uploading: is_uploading,
            finished: 0,
        })
    });
    let settled = use_signal(window, cx, || 0_u32);
    let timeouts = use_timeouts(window, cx);
    let last = *track.peek();
    let next = next_track_of(last, is_uploading);
    let has_finished = next.finished > last.finished;
    if has_finished {
        let finished = next.finished;
        timeouts.schedule(move || settled.set(finished), CHECK_HOLD_MS);
    }
    if next != last {
        track.set(next);
    }
    let is_confirming = next.finished > settled();
    upload_phase_of(is_uploading, is_confirming)
}

/// The dashes of a stroke that draws itself from `start`, once it is on screen.
#[track_caller]
fn use_drawn_dashes(
    window: &mut Window,
    cx: &mut App,
    start: f64,
    transition: &Transition,
) -> String {
    let should_reduce_motion = use_prefers_reduced_motion(window, cx);
    let has_entered = use_entrance(window, cx);
    let is_drawn = should_reduce_motion() || has_entered();
    let mut target = start;
    if is_drawn {
        target = 1.0;
    }
    let share = use_moving_value(window, cx, target, transition, 0.0);
    format!("{share} 1")
}

fn glyph_key_of(shows_ring: bool) -> &'static str {
    if shows_ring {
        return "ring";
    }
    "file"
}

/// The picture of a file of the machine, or one that was pasted.
#[derive(Clone, Debug, PartialEq)]
enum Preview {
    File(PathBuf),
    Pasted(Arc<Image>),
}

impl Preview {
    fn source(self) -> ImageSource {
        match self {
            Self::File(path) => ImageSource::from(path),
            Self::Pasted(image) => ImageSource::from(image),
        }
    }
}

fn thumbnail_of(preview: Preview) -> impl IntoElement {
    let look = Look::new()
        .absolute()
        .inset_0()
        .size_full()
        .object_fit(ObjectFit::Cover);
    img(preview.source()).look(look)
}

fn upload_word_of(attachment: &Attachment) -> String {
    if attachment.is_uploading {
        return "Uploading".to_string();
    }
    format_bytes(attachment.size)
}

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

fn thumbnail_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .ring(theme().hairline, theme().border)
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .relative()
        .rounded(theme().radius_lg)
}

fn ring_layer_look() -> Look {
    Look::new()
        .bg(theme().card.opacity(0.7))
        .text_color(theme().primary)
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme().radius_lg)
}

fn file_tile_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .h_11()
        .max_w_56()
        .items_center()
        .gap_2()
        .rounded(theme().radius_lg)
        .pl_1p5()
        .pr_1()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

fn shell_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().foreground.opacity(0.12))
        .relative()
        .flex()
        .flex_col()
        .rounded(theme().radius_xl)
        .p_2()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 150, Curve::Default)
        .focus_within(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .dark(|look| look.ring_color(theme().foreground.opacity(0.15)))
}

fn field_look() -> Look {
    Look::new()
        .max_h_auto()
        .min_h_10()
        .border_0()
        .bg(transparent_black())
        .px_2()
        .py_1p5()
        .shadow_none()
        .ring_width(px(0.0))
        .focus_visible(|look| look.ring_width(px(0.0)))
        .dark(|look| look.bg(transparent_black()))
}

fn footer_look() -> Look {
    Look::new()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_1()
        .transition(Moves::OPACITY, 150, Curve::Default)
}

fn drop_layer_look() -> Look {
    Look::new()
        .bg(theme().card.opacity(0.9))
        .hairline_border()
        .border_color(theme().primary.opacity(0.5))
        .pointer_events_none()
        .absolute()
        .inset_1()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(theme().radius_xl + px(-4.0))
        .border_dashed()
}

fn notice_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .items_start()
        .gap_2()
        .px_1()
        .pt_1()
        .text_size(px(13.0))
        .line_height(rems(1.25))
}

const PLACEHOLDER: &str = "Ask to plan, edit or explain. Paste or drop files";

const FIELD: &str = "[data-composer-field]";

const MIC_BUTTON: &str = "[data-composer-dictate]";

const DONE_BUTTON: &str = "[data-composer-done]";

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

fn notice_icon_of(tone: NoticeTone) -> AnyElement {
    match tone {
        NoticeTone::Working => LoaderIcon::new()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .size_4()
                    .animate(Animation::Spin),
            )
            .into_any_element(),
        NoticeTone::Done => CircleCheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        NoticeTone::Stopped => div()
            .look(Look::new().flex().size_4().items_center().justify_center())
            .child(
                div().look(
                    Look::new()
                        .bg(theme().muted_foreground)
                        .size_2()
                        .rounded(px(2.0)),
                ),
            )
            .into_any_element(),
        NoticeTone::Refusal => CircleAlertIcon::new()
            .look(Look::new().text_color(theme().warning_foreground).size_4())
            .into_any_element(),
    }
}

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
            preview: None,
        },
        Attachment {
            id: "seed-roadmap".to_string(),
            name: "atlas-roadmap.md".to_string(),
            size: 12_400,
            kind: AttachmentKind::File,
            is_uploading: false,
            preview: None,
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

#[derive(Clone)]
struct Incoming {
    name: String,
    size: u64,
    kind: AttachmentKind,
    preview: Option<Preview>,
}

fn demo_file() -> Incoming {
    Incoming {
        name: "q3-invoices.csv".to_string(),
        size: 86_400,
        kind: AttachmentKind::File,
        preview: None,
    }
}

fn incoming_of(file: FileData) -> Incoming {
    let is_image = file.media_type().starts_with("image/");
    let mut incoming = Incoming {
        name: file.name(),
        size: file.size(),
        kind: AttachmentKind::File,
        preview: None,
    };
    if is_image {
        incoming.kind = AttachmentKind::Image;
        incoming.preview = Some(Preview::File(file.path().to_path_buf()));
    }
    incoming
}

fn pasted_image_of(image: &Image) -> Incoming {
    Incoming {
        name: "image.png".to_string(),
        size: image.bytes.len() as u64,
        kind: AttachmentKind::Image,
        preview: Some(Preview::Pasted(Arc::new(image.clone()))),
    }
}

/// The files and the images of what is pasted.
fn pasted_of(item: &ClipboardItem) -> Vec<Incoming> {
    let mut pasted = Vec::new();
    for entry in item.entries() {
        match entry {
            ClipboardEntry::Image(image) => pasted.push(pasted_image_of(image)),
            ClipboardEntry::ExternalPaths(paths) => {
                let files = files_of(paths.paths());
                pasted.extend(files.into_iter().map(incoming_of));
            }
            ClipboardEntry::String(_) => {}
        }
    }
    pasted
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PressKey {
    Attach,
    Mic,
    Done,
    Send,
}

fn footer_look_of(is_recording: bool) -> Look {
    if is_recording {
        return Look::new().opacity(0.0);
    }
    Look::new().opacity(1.0)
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

fn send_glyph_of(is_answering: bool) -> AnyElement {
    if is_answering {
        return div()
            .look(
                Look::new()
                    .size_2p5()
                    .rounded(px(2.0))
                    .using(|look, vars| look.bg(vars.current())),
            )
            .data("aria-hidden", true)
            .into_any_element();
    }
    ArrowUpIcon::new().into_any_element()
}

fn attachment_space_of(has_attachments: bool) -> Look {
    if has_attachments {
        return Look::new().px_1().pt_1p5().pb_2();
    }
    Look::new()
}

fn is_any_uploading(attachments: &[Attachment]) -> bool {
    attachments.iter().any(|item| item.is_uploading)
}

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

fn drop_limits_of() -> String {
    let files = count_of(MAX_FILES, "file", None);
    let limit = format_bytes(MAX_BYTES);
    format!("Up to {files}, {limit} each")
}

fn trigger_look_of(variant: ButtonVariant, caller_looks: Look) -> Look {
    let button = button_variants(variant, ButtonSize::Sm);
    cn([button, caller_looks])
}

fn blink_look_of(is_blinking: bool) -> Look {
    if is_blinking {
        return Look::new().animate(Animation::Pulse);
    }
    Look::new()
}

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
    is_demonstrated: CopyValue<bool>,
    picker: FileDrop,
}

#[track_caller]
fn use_composer(window: &mut Window, cx: &mut App) -> Composer {
    Composer {
        draft: use_signal(window, cx, || SEED_DRAFT.to_string()),
        attachments: use_signal(window, cx, seed_attachments),
        mode: use_signal(window, cx, || PermissionMode::Ask),
        model_id: use_signal(window, cx, || SEED_MODEL),
        apps: use_signal(window, cx, || vec![AppId::Calendar, AppId::Tracker]),
        folder: use_signal(window, cx, || FOLDERS[0]),
        phase: use_signal(window, cx, || Phase::Idle),
        recording_since: use_signal(window, cx, || 0.0),
        notice: use_signal(window, cx, || Some(seed_notice())),
        is_dragging_files: use_signal(window, cx, || false),
        timeouts: use_timeouts(window, cx),
        id_counter: use_hook(window, cx, || CopyValue::new(0)),
        sent_draft: use_hook(window, cx, || CopyValue::new(String::new())),
        is_demonstrated: use_hook(window, cx, || CopyValue::new(false)),
        picker: use_window_file_drop(window, cx, true),
    }
}

impl Composer {
    fn focus_in(self, selector: &str) {
        page::focus_on(selector);
    }

    fn caret_to_end(self) {
        page::caret_at_end_on(FIELD);
    }

    fn is_busy(self) -> bool {
        *self.phase.peek() != Phase::Idle
    }

    fn can_send(self) -> bool {
        let draft = self.draft.peek();
        let attachments = self.attachments.peek();
        can_send_of(&draft, &attachments)
    }

    fn next_id(self) -> String {
        let number = *self.id_counter.peek() + 1;
        self.id_counter.set(number);
        format!("file-{number}")
    }

    fn finish_upload(self, id: &str) {
        self.attachments.with_mut(|current| {
            for item in current.iter_mut() {
                if item.id == id {
                    item.is_uploading = false;
                }
            }
        });
    }

    fn attach(self, incoming: Vec<Incoming>) {
        let count = self.attachments.peek().len();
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
            let id = self.next_id();
            accepted.push(Attachment {
                id,
                name: item.name,
                size: item.size,
                kind: item.kind,
                is_uploading: true,
                preview: item.preview,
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

    fn remove_attachment(self, id: &str) {
        self.attachments
            .with_mut(|current| current.retain(|item| item.id != id));
        self.notice.set(None);
    }

    fn open_picker(self) {
        self.picker.open_picker();
    }

    fn add_picked(self, files: Vec<FileData>) {
        let incoming = files.into_iter().map(incoming_of);
        self.attach(incoming.collect());
    }

    /// Answers whether the paste held files: the field takes the text itself.
    fn paste(self) -> bool {
        let pasted = page::clipboard().map(|item| pasted_of(&item));
        let pasted = pasted.unwrap_or_default();
        let has_files = !pasted.is_empty();
        if has_files {
            self.attach(pasted);
        }
        has_files
    }

    fn hear_pastes(self) -> Script {
        Script::run(move |shell| async move {
            let _keys = page::page_keys(move |pressed| {
                let is_paste = pressed.has_command() && pressed.is_letter("v");
                let is_here = is_paste && page::has_focus_inside(FIELD);
                is_here && self.paste()
            });
            let _ = shell.recv::<bool>().await;
        })
    }

    fn follow_drag(self, event: &DragMoveEvent<ExternalPaths>) {
        let is_over = event.bounds.contains(&event.event.position);
        let is_known = *self.is_dragging_files.peek() == is_over;
        if !is_known {
            self.is_dragging_files.set(is_over);
        }
    }

    fn take_drop(self, dropped: &ExternalPaths) {
        self.is_dragging_files.set(false);
        if !self.is_busy() {
            self.add_picked(files_of(dropped.paths()));
        }
    }

    fn start_recording(self) {
        self.notice.set(None);
        self.recording_since.set(now_ms());
        self.phase.set(Phase::Recording);
        let is_demonstrated = *self.is_demonstrated.peek();
        if is_demonstrated {
            return;
        }
        self.focus_in(DONE_BUTTON);
    }

    fn cancel_recording(self) {
        self.phase.set(Phase::Idle);
        self.focus_in(MIC_BUTTON);
    }

    fn finish_recording(self) {
        self.phase.set(Phase::Idle);
        let words = words_of(TRANSCRIPT);
        let word_count = words.len() as u64;
        let draft = self.draft;
        for (index, word) in words.into_iter().enumerate() {
            let position = index as u64 + 1;
            let delay = position * WORD_GAP_MS;
            let append = {
                let draft = draft.clone();
                move || {
                    let current = draft.peek().clone();
                    let next = append_word(&current, &word);
                    draft.set(next);
                }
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

    fn send(self) {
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
        let answer = move || self.finish_answer(model.name);
        self.timeouts.schedule(answer, ANSWER_MS);
    }

    fn finish_answer(self, model_name: &str) {
        self.phase.set(Phase::Idle);
        self.draft.set(String::new());
        self.attachments.set(Vec::new());
        let answered = format!("{model_name} answered");
        self.notice.set(Some(notice_of(NoticeTone::Done, answered)));
    }

    fn stop(self) {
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

    fn handle_field_keys(self, event: &KeyDownEvent) {
        if !is_send_key(event) {
            return;
        }
        prevent_default();
        self.send();
    }

    fn handle_escape(self, event: &KeyDownEvent) {
        if html::key_of(&event) != WebKey::Escape {
            return;
        }
        let phase = *self.phase.peek();
        if phase == Phase::Recording {
            prevent_default();
            self.cancel_recording();
            return;
        }
        if phase == Phase::Answering {
            prevent_default();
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
}

struct PermissionModeMenu {
    key: Key,
    mode: Signal<PermissionMode>,
    disabled: bool,
}

component!(PermissionModeMenu);

impl PermissionModeMenu {
    #[track_caller]
    pub fn new(mode: Signal<PermissionMode>) -> Self {
        Self {
            key: Key::here(),
            mode,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for PermissionModeMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mode, disabled, .. } = self;

        let current = mode();
        let label = mode_label_of(current);
        let aria_label = format!("Permission mode: {label}");
        let trigger_look = trigger_look_of(ButtonVariant::Ghost, quiet_trigger_look());
        let change = move |next: String| {
            if let Some(next) = mode_of_key(&next) {
                mode.set(next);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .disabled(disabled)
                    .aria_label(aria_label)
                    .child(Swap::new().swap_key(mode_key_of(current)).content({
                        let current = current.clone();
                        move || mode_icon_of(current, Look::new().size_3p5())
                    }))
                    .child(WordRoll::new().text(label).labels(mode_labels()))
                    .child(ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_64())
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(
                                DropdownMenuGroupLabel::new()
                                    .child("Before the agent changes files"),
                            )
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(mode_key_of(current))
                                    .on_value_change(change)
                                    .children(MODES.into_iter().map(|item_mode| {
                                        DropdownMenuRadioItem::new()
                                            .key(mode_key_of(item_mode))
                                            .look(Look::new().h_auto().items_start().py_1p5())
                                            .value(mode_key_of(item_mode))
                                            .close_on_click(true)
                                            .child(mode_icon_of(item_mode, Look::new().mt_0p5()))
                                            .child(
                                                div()
                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                    .child(div().child(mode_label_of(item_mode)))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(mode_hint_of(item_mode)),
                                                    ),
                                            )
                                    })),
                            ),
                    ),
            )
    }
}

struct ModelMenu {
    key: Key,
    model_id: Signal<&'static str>,
    disabled: bool,
}

component!(ModelMenu);

impl ModelMenu {
    #[track_caller]
    pub fn new(model_id: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            model_id,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ModelMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            model_id, disabled, ..
        } = self;

        let model = model_of(model_id());
        let aria_label = format!("Model: {}", model.name);
        let trigger_look = trigger_look_of(ButtonVariant::Ghost, quiet_trigger_look());
        let change = move |next: String| {
            if let Some(id) = family_id_of(&next) {
                model_id.set(id);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .disabled(disabled)
                    .aria_label(aria_label)
                    .child(LabTile::new(model.lab).size(BrandTileSize::Sm))
                    .child(WordRoll::new().text(model.name).labels(family_labels()))
                    .child(ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_64())
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Model"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(model.id)
                                    .on_value_change(change)
                                    .children(family_models().into_iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option.id)
                                            .look(Look::new().h_auto().items_start().py_1p5())
                                            .value(option.id)
                                            .close_on_click(true)
                                            .child(
                                                LabTile::new(option.lab)
                                                    .look(Look::new().mt_0p5())
                                                    .size(BrandTileSize::Sm),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().flex().min_w_0().flex_col())
                                                    .child(div().child(option.name))
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .text_xs()
                                                                    .line_height(rems(1.0)),
                                                            )
                                                            .child(option.hint),
                                                    ),
                                            )
                                    })),
                            ),
                    ),
            )
    }
}

struct ConnectedAppsMenu {
    key: Key,
    apps: Signal<Vec<AppId>>,
    disabled: bool,
}

component!(ConnectedAppsMenu);

impl ConnectedAppsMenu {
    #[track_caller]
    pub fn new(apps: Signal<Vec<AppId>>) -> Self {
        Self {
            key: Key::here(),
            apps,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for ConnectedAppsMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { apps, disabled, .. } = self;

        let current = apps();
        let count = current.len();
        let aria_label = apps_label_of(count);
        let trigger_look = trigger_look_of(ButtonVariant::Ghost, quiet_trigger_look());
        let item_look = cn([menu_item(), Look::new().group("app").h_auto().py_1p5()]);
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .disabled(disabled)
                    .aria_label(aria_label)
                    .child(PlugIcon::new().look(Look::new().size_3p5()))
                    .child(MotionNumber::new().value(count as f64))
                    .child(ChevronDownIcon::new().look(Look::new().size_3p5().opacity(0.6))),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w_64())
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Connected apps"))
                            .children(APPS.into_iter().map(|app| {
                                MenuCheckboxItem::new()
                                    .key(app.name)
                                    .look(item_look.clone())
                                    .checked(current.contains(&app.id))
                                    .on_checked_change({
                                        let app = app.clone();
                                        let apps = apps.clone();
                                        move |checked: bool| toggle_app(apps, app.id, checked)
                                    })
                                    .child(app_icon_of(app.id))
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                            .child(div().child(app.name))
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(app.hint),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(switch_track_look())
                                            .data("aria-hidden", true)
                                            .child(div().look(switch_thumb_look())),
                                    )
                            })),
                    ),
            )
    }
}

struct FolderMenu {
    key: Key,
    folder: Signal<&'static str>,
    disabled: bool,
}

component!(FolderMenu);

impl FolderMenu {
    #[track_caller]
    pub fn new(folder: Signal<&'static str>) -> Self {
        Self {
            key: Key::here(),
            folder,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for FolderMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            folder, disabled, ..
        } = self;

        let current = folder();
        let aria_label = format!("Working folder: {current}");
        let trigger_look = trigger_look_of(ButtonVariant::Outline, folder_trigger_look());
        let change = move |next: String| {
            if let Some(found) = folder_of(&next) {
                folder.set(found);
            }
        };
        DropdownMenu::new()
            .child(
                DropdownMenuTrigger::new()
                    .look(trigger_look)
                    .disabled(disabled)
                    .aria_label(aria_label)
                    .child(
                        FolderIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_3p5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_size(px(11.0)),
                            )
                            .child(Swap::new().swap_key(current).content(move || current)),
                    ),
            )
            .child(
                DropdownMenuContent::new()
                    .look(Look::new().w(rems(15.0)))
                    .side(Side::Top)
                    .child(
                        DropdownMenuGroup::new()
                            .child(DropdownMenuGroupLabel::new().child("Working folder"))
                            .child(
                                DropdownMenuRadioGroup::new()
                                    .value(current)
                                    .on_value_change(change)
                                    .children(FOLDERS.into_iter().map(|option| {
                                        DropdownMenuRadioItem::new()
                                            .key(option)
                                            .value(option)
                                            .close_on_click(true)
                                            .child(FolderIcon::new())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .font_family(MONO)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(option),
                                            )
                                    })),
                            ),
                    ),
            )
    }
}

fn ring_check(window: &mut Window, cx: &mut App) -> Shapes {
    let dashes = use_drawn_dashes(window, cx, CHECK_START, &CHECK_DRAW);
    Shapes::new().shape(
        paint::path(RING_CHECK)
            .look(cn([
                Look::new().stroke_offset(0.0),
                Look::new().stroke_width(px(1.75)),
                Look::new().using(|look, vars| look.stroke(vars.current())),
            ]))
            .attribute("fill", "none")
            .attribute("stroke-linecap", "round")
            .attribute("stroke-linejoin", "round")
            .attribute("pathLength", "1")
            .attribute("stroke-dasharray", dashes),
    )
}

struct UploadRing {
    key: Key,
    is_done: bool,
}

component!(UploadRing);

impl UploadRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_done: false,
        }
    }

    pub fn is_done(mut self, is_done: bool) -> Self {
        self.is_done = is_done;
        self
    }
}

impl RenderOnce for UploadRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { is_done, .. } = self;

        let dashes = use_drawn_dashes(window, cx, RING_START, &RING_DRAW);
        paint::vector(18.0, 18.0)
            .look(Look::new().size(px(18.0)))
            .data("aria-hidden", true)
            .shape(
                paint::circle(9.0, 9.0, paint::number(RING_RADIUS))
                    .look(cn([
                        Look::new().stroke_width(px(2.0)),
                        Look::new()
                            .using(|look, vars| look.stroke(vars.current()))
                            .opacity(0.25),
                    ]))
                    .attribute("transform", "rotate(-90 9 9)")
                    .attribute("fill", "none"),
            )
            .shape(
                paint::circle(9.0, 9.0, paint::number(RING_RADIUS))
                    .look(cn([
                        Look::new().stroke_offset(0.0),
                        Look::new().stroke_width(px(2.0)),
                        Look::new().using(|look, vars| look.stroke(vars.current())),
                    ]))
                    .attribute("transform", "rotate(-90 9 9)")
                    .attribute("fill", "none")
                    .attribute("stroke-linecap", "round")
                    .attribute("pathLength", "1")
                    .attribute("stroke-dasharray", dashes),
            )
            .when(is_done, |drawing| drawing.shapes(ring_check(window, cx)))
    }
}

fn file_glyph_of(shows_ring: bool, is_confirmed: bool) -> AnyElement {
    if shows_ring {
        return UploadRing::new().is_done(is_confirmed).into_any_element();
    }
    FileTextIcon::new()
        .look(Look::new().size_3p5())
        .into_any_element()
}

struct AttachmentTile {
    key: Key,
    attachment: Attachment,
    disabled: bool,
    on_remove: EventHandler<String>,
}

component!(AttachmentTile);

impl AttachmentTile {
    #[track_caller]
    pub fn new(attachment: Attachment) -> Self {
        Self {
            key: Key::here(),
            attachment,
            disabled: false,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AttachmentTile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            disabled,
            on_remove,
            ..
        } = self;

        let phase = use_upload_phase(window, cx, attachment.is_uploading);
        let shows_ring = phase != UploadPhase::Settled;
        let is_confirmed = phase == UploadPhase::Confirming;
        let ring = use_presence(window, cx, shows_ring, RING_LAYER_MOTION);
        let detail = upload_word_of(&attachment);
        let remove_label = format!("Remove {}", attachment.name);
        let id = attachment.id.clone();
        let remove = move |_: ClickEvent| on_remove.call(id.clone());
        let is_image = attachment.kind == AttachmentKind::Image;
        if is_image {
            let image_label = format!("{}, {detail}", attachment.name);
            let has_preview = attachment.preview.is_some();
            let thumbnail = attachment.preview.clone().map(thumbnail_of);
            return div()
                .look(Look::new().group("tile").relative().size_11())
                .child(
                    div()
                        .look(thumbnail_look())
                        .role(Role::Image)
                        .aria_label(image_label)
                        .children(thumbnail)
                        .when(!has_preview, |parent| {
                            parent.child(
                                ImageIcon::new().look(
                                    Look::new().text_color(theme().muted_foreground).size_4(),
                                ),
                            )
                        })
                        .when(ring.is_mounted(), |parent| {
                            parent.child(
                                div()
                                    .look(cn([ring_layer_look(), ring.look()]))
                                    .child(UploadRing::new().is_done(is_confirmed))
                                    .carried(ring),
                            )
                        }),
                )
                .child(
                    Button::new()
                        .look(
                            Look::new()
                                .absolute()
                                .right_neg_1p5()
                                .top_neg_1p5()
                                .size_5(),
                        )
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::IconSm)
                        .aria_label(remove_label)
                        .disabled(disabled)
                        .on_click(remove)
                        .child(XIcon::new().look(Look::new().size_3())),
                )
                .into_any_element();
        }
        div()
            .look(file_tile_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().primary)
                            .bg(theme().primary.opacity(0.1))
                            .flex()
                            .size_7()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_md),
                    )
                    .data("aria-hidden", true)
                    .child(
                        Swap::new()
                            .swap_key(glyph_key_of(shows_ring))
                            .content(move || file_glyph_of(shows_ring, is_confirmed)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(attachment.name.clone()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(
                                Swap::new()
                                    .swap_key(detail.clone())
                                    .content(move || detail.clone()),
                            ),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(remove_label)
                    .disabled(disabled)
                    .on_click(remove)
                    .child(XIcon::new().look(Look::new().size_3p5())),
            )
            .into_any_element()
    }
}

struct AttachmentRow {
    key: Key,
    attachment: Attachment,
    presence: PresenceRow,
    disabled: bool,
    on_remove: EventHandler<String>,
}

component!(AttachmentRow);

impl AttachmentRow {
    #[track_caller]
    pub fn new(attachment: Attachment, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            attachment,
            presence,
            disabled: false,
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(String) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for AttachmentRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            attachment,
            presence,
            disabled,
            on_remove,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = tile_motion_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(presence.look())
            .child(
                AttachmentTile::new(attachment)
                    .disabled(disabled)
                    .on_remove(move |event| on_remove.call(event)),
            )
            .carried(presence)
    }
}

struct AttachmentList {
    key: Key,
}

component!(AttachmentList);

impl AttachmentList {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AttachmentList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let composer = use_context::<Composer>(window, cx);
        let attachments = (composer.attachments)();
        let is_busy = (composer.phase)() != Phase::Idle;
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let slide = use_layout_slide(window, cx);
        let glide = spring_of(reduce);
        let order = ids_of(&attachments);
        slide.follow(&order, &glide, reduce);
        let list = use_presence_list(
            window,
            cx,
            &attachments,
            |item: &Attachment| item.id.clone(),
            PresenceMode::PopLayout,
        );
        let rows = list.rows();
        let has_attachments = !attachments.is_empty();
        let list_looks = cn([
            Look::new().flex().flex_wrap().gap_2(),
            attachment_space_of(has_attachments),
        ]);
        let remove = move |id: String| composer.remove_attachment(&id);
        div()
            .look(list_looks)
            .role(Role::List)
            .aria_label("Attachments")
            .children(rows.into_iter().map(|row| {
                AttachmentRow::new(row.item, row.presence)
                    .key(row.key.clone())
                    .disabled(is_busy)
                    .on_remove(remove)
            }))
    }
}

struct RecordingDot {
    key: Key,
    is_blinking: bool,
}

component!(RecordingDot);

impl RecordingDot {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_blinking: false,
        }
    }

    pub fn is_blinking(mut self, is_blinking: bool) -> Self {
        self.is_blinking = is_blinking;
        self
    }
}

impl RenderOnce for RecordingDot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_blinking, .. } = self;

        let blink = blink_look_of(is_blinking);
        let looks = cn([
            Look::new()
                .bg(theme().destructive)
                .size_2()
                .flex_shrink_0()
                .rounded_full(),
            blink,
        ]);
        div().look(looks).data("aria-hidden", true)
    }
}

struct RecordingStrip {
    key: Key,
    is_done_pressed: bool,
}

component!(RecordingStrip);

impl RecordingStrip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_done_pressed: false,
        }
    }

    pub fn is_done_pressed(mut self, is_done_pressed: bool) -> Self {
        self.is_done_pressed = is_done_pressed;
        self
    }
}

impl RenderOnce for RecordingStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_done_pressed, ..
        } = self;

        let composer = use_context::<Composer>(window, cx);
        let gate = try_use_context::<ClockGateContext>(window, cx);
        let is_on_screen = match gate {
            Some(ClockGateContext(is_open)) => is_open(),
            None => true,
        };
        let started_at = (composer.recording_since)();
        let done_looks = pressed_solid_of(is_done_pressed);
        div()
            .look(Look::new().flex().h_8().items_center().gap_2p5().pl_2())
            .child(RecordingDot::new().is_blinking(is_on_screen))
            .child(
                LevelBars::new()
                    .look(
                        Look::new()
                            .min_w_0()
                            .flex_1()
                            .justify_end()
                            .overflow_hidden(),
                    )
                    .is_active(is_on_screen)
                    .count(28)
                    .seed(0.6),
            )
            .child(
                ClockSince::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .w_9()
                            .flex_shrink_0()
                            .text_right()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .started_at(started_at)
                    .is_running(true),
            )
            .child(
                Button::new()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_click({
                        let composer = composer.clone();
                        move |_| composer.cancel_recording()
                    })
                    .child("Cancel"),
            )
            .child(
                Button::new()
                    .look(done_looks)
                    .data("composer-done", true)
                    .size(ButtonSize::Sm)
                    .on_click(move |_| composer.finish_recording())
                    .child("Done"),
            )
    }
}

struct FooterBar {
    key: Key,
    pressed: Option<PressKey>,
}

component!(FooterBar);

impl FooterBar {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
        }
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for FooterBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { pressed, .. } = self;

        let composer = use_context::<Composer>(window, cx);
        let phase = (composer.phase)();
        let is_recording = phase == Phase::Recording;
        let is_answering = phase == Phase::Answering;
        let is_busy = phase != Phase::Idle;
        let draft = (composer.draft)();
        let attachments = (composer.attachments)();
        let can_send = can_send_of(&draft, &attachments);
        let is_key_enabled = is_answering || can_send;
        let footer_looks = cn([footer_look(), footer_look_of(is_recording)]);
        let is_attach_pressed = pressed == Some(PressKey::Attach);
        let attach_looks = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_attach_pressed),
        ]);
        let is_mic_pressed = pressed == Some(PressKey::Mic);
        let mic_looks = cn([
            Look::new().text_color(theme().muted_foreground),
            pressed_quiet_of(is_mic_pressed),
        ]);
        let is_send_pressed = pressed == Some(PressKey::Send);
        let send_looks = pressed_solid_of(is_send_pressed);
        let send_label = send_key_label_of(is_answering);
        let answering_key = is_answering.to_string();
        html::tag()
            .look(footer_looks)
            .inert(is_recording)
            .child(
                Button::new()
                    .look(attach_looks)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Attach files")
                    .disabled(is_busy)
                    .on_click({
                        let composer = composer.clone();
                        move |_| composer.open_picker()
                    })
                    .child(PaperclipIcon::new()),
            )
            .child(PermissionModeMenu::new(composer.mode).disabled(is_busy))
            .child(ModelMenu::new(composer.model_id).disabled(is_busy))
            .child(ConnectedAppsMenu::new(composer.apps).disabled(is_busy))
            .child(FolderMenu::new(composer.folder).disabled(is_busy))
            .child(
                div()
                    .look(Look::new().ml_auto().flex().items_center().gap_1())
                    .child(
                        Button::new()
                            .look(mic_looks)
                            .data("composer-dictate", true)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Icon)
                            .aria_label("Dictate")
                            .disabled(is_busy)
                            .on_click({
                                let composer = composer.clone();
                                move |_| composer.start_recording()
                            })
                            .child(MicIcon::new()),
                    )
                    .child(
                        Button::new()
                            .look(send_looks)
                            .size(ButtonSize::Icon)
                            .aria_label(send_label)
                            .disabled(!is_key_enabled)
                            .focusable_when_disabled(true)
                            .on_click(move |_| composer.press_send_key())
                            .child(
                                Swap::new()
                                    .swap_key(answering_key)
                                    .content(move || send_glyph_of(is_answering)),
                            ),
                    ),
            )
    }
}

struct ComposerShell {
    key: Key,
    pressed: Option<PressKey>,
}

component!(ComposerShell);

impl ComposerShell {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            pressed: None,
        }
    }

    pub fn pressed(mut self, pressed: PressKey) -> Self {
        self.pressed = Some(pressed);
        self
    }
}

impl RenderOnce for ComposerShell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { pressed, .. } = self;

        let composer = use_context::<Composer>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let is_recording = (composer.phase)() == Phase::Recording;
        let is_dragging_files = (composer.is_dragging_files)() && cx.has_active_drag();
        let draft = (composer.draft)();
        let strip = use_presence(window, cx, is_recording, rise_presence_of(reduce));
        let drop_layer = use_presence(window, cx, is_dragging_files, DROP_MOTION);
        let is_done_pressed = pressed == Some(PressKey::Done);
        let draft_signal = composer.draft;
        let pastes = use_hook(window, cx, || CopyValue::new(None::<Script>));
        use_effect(window, cx, move || {
            pastes.set(Some(composer.hear_pastes()));
        });
        div()
            .look(shell_look())
            .on_drag_move(move |event: &DragMoveEvent<ExternalPaths>, _, _| {
                composer.follow_drag(event);
            })
            .on_drop(move |dropped: &ExternalPaths, _, _| composer.take_drop(dropped))
            .child(
                AnimatedSize::new()
                    .child(AttachmentList::new())
                    .child(
                        html::textarea()
                            .look(cn([control_recipe(), field_look()]))
                            .value(draft)
                            .on_input(move |event: FormEvent| draft_signal.set(event.value()))
                            .rows(1)
                            .aria_label("Prompt")
                            .placeholder(PLACEHOLDER)
                            .readonly(is_recording)
                            .data("composer-field", true)
                            .grows_to(MAX_FIELD_HEIGHT)
                            .on_key_down(move |event: KeyDownEvent| {
                                composer.handle_field_keys(&event)
                            }),
                    )
                    .child(
                        FileInput::new(composer.picker)
                            .multiple(true)
                            .on_change(move |picked| composer.add_picked(picked)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().relative().pt_1())
                    .child(
                        FooterBar::new()
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed)),
                    )
                    .when(strip.is_mounted(), |parent| {
                        parent.child(
                            div()
                                .look(cn([
                                    Look::new().absolute().left_0().right_0().bottom_0(),
                                    strip.look(),
                                ]))
                                .child(RecordingStrip::new().is_done_pressed(is_done_pressed))
                                .carried(strip),
                        )
                    }),
            )
            .when(drop_layer.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([drop_layer_look(), drop_layer.look()]))
                        .child(
                            UploadCloudIcon::new()
                                .look(Look::new().text_color(theme().primary_ink).size_5()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_size(px(13.0))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Drop to attach"),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child(drop_limits_of()),
                        )
                        .carried(drop_layer),
                )
            })
    }
}

struct NoticeRow {
    key: Key,
    notice: Notice,
    presence: PresenceRow,
}

component!(NoticeRow);

impl NoticeRow {
    #[track_caller]
    pub fn new(notice: Notice, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            notice,
            presence,
        }
    }
}

impl RenderOnce for NoticeRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            notice, presence, ..
        } = self;

        let presence = use_row_presence(window, cx, presence, fade_presence());
        div()
            .look(cn([notice_look(), presence.look()]))
            .child(
                div()
                    .look(Look::new().mt_0p5().flex_shrink_0())
                    .child(notice_icon_of(notice.tone)),
            )
            .child(notice.text.clone())
            .carried(presence)
    }
}

struct NoticeLine {
    key: Key,
}

component!(NoticeLine);

impl NoticeLine {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NoticeLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let composer = use_context::<Composer>(window, cx);
        let items = notice_list_of((composer.notice)());
        let list = use_presence_list(window, cx, &items, notice_key_of, PresenceMode::PopLayout);
        let rows = list.rows();
        AnimatedSize::new().children(
            rows.into_iter()
                .map(|row| NoticeRow::new(row.item, row.presence).key(row.key.clone())),
        )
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
    let mode = composer.mode;
    let model_id = composer.model_id;
    vec![
        AutoplayStep::new(1500.0, {
            let press = press.clone();
            move || press.call(PressKey::Attach)
        }),
        AutoplayStep::new(lead, {
            let composer = composer.clone();
            move || composer.attach(vec![demo_file()])
        }),
        AutoplayStep::new(upload_settle as f64, {
            let mode = mode.clone();
            move || mode.set(PermissionMode::Accept)
        }),
        AutoplayStep::new(1300.0, move || mode.set(PermissionMode::Ask)),
        AutoplayStep::new(900.0, move || model_id.set(OPUS_MODEL)),
        AutoplayStep::new(1100.0, {
            let press = press.clone();
            move || press.call(PressKey::Mic)
        }),
        AutoplayStep::new(lead, {
            let composer = composer.clone();
            move || composer.start_recording()
        }),
        AutoplayStep::new(2400.0, {
            let press = press.clone();
            move || press.call(PressKey::Done)
        }),
        AutoplayStep::new(lead, {
            let composer = composer.clone();
            move || composer.finish_recording()
        }),
        AutoplayStep::new(send_after as f64, move || press.call(PressKey::Send)),
        AutoplayStep::new(lead, move || composer.press_send_key()),
        AutoplayStep::new(answer_hold as f64, hold),
    ]
}

pub struct Prompt02 {
    key: Key,
}

component!(Prompt02);
ndekoui_gpui::default_new!(Prompt02);

#[allow(dead_code)]
impl Prompt02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Prompt02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let composer = use_composer(window, cx);

        let (pressed, press) = use_press::<PressKey>(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            demo_steps(composer, press),
            AutoplayOptions::new().loop_after(2600.0).on_reset({
                let composer = composer.clone();
                move || composer.reset()
            }),
        );
        let kept = use_kept_height(window, cx);
        let is_autoplaying = autoplay.is_autoplaying();
        let is_demonstrated = composer.is_demonstrated;
        is_demonstrated.set(is_autoplaying);
        let announcement = announcement_of(&(composer.notice)());
        let message = spoken_unless(is_autoplaying, &announcement).to_string();
        let root = html::tag()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(42.0))
                    .flex_col()
                    .gap_2(),
                Look::new().min_h(kept.min_height()),
            ]))
            .on_key_down({
                let composer = composer.clone();
                move |event: KeyDownEvent| composer.handle_escape(&event)
            })
            .child(
                ClockGate::new()
                    .is_active(autoplay.is_in_view())
                    .child(
                        ComposerShell::new()
                            .when_some(pressed(), |parent, pressed| parent.pressed(pressed)),
                    )
                    .child(NoticeLine::new()),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe());
        provide(composer, root)
    }
}
