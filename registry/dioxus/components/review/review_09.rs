use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, PencilIcon, TriangleAlertIcon};
use ndekoui_dioxus::json::JsonValue;
use ndekoui_dioxus::motion::{
    CubicBezier, EASE_IN_OUT, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::{WordRoll, WordRollWord};
use crate::components::hooks::use_agent_run::RunScriptStep;
use crate::components::hooks::use_demo_run::{DemoRunOptions, use_demo_run};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::{
    CallStatus, RunEvent, RunOutcome, RunSnapshot, RunStatus, ToolCall, ToolCallPatch,
};
use crate::components::lib::motion_presets::{EASE_OUT_STRONG, rise_presence_of, row_presence_of};
use crate::components::lib::words::count_of;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;
use crate::components::ui::json_view::JsonView;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsPanel, TabsTab};

use super::parts::use_container_width::use_container_width;

/// A field read off a document, with how sure the reader is of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtractedField {
    pub id: &'static str,
    pub label: &'static str,
    /// The key the field takes in the saved record.
    pub key: &'static str,
    pub value: &'static str,
    /// From 0 to 1.
    pub confidence: f64,
    /// Why the reader is unsure, shown when the field is checked by a person.
    pub reason: Option<&'static str>,
}

/// How a person checked an unsure field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldCheck {
    Confirmed,
    Edited,
}

/// Where a field stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FieldStatus {
    Reading,
    Sure,
    Unsure,
    Checked(FieldCheck),
}

/// Which tab shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Fields,
    Json,
}

/// A box drawn around a part of the document.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ThreadBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// The line from a field to the part of the document it was read from.
#[derive(Clone, Debug, PartialEq)]
struct Thread {
    field_id: &'static str,
    path: String,
    frame: ThreadBox,
}

/// An element's place, as `getBoundingClientRect` gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// What the bottom of the panel shows: the next unsure field, or Accept.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Review {
        field: ExtractedField,
        position: usize,
    },
    Accept,
}

/// The elements each field and each part of the document took, by id.
type NodeMap = CopyValue<HashMap<&'static str, Rc<MountedData>>>;

const LOW_CONFIDENCE: f64 = 0.8;

const BOX_PAD: f64 = 3.0;

const BEND: f64 = 36.0;

const REGION: &str = "rounded-[3px] transition-colors duration-150";

const FIELD_ROW: &str = "focus-visible:ring-ring/25 flex min-h-11 items-center gap-3 rounded-lg px-2.5 py-1.5 transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const SHOWN: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// Motion's own move for opacity.
const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const QUICK_EXIT: Transition = Transition::tween(0.1, EASE_IN_OUT);

/// The box and its line fade in, and out in a tenth of a second.
const GROUP_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: SHOWN,
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

/// `THREAD_DRAW`: the line draws itself from the field, as `pathLength`
/// moves from 0 to 1.
const THREAD_DRAW: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        css: &[("stroke-dasharray", "0 1")],
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        css: &[("stroke-dasharray", "1 1")],
        ..Target::NONE
    },
    exit: FADED,
    transition: Transition::tween(0.35, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: QUICK_EXIT,
    exit_delay: 0.0,
};

/// `THREAD_FADE`: the line is drawn at once and only fades.
const THREAD_FADE: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        css: &[("stroke-dasharray", "1 1")],
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        css: &[("stroke-dasharray", "1 1")],
        ..Target::NONE
    },
    exit: FADED,
    transition: Transition::tween(0.15, EASE_IN_OUT),
    delay: 0.0,
    exit_transition: Transition::tween(0.15, EASE_IN_OUT),
    exit_delay: 0.0,
};

fn is_field_output(value: &JsonValue) -> bool {
    let JsonValue::Object(members) = value else {
        return false;
    };
    let found = members.iter().find(|(key, _)| key == "value");
    matches!(found, Some((_, JsonValue::String(_))))
}

/// Whether the call gave back a field's value.
fn has_output(call: Option<&ToolCall>) -> bool {
    let Some(call) = call else {
        return false;
    };
    let Some(output) = &call.output else {
        return false;
    };
    is_field_output(output)
}

fn is_low(field: &ExtractedField) -> bool {
    field.confidence < LOW_CONFIDENCE
}

fn percent_of(confidence: f64) -> i64 {
    let percent = confidence * 100.0;
    percent.round() as i64
}

fn relative_rect_of(rect: Rect, origin: Rect) -> Rect {
    let left = rect.left - origin.left;
    let top = rect.top - origin.top;
    Rect {
        left,
        top,
        width: rect.width,
        height: rect.height,
    }
}

fn padded_box_of(rect: Rect) -> ThreadBox {
    let padding = BOX_PAD * 2.0;
    ThreadBox {
        x: rect.left - BOX_PAD,
        y: rect.top - BOX_PAD,
        width: rect.width + padding,
        height: rect.height + padding,
    }
}

/// Beside the document the thread leaves the field sideways; under it, it
/// leaves from the top.
fn side_path_of(field: Rect, frame: ThreadBox) -> String {
    let x1 = field.left;
    let half_field = field.height / 2.0;
    let y1 = field.top + half_field;
    let x2 = frame.x + frame.width;
    let half_box = frame.height / 2.0;
    let y2 = frame.y + half_box;
    let pull1 = x1 - BEND;
    let pull2 = x2 + BEND;
    format!("M {x1} {y1} C {pull1} {y1} {pull2} {y2} {x2} {y2}")
}

fn vertical_path_of(field: Rect, frame: ThreadBox) -> String {
    let x1 = field.left + 14.0;
    let y1 = field.top;
    let half_box = frame.width / 2.0;
    let x2 = frame.x + half_box;
    let y2 = frame.y + frame.height;
    let pull1 = y1 - BEND;
    let pull2 = y2 + BEND;
    format!("M {x1} {y1} C {x1} {pull1} {x2} {pull2} {x2} {y2}")
}

/// The thread from the field to its region, in the root's frame.
fn thread_of(field_id: &'static str, origin: Rect, field: Rect, region: Rect) -> Thread {
    let field_rect = relative_rect_of(field, origin);
    let region_rect = relative_rect_of(region, origin);
    let frame = padded_box_of(region_rect);
    let region_right = region_rect.left + region_rect.width;
    let is_beside = field_rect.left >= region_right;
    if is_beside {
        let path = side_path_of(field_rect, frame);
        return Thread {
            field_id,
            path,
            frame,
        };
    }
    let path = vertical_path_of(field_rect, frame);
    Thread {
        field_id,
        path,
        frame,
    }
}

fn thread_for(thread: Option<&Thread>, active_id: Option<&str>) -> Option<Thread> {
    let thread = thread?;
    let is_active = Some(thread.field_id) == active_id;
    if !is_active {
        return None;
    }
    Some(thread.clone())
}

fn thread_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return THREAD_FADE;
    }
    THREAD_DRAW
}

/// The element's place in the page.
async fn rect_of(node: Rc<MountedData>) -> Option<Rect> {
    let rect = node.get_client_rect().await.ok()?;
    let measured = Rect {
        left: rect.origin.x,
        top: rect.origin.y,
        width: rect.size.width,
        height: rect.size.height,
    };
    Some(measured)
}

/// Measures the thread from the field to its region, in the root's frame.
async fn measure(
    field_id: &'static str,
    root: Option<Rc<MountedData>>,
    field: Option<Rc<MountedData>>,
    region: Option<Rc<MountedData>>,
    thread: Signal<Option<Thread>>,
) {
    let (Some(root), Some(field), Some(region)) = (root, field, region) else {
        return;
    };
    let Some(origin) = rect_of(root).await else {
        return;
    };
    let Some(field_rect) = rect_of(field).await else {
        return;
    };
    let Some(region_rect) = rect_of(region).await else {
        return;
    };
    let measured = thread_of(field_id, origin, field_rect, region_rect);
    let mut thread = thread;
    thread.set(Some(measured));
}

/// Keeps the mounted element under `id` in `nodes`.
fn keep_node(nodes: NodeMap, id: &'static str, event: MountedEvent) {
    let mut kept = nodes;
    kept.write().insert(id, event.data());
}

/// Lets go of the element under `id` once it has gone.
fn drop_node(nodes: NodeMap, id: &'static str) {
    let mut kept = nodes;
    let Ok(mut all) = kept.try_write() else {
        return;
    };
    all.remove(id);
}

/// The box around the region and the line to its field: the box fades in
/// as the line draws itself.
#[component]
fn ThreadMark(thread: Thread, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let group = use_row_presence(presence, GROUP_FADE);
    let mut is_drawn = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || is_drawn.set(true));
    let stroke_motion = thread_motion_of(should_reduce_motion());
    let stroke = use_presence(is_drawn(), stroke_motion);
    let frame = thread.frame;
    rsx! {
        g {
            style: group.style(),
            "data-ndekoui-presence": group.mark(),
            onmounted: move |event| group.on_mounted(event),
            rect {
                "x": "{frame.x}",
                "y": "{frame.y}",
                "width": "{frame.width}",
                "height": "{frame.height}",
                "rx": "5",
                "fill": "color-mix(in oklab, var(--primary) 10%, transparent)",
                "stroke": "var(--primary)",
                "stroke-width": "1.25",
            }
            if stroke.is_mounted() {
                path {
                    style: stroke.style(),
                    "data-ndekoui-presence": stroke.mark(),
                    onmounted: move |event| stroke.on_mounted(event),
                    "d": thread.path,
                    "fill": "none",
                    "stroke": "var(--primary)",
                    "stroke-width": "1.5",
                    "stroke-linecap": "round",
                    "pathLength": "1",
                }
            }
        }
    }
}

/// The layer that draws the thread over the whole card.
#[component]
fn ThreadLayer(thread: Option<Thread>) -> Element {
    let threads: Vec<Thread> = thread.into_iter().collect();
    let list = use_presence_list(
        &threads,
        |shown: &Thread| shown.field_id,
        PresenceMode::Sync,
    );
    let rows = list.rows();
    rsx! {
        svg {
            "aria-hidden": "true",
            class: "pointer-events-none absolute inset-0 z-10 size-full overflow-visible",
            for row in rows {
                ThreadMark {
                    key: "{row.key}",
                    thread: row.item,
                    presence: row.presence,
                }
            }
        }
    }
}

/// What each marked part of the document and each field row share: the
/// pointed id, where their elements are kept, and the pointer's moves.
#[derive(Clone, Copy, PartialEq)]
struct Pointing {
    active_id: Option<&'static str>,
    nodes: NodeMap,
    on_enter: EventHandler<&'static str>,
    on_leave: EventHandler<()>,
}

fn region_tone_of(is_active: bool) -> &'static str {
    if is_active {
        return "text-foreground";
    }
    ""
}

/// A part of the document a field was read from.
#[component]
fn Region(
    id: &'static str,
    regions: Pointing,
    #[props(default)] class: &'static str,
    children: Element,
) -> Element {
    let is_active = regions.active_id == Some(id);
    let classes = cn(&[REGION, region_tone_of(is_active), class]);
    rsx! {
        span {
            onmounted: move |event| keep_node(regions.nodes, id, event),
            onpointerenter: move |_| regions.on_enter.call(id),
            onpointerleave: move |_| regions.on_leave.call(()),
            class: classes,
            {children}
        }
    }
}

/// The scanned invoice, each read part marked.
#[component]
fn Invoice(regions: Pointing) -> Element {
    rsx! {
        figure {
            aria_label: "Invoice from Brightmoor Supply, as scanned",
            class: "bg-card hairline-ring ring-border relative flex flex-col gap-3 overflow-hidden rounded-lg p-4 text-[11px] leading-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            div { class: "flex items-start justify-between gap-3",
                div { class: "flex flex-col gap-0.5",
                    Region {
                        id: "supplier",
                        regions,
                        class: "text-[13px] font-semibold",
                        "Brightmoor Supply Ltd"
                    }
                    span { class: "text-muted-foreground", "14 Quay Street, Hull" }
                    span { class: "text-muted-foreground relative w-fit",
                        "VAT"
                        " "
                        Region { id: "vat", regions, class: "font-mono", "GB 412 7781 06" }
                        span {
                            "aria-hidden": "true",
                            class: "hairline-border border-destructive/40 text-destructive-ink/60 absolute -top-1.5 left-14 rotate-[-8deg] rounded-sm px-1 text-[8px] font-semibold",
                            "RECEIVED"
                        }
                    }
                }
                div { class: "flex flex-col items-end gap-0.5 text-end",
                    span { class: "text-muted-foreground text-[10px] font-medium", "Invoice" }
                    Region { id: "number", regions, class: "font-mono", "INV-2026-0417" }
                    span { class: "text-muted-foreground",
                        "Issued"
                        " "
                        Region {
                            id: "issued",
                            regions,
                            class: "text-foreground",
                            "3 Nov 2026"
                        }
                    }
                    span { class: "text-muted-foreground",
                        "Due"
                        " "
                        Region {
                            id: "due",
                            regions,
                            class: "text-foreground inline-block -rotate-3 font-serif text-[12px]",
                            "19 Nov"
                        }
                    }
                }
            }
            div { class: "flex flex-col gap-0.5",
                span { class: "text-muted-foreground", "Bill to" }
                span { "Kestrel Foods GmbH" }
                span { class: "text-muted-foreground",
                    "Order"
                    " "
                    Region {
                        id: "po",
                        regions,
                        class: "text-foreground font-mono",
                        "PO-88213"
                    }
                }
            }
            table { class: "w-full tabular-nums",
                thead { class: "text-muted-foreground",
                    tr {
                        th {
                            scope: "col",
                            class: "pb-1 text-start font-normal",
                            "Item"
                        }
                        th { scope: "col", class: "pb-1 text-end font-normal", "EUR" }
                    }
                }
                tbody {
                    tr { class: "hairline-t border-border",
                        td { class: "py-1", "40 pallets at the flat fee" }
                        td { class: "py-1 text-end", "736.00" }
                    }
                    tr { class: "hairline-t border-border",
                        td { class: "py-1", "Handling" }
                        td { class: "py-1 text-end", "184.00" }
                    }
                    tr { class: "hairline-t border-border",
                        td { class: "text-muted-foreground py-1", "VAT 20%" }
                        td { class: "py-1 text-end", "184.00" }
                    }
                    tr { class: "hairline-t border-border font-semibold",
                        td { class: "py-1", "Total" }
                        td { class: "py-1 text-end",
                            Region { id: "total", regions, "1,104.00" }
                        }
                    }
                }
            }
            span { class: "text-muted-foreground",
                "Pay to"
                " "
                Region {
                    id: "iban",
                    regions,
                    class: "text-foreground font-mono",
                    "GB29 BRMS 6016 1331 9268 19"
                }
            }
        }
    }
}

fn check_word_of(check: FieldCheck) -> &'static str {
    match check {
        FieldCheck::Edited => "Edited",
        FieldCheck::Confirmed => "Confirmed",
    }
}

fn status_of(field: &ExtractedField, is_read: bool, check: Option<FieldCheck>) -> FieldStatus {
    if !is_read {
        return FieldStatus::Reading;
    }
    if let Some(check) = check {
        return FieldStatus::Checked(check);
    }
    if is_low(field) {
        return FieldStatus::Unsure;
    }
    FieldStatus::Sure
}

fn meter_of(status: FieldStatus, percent: i64) -> Element {
    match status {
        FieldStatus::Reading => rsx! {
            span { class: "text-muted-foreground text-xs", "Reading" }
        },
        FieldStatus::Unsure => rsx! {
            Badge { variant: BadgeVariant::Warning, class: "tabular-nums",
                "{percent}"
                "% sure"
            }
        },
        FieldStatus::Sure => rsx! {
            span { class: "text-muted-foreground text-xs tabular-nums",
                "{percent}"
                "%"
            }
        },
        FieldStatus::Checked(check) => {
            let word = check_word_of(check);
            rsx! {
                Badge { variant: BadgeVariant::Success,
                    CheckIcon {}
                    "{word}"
                }
            }
        }
    }
}

fn field_tone_of(status: FieldStatus, is_active: bool) -> &'static str {
    if is_active {
        return "bg-primary/[0.07]";
    }
    if status == FieldStatus::Unsure {
        return "bg-warning/[0.07]";
    }
    ""
}

fn field_label_of(field: &ExtractedField, value: &str) -> String {
    let percent = percent_of(field.confidence);
    format!("{}: {value}, {percent}% sure", field.label)
}

/// A read field, sliding in as the reader reaches it.
#[component]
fn FieldItem(
    field: ExtractedField,
    value: String,
    status: FieldStatus,
    presence: PresenceRow,
    pointing: Pointing,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let nodes = pointing.nodes;
    use_drop(move || drop_node(nodes, field.id));
    let percent = percent_of(field.confidence);
    let label = field_label_of(&field, &value);
    let is_reading = status == FieldStatus::Reading;
    let is_active = pointing.active_id == Some(field.id);
    let class = cn(&[FIELD_ROW, field_tone_of(status, is_active)]);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div {
                tabindex: "0",
                aria_label: label,
                onmounted: move |event| keep_node(nodes, field.id, event),
                onpointerenter: move |_| pointing.on_enter.call(field.id),
                onpointerleave: move |_| pointing.on_leave.call(()),
                onfocus: move |_| pointing.on_enter.call(field.id),
                onblur: move |_| pointing.on_leave.call(()),
                class,
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "text-muted-foreground text-xs", "{field.label}" }
                    span { class: "min-h-5 truncate text-[13px]",
                        if is_reading {
                            span { class: "bg-foreground/10 inline-block h-3 w-24 animate-pulse rounded-full align-middle" }
                        } else {
                            span { class: "transition-opacity duration-300 starting:opacity-0",
                                "{value}"
                            }
                        }
                    }
                }
                {meter_of(status, percent)}
            }
        }
    }
}

/// The card that asks a person to check one unsure field: confirm it, or
/// edit it in place.
#[component]
fn ReviewCard(
    field: ExtractedField,
    position: usize,
    total: usize,
    on_confirm: EventHandler<&'static str>,
    on_edit: EventHandler<(&'static str, String)>,
) -> Element {
    let mut is_editing = use_signal(|| false);
    let mut draft = use_signal(|| field.value.to_string());
    let percent = percent_of(field.confidence);
    let current_draft = draft();
    let trimmed = current_draft.trim();
    let cannot_save = trimmed.is_empty();
    let field_name = field.label.to_lowercase();
    let input_id = format!("edit-{}", field.id);
    let label_for = input_id.clone();
    let save = move || {
        let text = draft.peek().trim().to_string();
        if text.is_empty() {
            return;
        }
        on_edit.call((field.id, text));
    };
    let cancel_edit = move || {
        let mut editing = is_editing;
        editing.set(false);
        let mut text = draft;
        text.set(field.value.to_string());
    };
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Enter {
            event.prevent_default();
            save();
            return;
        }
        if key == Key::Escape {
            event.prevent_default();
            cancel_edit();
        }
    };
    let focus_on_mount = move |event: MountedEvent| {
        spawn(async move {
            let _ = event.set_focus(true).await;
        });
    };
    rsx! {
        div { class: "surface-raised flex flex-col gap-3 rounded-xl p-3.5",
            div { class: "flex items-center gap-2",
                TriangleAlertIcon { class: "text-warning-foreground size-4 shrink-0" }
                span { class: "min-w-0 flex-1 text-[13px] font-medium",
                    "Check the "
                    "{field_name}"
                }
                span { class: "text-muted-foreground text-xs tabular-nums",
                    "{position}"
                    " of "
                    "{total}"
                }
            }
            AnimatedSize {
                if is_editing() {
                    div { class: "flex flex-col gap-1.5",
                        label { r#for: label_for, class: "text-xs font-medium", "{field.label}" }
                        Input {
                            id: input_id,
                            value: current_draft.clone(),
                            on_value_change: move |text: String| draft.set(text),
                            onkeydown: handle_keys,
                            onmounted: focus_on_mount,
                        }
                    }
                } else {
                    div { class: "flex flex-col gap-1",
                        span { class: "flex items-baseline gap-2",
                            span { class: "text-base font-semibold", "{field.value}" }
                            Badge {
                                variant: BadgeVariant::Warning,
                                class: "tabular-nums",
                                "{percent}"
                                "% sure"
                            }
                        }
                        p { class: "text-muted-foreground text-xs leading-5", {field.reason} }
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                if is_editing() {
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        disabled: cannot_save,
                        onclick: move |_| save(),
                        "Save the "
                        "{field_name}"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        onclick: move |_| cancel_edit(),
                        "Cancel"
                    }
                } else {
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        onclick: move |_| on_confirm.call(field.id),
                        CheckIcon {}
                        "Confirm"
                    }
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        onclick: move |_| is_editing.set(true),
                        PencilIcon {}
                        "Edit"
                    }
                }
            }
        }
    }
}

/// The review card of one field, rising in as the one before it is checked.
#[component]
fn ReviewSlot(
    field: ExtractedField,
    position: usize,
    presence: PresenceRow,
    motion: PresenceMotion,
    on_confirm: EventHandler<&'static str>,
    on_edit: EventHandler<(&'static str, String)>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let total = low_fields().len();
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            ReviewCard {
                field,
                position,
                total,
                on_confirm,
                on_edit,
            }
        }
    }
}

fn save_labels() -> MorphLabels {
    MorphLabels {
        idle: "Accept all".to_string(),
        busy: "Saving".to_string(),
        done: "Saved".to_string(),
    }
}

fn accept_line_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Saved to Payables";
    }
    "Every unsure field is checked"
}

/// Accept all, once every unsure field is checked.
#[component]
fn AcceptSlot(
    presence: PresenceRow,
    motion: PresenceMotion,
    save_state: MorphState,
    on_accept: EventHandler<MouseEvent>,
    on_replay: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let is_saved = save_state == MorphState::Done;
    let line = accept_line_of(is_saved);
    rsx! {
        div {
            class: "flex flex-wrap items-center gap-2",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            p { class: "text-muted-foreground min-w-0 flex-1 text-xs", "{line}" }
            ReplayButton { is_shown: is_saved, on_replay, label: "Read again" }
            MorphButton {
                r#type: "button",
                size: ButtonSize::Sm,
                state: save_state,
                labels: save_labels(),
                onclick: on_accept,
            }
        }
    }
}

const FIELDS: &[ExtractedField] = &[
    ExtractedField {
        id: "supplier",
        label: "Supplier",
        key: "supplier",
        value: "Brightmoor Supply Ltd",
        confidence: 0.98,
        reason: None,
    },
    ExtractedField {
        id: "number",
        label: "Invoice number",
        key: "invoiceNumber",
        value: "INV-2026-0417",
        confidence: 0.99,
        reason: None,
    },
    ExtractedField {
        id: "issued",
        label: "Issue date",
        key: "issueDate",
        value: "3 Nov 2026",
        confidence: 0.97,
        reason: None,
    },
    ExtractedField {
        id: "due",
        label: "Due date",
        key: "dueDate",
        value: "19 Nov 2026",
        confidence: 0.62,
        reason: Some(
            "The date is written by hand. It reads 19, but the 9 could be a 4, which would make it 14 Nov.",
        ),
    },
    ExtractedField {
        id: "vat",
        label: "VAT number",
        key: "vatNumber",
        value: "GB 412 7781 06",
        confidence: 0.71,
        reason: Some(
            "A stamp covers part of the VAT number. Two digits were read through the ink.",
        ),
    },
    ExtractedField {
        id: "po",
        label: "Purchase order",
        key: "purchaseOrder",
        value: "PO-88213",
        confidence: 0.93,
        reason: None,
    },
    ExtractedField {
        id: "total",
        label: "Total",
        key: "totalEur",
        value: "1,104.00 EUR",
        confidence: 0.99,
        reason: None,
    },
    ExtractedField {
        id: "iban",
        label: "IBAN",
        key: "iban",
        value: "GB29 BRMS 6016 1331 9268 19",
        confidence: 0.95,
        reason: None,
    },
];

const FIELD_READ_MS: u64 = 220;

const FIELD_GAP_MS: u64 = 120;

const SAVING_MS: u64 = 800;

fn step(after: u64, event: RunEvent) -> RunScriptStep {
    RunScriptStep { after, event }
}

fn start_read(field: &ExtractedField) -> RunEvent {
    let call = ToolCall {
        id: field.id.to_string(),
        tool: "read_field".to_string(),
        label: field.label.to_string(),
        status: CallStatus::Running,
        ..ToolCall::default()
    };
    RunEvent::CallStarted(call)
}

fn finish_read(field: &ExtractedField) -> RunEvent {
    let value = JsonValue::from(field.value);
    let confidence = JsonValue::from(field.confidence);
    let output = JsonValue::object([("value", value), ("confidence", confidence)]);
    let patch = ToolCallPatch {
        status: Some(CallStatus::Done),
        output: Some(output),
        ..ToolCallPatch::default()
    };
    RunEvent::CallUpdated {
        id: field.id.to_string(),
        patch,
    }
}

fn script() -> Vec<RunScriptStep> {
    let mut steps = vec![step(500, RunEvent::RunStarted { title: None })];
    for field in FIELDS {
        steps.push(step(FIELD_GAP_MS, start_read(field)));
        steps.push(step(FIELD_READ_MS, finish_read(field)));
    }
    steps.push(step(0, RunEvent::RunFinished(RunOutcome::Done)));
    steps
}

fn initial_run() -> RunSnapshot {
    RunSnapshot {
        id: "extraction".to_string(),
        title: "INV-2026-0417".to_string(),
        ..RunSnapshot::default()
    }
}

fn low_fields() -> Vec<ExtractedField> {
    let low = FIELDS.iter().filter(|field| is_low(field));
    low.copied().collect()
}

fn call_of<'a>(run: &'a RunSnapshot, field_id: &str) -> Option<&'a ToolCall> {
    run.calls.iter().find(|call| call.id == field_id)
}

fn read_fields_of(run: &RunSnapshot) -> Vec<ExtractedField> {
    let read = FIELDS
        .iter()
        .filter(|field| call_of(run, field.id).is_some());
    read.copied().collect()
}

fn value_of(field: &ExtractedField, edits: &HashMap<&'static str, String>) -> String {
    let edited = edits.get(field.id).cloned();
    edited.unwrap_or_else(|| field.value.to_string())
}

fn record_of(run: &RunSnapshot, edits: &HashMap<&'static str, String>) -> JsonValue {
    let mut members = Vec::new();
    for field in FIELDS {
        let call = call_of(run, field.id);
        if !has_output(call) {
            continue;
        }
        let value = value_of(field, edits);
        members.push((field.key, JsonValue::from(value)));
    }
    JsonValue::object(members)
}

fn progress_words_of(read: usize, total: usize) -> Vec<WordRollWord> {
    let value = read as f64;
    let count_word = WordRollWord::node(
        "read",
        read.to_string(),
        rsx! {
            MotionNumber { value }
        },
    );
    if read == total {
        return vec!["All".into(), count_word, "fields".into(), "read".into()];
    }
    vec![
        count_word,
        "of".into(),
        total.to_string().into(),
        "fields".into(),
        "read".into(),
    ]
}

fn field_status_of(
    run: &RunSnapshot,
    checks: &HashMap<&'static str, FieldCheck>,
    field: &ExtractedField,
) -> FieldStatus {
    let is_read = has_output(call_of(run, field.id));
    let check = checks.get(field.id).copied();
    status_of(field, is_read, check)
}

fn unchecked_of(checks: &HashMap<&'static str, FieldCheck>) -> Vec<ExtractedField> {
    let low = low_fields();
    let left = low
        .into_iter()
        .filter(|field| !checks.contains_key(field.id));
    left.collect()
}

fn first_review_of(unchecked: &[ExtractedField], is_all_read: bool) -> Option<ExtractedField> {
    if !is_all_read {
        return None;
    }
    unchecked.first().copied()
}

fn active_id_of(
    hovered_id: Option<&'static str>,
    reviewing: Option<ExtractedField>,
    is_fields_tab: bool,
) -> Option<&'static str> {
    if !is_fields_tab {
        return None;
    }
    if hovered_id.is_some() {
        return hovered_id;
    }
    reviewing.map(|field| field.id)
}

fn tab_from(value: &str) -> Tab {
    if value == "json" {
        return Tab::Json;
    }
    Tab::Fields
}

fn tab_value_of(tab: Tab) -> &'static str {
    match tab {
        Tab::Fields => "fields",
        Tab::Json => "json",
    }
}

fn label_of(field_id: &str) -> &'static str {
    let field = FIELDS.iter().find(|candidate| candidate.id == field_id);
    let label = field.map(|found| found.label);
    label.unwrap_or("Field")
}

fn slots_of(reviewing: Option<ExtractedField>, position: usize, is_reviewed: bool) -> Vec<Slot> {
    let mut slots = Vec::new();
    if let Some(field) = reviewing {
        slots.push(Slot::Review { field, position });
    }
    if is_reviewed {
        slots.push(Slot::Accept);
    }
    slots
}

fn slot_key_of(slot: &Slot) -> &'static str {
    match slot {
        Slot::Review { field, .. } => field.id,
        Slot::Accept => "accept",
    }
}

/// An agent reads an invoice field by field. Each field shows how sure it
/// is; pointing at one draws a thread to where it was read, unsure ones
/// wait for a person to confirm or edit them, then Accept all saves the
/// record.
#[component]
pub fn Review09() -> Element {
    let mut checks = use_signal(HashMap::<&'static str, FieldCheck>::new);
    let mut edits = use_signal(HashMap::<&'static str, String>::new);
    let mut hovered_id = use_signal(|| None::<&'static str>);
    let thread = use_signal(|| None::<Thread>);
    let mut tab = use_signal(|| Tab::Fields);
    let mut save_state = use_signal(|| MorphState::Idle);
    let mut notice = use_signal(String::new);
    let field_nodes: NodeMap = use_hook(|| CopyValue::new(HashMap::new()));
    let region_nodes: NodeMap = use_hook(|| CopyValue::new(HashMap::new()));
    let mut root = use_signal(|| None::<Rc<MountedData>>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = rise_presence_of(should_reduce_motion());
    let timeouts = use_timeouts();
    let demo = use_demo_run(script(), DemoRunOptions::new(initial_run()));
    let kept = use_kept_height();
    let root_size = use_container_width(0.0);
    let snapshot = demo.snapshot.clone();
    let restart = demo.restart;
    let read_fields = read_fields_of(&snapshot);
    let is_all_read = snapshot.status == RunStatus::Done;
    let current_checks = checks();
    let current_edits = edits();
    let unchecked = unchecked_of(&current_checks);
    let reviewing = first_review_of(&unchecked, is_all_read);
    let checked_count = low_fields().len() - unchecked.len();
    let none_left = unchecked.is_empty();
    let is_reviewed = is_all_read && none_left;
    let is_fields_tab = tab() == Tab::Fields;
    let active_id = active_id_of(hovered_id(), reviewing, is_fields_tab);
    let current_thread = thread();
    let shown_thread = thread_for(current_thread.as_ref(), active_id);
    let record = record_of(&snapshot, &current_edits);
    let total = FIELDS.len();
    let progress = progress_words_of(read_fields.len(), total);
    let tab_value = tab_value_of(tab());
    // Effects run after mount, and never on the server.
    use_effect(use_reactive!(|active_id| {
        let _ = root_size.width();
        let Some(field_id) = active_id else {
            return;
        };
        let origin = root.peek().clone();
        let field = field_nodes.peek().get(field_id).cloned();
        let region = region_nodes.peek().get(field_id).cloned();
        spawn(measure(field_id, origin, field, region, thread));
    }));
    let enter = use_callback(move |id: &'static str| hovered_id.set(Some(id)));
    let leave = use_callback(move |()| hovered_id.set(None));
    let confirm = move |field_id: &'static str| {
        checks.write().insert(field_id, FieldCheck::Confirmed);
        let label = label_of(field_id);
        notice.set(format!("{label} confirmed"));
    };
    let edit = move |(field_id, value): (&'static str, String)| {
        let label = label_of(field_id);
        notice.set(format!("{label} changed to {value}"));
        edits.write().insert(field_id, value);
        checks.write().insert(field_id, FieldCheck::Edited);
    };
    let accept_all = move |_: MouseEvent| {
        if !is_reviewed {
            return;
        }
        save_state.set(MorphState::Busy);
        let finish = move || {
            save_state.set(MorphState::Done);
            let fields = count_of(total, "field", None);
            notice.set(format!("Saved {fields} to Payables"));
        };
        timeouts.schedule(finish, SAVING_MS);
    };
    let replay = move |()| {
        timeouts.clear_all();
        checks.set(HashMap::new());
        edits.set(HashMap::new());
        hovered_id.set(None);
        save_state.set(MorphState::Idle);
        notice.set(String::new());
        restart.call(());
    };
    let regions = Pointing {
        active_id,
        nodes: region_nodes,
        on_enter: enter,
        on_leave: leave,
    };
    let field_pointing = Pointing {
        nodes: field_nodes,
        ..regions
    };
    let field_list = use_presence_list(
        &read_fields,
        |field: &ExtractedField| field.id,
        PresenceMode::Sync,
    );
    let field_rows = field_list.rows();
    let slots = slots_of(reviewing, checked_count + 1, is_reviewed);
    let slot_list = use_presence_list(&slots, slot_key_of, PresenceMode::PopLayout);
    let slot_rows = slot_list.rows();
    let state = save_state();
    rsx! {
        div {
            class: "bg-card hairline-ring ring-border @container relative w-full max-w-[52rem] rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            "data-ndekoui-autoplay": demo.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            "data-ndekoui-width": root_size.mark(),
            onmounted: move |event: MountedEvent| {
                demo.on_mounted(event.clone());
                kept.on_mounted(event.clone());
                root_size.on_mounted(event.clone());
                root.set(Some(event.data()));
            },
            div { class: "grid grid-cols-1 gap-4 @xl:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)]",
                Invoice { regions }
                div { class: "flex min-w-0 flex-col gap-3",
                    Tabs {
                        value: tab_value,
                        on_value_change: move |value: String| tab.set(tab_from(&value)),
                        class: "gap-3",
                        div { class: "flex flex-wrap items-center justify-between gap-2",
                            span { class: "text-muted-foreground text-xs",
                                WordRoll { words: progress }
                            }
                            TabsList { variant: TabsListVariant::Segmented,
                                TabsTab { value: "fields", "Fields" }
                                TabsTab { value: "json", "JSON" }
                            }
                        }
                        TabsPanel { value: "fields",
                            ul {
                                aria_label: "Extracted fields",
                                class: "flex flex-col",
                                for row in field_rows {
                                    FieldItem {
                                        key: "{row.key}",
                                        field: row.item,
                                        value: value_of(&row.item, &current_edits),
                                        status: field_status_of(&snapshot, &current_checks, &row.item),
                                        presence: row.presence,
                                        pointing: field_pointing,
                                    }
                                }
                            }
                        }
                        TabsPanel { value: "json",
                            JsonView {
                                value: record,
                                class: "max-h-80 overflow-y-auto",
                            }
                        }
                    }
                    AnimatedSize {
                        for row in slot_rows {
                            {
                                match row.item {
                                    Slot::Review { field, position } => rsx! {
                                        ReviewSlot {
                                            key: "{row.key}",
                                            field,
                                            position,
                                            presence: row.presence,
                                            motion: rise,
                                            on_confirm: confirm,
                                            on_edit: edit,
                                        }
                                    },
                                    Slot::Accept => rsx! {
                                        AcceptSlot {
                                            key: "{row.key}",
                                            presence: row.presence,
                                            motion: rise,
                                            save_state: state,
                                            on_accept: accept_all,
                                            on_replay: replay,
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
            ThreadLayer { thread: shown_thread }
            LiveRegion { message: notice() }
        }
    }
}
