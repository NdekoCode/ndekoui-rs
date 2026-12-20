use std::collections::HashMap;

use leptos::ev;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::tachys::html::element::ElementType;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::icons::{CheckIcon, PencilIcon, TriangleAlertIcon};
use ndekoui_leptos::json::JsonValue;
use ndekoui_leptos::motion::{
    CubicBezier, EASE_IN_OUT, PresenceItem, PresenceMode, PresenceMotion, PresenceRow, Target,
    Transition, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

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
type NodeMap = StoredValue<HashMap<&'static str, Element>, LocalStorage>;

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
fn rect_of(element: &Element) -> Rect {
    let rect = element.get_bounding_client_rect();
    Rect {
        left: rect.left(),
        top: rect.top(),
        width: rect.width(),
        height: rect.height(),
    }
}

/// Keeps the element `node` holds under `id` in `nodes` while it lives.
fn register<E>(node: NodeRef<E>, nodes: NodeMap, id: &'static str)
where
    E: ElementType,
    E::Output: JsCast + Clone + 'static,
{
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(loaded) = node.get() else {
            return;
        };
        let element: Element = loaded.unchecked_into();
        nodes.update_value(|all| {
            all.insert(id, element);
        });
    });
    on_cleanup(move || {
        nodes.try_update_value(|all| {
            all.remove(id);
        });
    });
}

/// The box around the region and the line to its field: the box fades in
/// as the line draws itself.
#[component]
fn ThreadMark(thread: Signal<Thread>, presence: PresenceRow) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let group = use_row_presence(presence, GROUP_FADE);
    let is_drawn = RwSignal::new(false);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| is_drawn.set(true));
    let stroke_motion = Signal::derive(move || thread_motion_of(should_reduce_motion.get()));
    let stroke = use_presence(is_drawn, stroke_motion);
    let x = move || thread.with(|current| current.frame.x);
    let y = move || thread.with(|current| current.frame.y);
    let width = move || thread.with(|current| current.frame.width);
    let height = move || thread.with(|current| current.frame.height);
    let path = move || thread.with(|current| current.path.clone());
    view! {
        <g style=move || group.style() node_ref=group.node()>
            <rect
                x=x
                y=y
                width=width
                height=height
                rx="5"
                fill="color-mix(in oklab, var(--primary) 10%, transparent)"
                stroke="var(--primary)"
                stroke-width="1.25"
            ></rect>
            <Show when=move || stroke.is_mounted()>
                <path
                    node_ref=stroke.node()
                    style=move || stroke.style()
                    d=path
                    fill="none"
                    stroke="var(--primary)"
                    stroke-width="1.5"
                    stroke-linecap="round"
                    pathLength="1"
                ></path>
            </Show>
        </g>
    }
}

/// The latest item of the row keyed `key`, the last one while it leaves.
fn latest_of<T>(rows: Vec<PresenceItem<&'static str, T>>, key: &'static str, fallback: T) -> T {
    let row = rows.into_iter().find(|row| row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

/// The layer that draws the thread over the whole card.
#[component]
fn ThreadLayer(thread: Signal<Option<Thread>>) -> impl IntoView {
    let threads = Signal::derive(move || thread.get().into_iter().collect::<Vec<_>>());
    let rows = use_presence_list(threads, |shown: &Thread| shown.field_id, PresenceMode::Sync);
    let thread_mark = move |row: PresenceItem<&'static str, Thread>| {
        let key = row.key;
        let first = row.item;
        let current = Signal::derive(move || latest_of(rows.rows(), key, first.clone()));
        view! { <ThreadMark thread=current presence=row.presence /> }
    };
    view! {
        <svg
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 z-10 size-full overflow-visible"
        >
            <For each=move || rows.rows() key=|row| row.key children=thread_mark />
        </svg>
    }
}

/// What each marked part of the document and each field row share: the
/// pointed id, where their elements are kept, and the pointer's moves.
#[derive(Clone, Copy)]
struct Pointing {
    active_id: Signal<Option<&'static str>>,
    nodes: NodeMap,
    on_enter: Callback<&'static str>,
    on_leave: Callback<()>,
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
    #[prop(optional)] class: &'static str,
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    register(node, regions.nodes, id);
    let classes = move || {
        let is_active = regions.active_id.get() == Some(id);
        cn(&[REGION, region_tone_of(is_active), class])
    };
    view! {
        <span
            node_ref=node
            on:pointerenter=move |_| regions.on_enter.run(id)
            on:pointerleave=move |_| regions.on_leave.run(())
            class=classes
        >
            {children()}
        </span>
    }
}

/// The scanned invoice, each read part marked.
#[component]
fn Invoice(regions: Pointing) -> impl IntoView {
    view! {
        <figure
            aria-label="Invoice from Brightmoor Supply, as scanned"
            class="bg-card hairline-ring ring-border relative flex flex-col gap-3 overflow-hidden rounded-lg p-4 text-[11px] leading-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex items-start justify-between gap-3">
                <div class="flex flex-col gap-0.5">
                    <Region id="supplier" regions=regions class="text-[13px] font-semibold">
                        "Brightmoor Supply Ltd"
                    </Region>
                    <span class="text-muted-foreground">"14 Quay Street, Hull"</span>
                    <span class="text-muted-foreground relative w-fit">
                        "VAT"
                        " "
                        <Region id="vat" regions=regions class="font-mono">
                            "GB 412 7781 06"
                        </Region>
                        <span
                            aria-hidden="true"
                            class="hairline-border border-destructive/40 text-destructive-ink/60 absolute -top-1.5 left-14 rotate-[-8deg] rounded-sm px-1 text-[8px] font-semibold"
                        >
                            "RECEIVED"
                        </span>
                    </span>
                </div>
                <div class="flex flex-col items-end gap-0.5 text-end">
                    <span class="text-muted-foreground text-[10px] font-medium">"Invoice"</span>
                    <Region id="number" regions=regions class="font-mono">
                        "INV-2026-0417"
                    </Region>
                    <span class="text-muted-foreground">
                        "Issued"
                        " "
                        <Region id="issued" regions=regions class="text-foreground">
                            "3 Nov 2026"
                        </Region>
                    </span>
                    <span class="text-muted-foreground">
                        "Due"
                        " "
                        <Region
                            id="due"
                            regions=regions
                            class="text-foreground inline-block -rotate-3 font-serif text-[12px]"
                        >
                            "19 Nov"
                        </Region>
                    </span>
                </div>
            </div>
            <div class="flex flex-col gap-0.5">
                <span class="text-muted-foreground">"Bill to"</span>
                <span>"Kestrel Foods GmbH"</span>
                <span class="text-muted-foreground">
                    "Order"
                    " "
                    <Region id="po" regions=regions class="text-foreground font-mono">
                        "PO-88213"
                    </Region>
                </span>
            </div>
            <table class="w-full tabular-nums">
                <thead class="text-muted-foreground">
                    <tr>
                        <th scope="col" class="pb-1 text-start font-normal">
                            "Item"
                        </th>
                        <th scope="col" class="pb-1 text-end font-normal">
                            "EUR"
                        </th>
                    </tr>
                </thead>
                <tbody>
                    <tr class="hairline-t border-border">
                        <td class="py-1">"40 pallets at the flat fee"</td>
                        <td class="py-1 text-end">"736.00"</td>
                    </tr>
                    <tr class="hairline-t border-border">
                        <td class="py-1">"Handling"</td>
                        <td class="py-1 text-end">"184.00"</td>
                    </tr>
                    <tr class="hairline-t border-border">
                        <td class="text-muted-foreground py-1">"VAT 20%"</td>
                        <td class="py-1 text-end">"184.00"</td>
                    </tr>
                    <tr class="hairline-t border-border font-semibold">
                        <td class="py-1">"Total"</td>
                        <td class="py-1 text-end">
                            <Region id="total" regions=regions>
                                "1,104.00"
                            </Region>
                        </td>
                    </tr>
                </tbody>
            </table>
            <span class="text-muted-foreground">
                "Pay to"
                " "
                <Region id="iban" regions=regions class="text-foreground font-mono">
                    "GB29 BRMS 6016 1331 9268 19"
                </Region>
            </span>
        </figure>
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

fn meter_view(status: FieldStatus, percent: i64) -> AnyView {
    match status {
        FieldStatus::Reading => {
            view! { <span class="text-muted-foreground text-xs">"Reading"</span> }.into_any()
        }
        FieldStatus::Unsure => view! {
            <Badge variant=BadgeVariant::Warning class="tabular-nums">
                {percent}
                "% sure"
            </Badge>
        }
        .into_any(),
        FieldStatus::Sure => view! {
            <span class="text-muted-foreground text-xs tabular-nums">{percent} "%"</span>
        }
        .into_any(),
        FieldStatus::Checked(check) => view! {
            <Badge variant=BadgeVariant::Success>
                <CheckIcon />
                {check_word_of(check)}
            </Badge>
        }
        .into_any(),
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
    value: Signal<String>,
    status: Signal<FieldStatus>,
    presence: PresenceRow,
    pointing: Pointing,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let node = NodeRef::<Div>::new();
    register(node, pointing.nodes, field.id);
    let percent = percent_of(field.confidence);
    let label = move || value.with(|shown| field_label_of(&field, shown));
    let is_reading = move || status.get() == FieldStatus::Reading;
    let class = move || {
        let is_active = pointing.active_id.get() == Some(field.id);
        cn(&[FIELD_ROW, field_tone_of(status.get(), is_active)])
    };
    let on_enter = pointing.on_enter;
    let on_leave = pointing.on_leave;
    let shown_value = move || {
        view! {
            <span class="transition-opacity duration-300 starting:opacity-0">
                {move || value.get()}
            </span>
        }
    };
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div
                node_ref=node
                tabindex="0"
                aria-label=label
                on:pointerenter=move |_| on_enter.run(field.id)
                on:pointerleave=move |_| on_leave.run(())
                on:focus=move |_| on_enter.run(field.id)
                on:blur=move |_| on_leave.run(())
                class=class
            >
                <span class="flex min-w-0 flex-1 flex-col">
                    <span class="text-muted-foreground text-xs">{field.label}</span>
                    <span class="min-h-5 truncate text-[13px]">
                        <Show when=is_reading fallback=shown_value>
                            <span class="bg-foreground/10 inline-block h-3 w-24 animate-pulse rounded-full align-middle"></span>
                        </Show>
                    </span>
                </span>
                {move || meter_view(status.get(), percent)}
            </div>
        </li>
    }
}

/// The card that asks a person to check one unsure field: confirm it, or
/// edit it in place.
#[component]
fn ReviewCard(
    field: ExtractedField,
    position: usize,
    total: usize,
    on_confirm: Callback<&'static str>,
    on_edit: Callback<(&'static str, String)>,
) -> impl IntoView {
    let is_editing = RwSignal::new(false);
    let draft = RwSignal::new(field.value.to_string());
    let percent = percent_of(field.confidence);
    let trimmed = Memo::new(move |_| draft.with(|text| text.trim().to_string()));
    let cannot_save = Signal::derive(move || trimmed.with(String::is_empty));
    let field_name = move || field.label.to_lowercase();
    let input_id = Signal::derive(move || format!("edit-{}", field.id));
    let draft_value = Signal::derive(move || draft.get());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(input) = input_ref.get() else {
            return;
        };
        let _ = input.focus();
    });
    let save = move || {
        if cannot_save.get_untracked() {
            return;
        }
        on_edit.run((field.id, trimmed.get_untracked()));
    };
    let cancel_edit = move || {
        is_editing.set(false);
        draft.set(field.value.to_string());
    };
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Enter" {
            event.prevent_default();
            save();
            return;
        }
        if key == "Escape" {
            event.prevent_default();
            cancel_edit();
        }
    };
    let change_draft = Callback::new(move |text: String| draft.set(text));
    let is_editing_now = move || is_editing.get();
    let shown = move || {
        view! {
            <div class="flex flex-col gap-1">
                <span class="flex items-baseline gap-2">
                    <span class="text-base font-semibold">{field.value}</span>
                    <Badge variant=BadgeVariant::Warning class="tabular-nums">
                        {percent}
                        "% sure"
                    </Badge>
                </span>
                <p class="text-muted-foreground text-xs leading-5">{field.reason}</p>
            </div>
        }
    };
    let choices = move || {
        view! {
            <Button r#type="button" size=ButtonSize::Sm on_click=move |_: ev::MouseEvent| on_confirm.run(field.id)>
                <CheckIcon />
                "Confirm"
            </Button>
            <Button
                r#type="button"
                size=ButtonSize::Sm
                variant=ButtonVariant::Outline
                on_click=move |_: ev::MouseEvent| is_editing.set(true)
            >
                <PencilIcon />
                "Edit"
            </Button>
        }
    };
    view! {
        <div class="surface-raised flex flex-col gap-3 rounded-xl p-3.5">
            <div class="flex items-center gap-2">
                <TriangleAlertIcon class="text-warning-foreground size-4 shrink-0" />
                <span class="min-w-0 flex-1 text-[13px] font-medium">
                    "Check the "
                    {field_name}
                </span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {position}
                    " of "
                    {total}
                </span>
            </div>
            <AnimatedSize>
                <Show when=is_editing_now fallback=shown>
                    <div class="flex flex-col gap-1.5">
                        <label for=move || input_id.get() class="text-xs font-medium">
                            {field.label}
                        </label>
                        <Input
                            id=input_id
                            value=draft_value
                            on_value_change=change_draft
                            node_ref=input_ref
                            on:keydown=handle_keys
                        />
                    </div>
                </Show>
            </AnimatedSize>
            <div class="flex flex-wrap items-center gap-2">
                <Show when=is_editing_now fallback=choices>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        disabled=cannot_save
                        on_click=move |_: ev::MouseEvent| save()
                    >
                        "Save the "
                        {field_name}
                    </Button>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        on_click=move |_: ev::MouseEvent| cancel_edit()
                    >
                        "Cancel"
                    </Button>
                </Show>
            </div>
        </div>
    }
}

/// The review card of one field, rising in as the one before it is checked.
#[component]
fn ReviewSlot(
    field: ExtractedField,
    position: usize,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    on_confirm: Callback<&'static str>,
    on_edit: Callback<(&'static str, String)>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let total = low_fields().len();
    view! {
        <div style=move || presence.style() node_ref=presence.node()>
            <ReviewCard
                field=field
                position=position
                total=total
                on_confirm=on_confirm
                on_edit=on_edit
            />
        </div>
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
    motion: Signal<PresenceMotion>,
    save_state: RwSignal<MorphState>,
    on_accept: Callback<ev::MouseEvent>,
    on_replay: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let is_saved = Signal::derive(move || save_state.get() == MorphState::Done);
    let line = move || accept_line_of(is_saved.get());
    view! {
        <div
            class="flex flex-wrap items-center gap-2"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <p class="text-muted-foreground min-w-0 flex-1 text-xs">{line}</p>
            <ReplayButton is_shown=is_saved on_replay=on_replay label="Read again" />
            <MorphButton
                r#type="button"
                size=ButtonSize::Sm
                state=save_state
                labels=save_labels()
                on_click=on_accept
            />
        </div>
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

fn progress_words_of(read: Memo<usize>, total: usize) -> Vec<WordRollWord> {
    let count = read.get();
    let value = Signal::derive(move || read.get() as f64);
    let count_word = WordRollWord::node("read", count.to_string(), move || {
        view! { <MotionNumber value=value /> }
    });
    if count == total {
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
pub fn Review09() -> impl IntoView {
    let checks = RwSignal::new(HashMap::<&'static str, FieldCheck>::new());
    let edits = RwSignal::new(HashMap::<&'static str, String>::new());
    let hovered_id = RwSignal::new(None::<&'static str>);
    let thread = RwSignal::new(None::<Thread>);
    let tab = RwSignal::new(Tab::Fields);
    let save_state = RwSignal::new(MorphState::Idle);
    let notice = RwSignal::new(String::new());
    let field_nodes: NodeMap = StoredValue::new_local(HashMap::new());
    let region_nodes: NodeMap = StoredValue::new_local(HashMap::new());
    let should_reduce_motion = use_prefers_reduced_motion();
    let rise = Signal::derive(move || rise_presence_of(should_reduce_motion.get()));
    let timeouts = use_timeouts();
    let demo = use_demo_run::<Div>(script(), DemoRunOptions::new(initial_run()));
    let snapshot = demo.snapshot;
    let restart = demo.restart;
    let root_size = use_container_width(demo.node_ref, 0.0);
    let read_fields = Memo::new(move |_| snapshot.with(read_fields_of));
    let read_count = Memo::new(move |_| read_fields.with(Vec::len));
    let is_all_read = Memo::new(move |_| snapshot.with(|run| run.status == RunStatus::Done));
    let unchecked = Memo::new(move |_| checks.with(unchecked_of));
    let reviewing = Memo::new(move |_| {
        let all_read = is_all_read.get();
        unchecked.with(|left| first_review_of(left, all_read))
    });
    let low_count = low_fields().len();
    let checked_count = Memo::new(move |_| {
        let left = unchecked.with(Vec::len);
        low_count - left
    });
    let is_reviewed = Memo::new(move |_| {
        let none_left = unchecked.with(Vec::is_empty);
        is_all_read.get() && none_left
    });
    let is_fields_tab = Memo::new(move |_| tab.get() == Tab::Fields);
    let active_id =
        Memo::new(move |_| active_id_of(hovered_id.get(), reviewing.get(), is_fields_tab.get()));
    let shown_thread = Signal::derive(move || {
        let active = active_id.get();
        thread.with(|current| thread_for(current.as_ref(), active))
    });
    let record = Signal::derive(move || {
        let current = edits.get();
        snapshot.with(|run| record_of(run, &current))
    });
    let total = FIELDS.len();
    let progress = Signal::derive(move || progress_words_of(read_count, total));
    let tab_value = Signal::derive(move || tab_value_of(tab.get()).to_string());
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        root_size.track();
        let Some(field_id) = active_id.get() else {
            return;
        };
        let Some(root) = demo.node_ref.get() else {
            return;
        };
        let field = field_nodes.with_value(|all| all.get(field_id).cloned());
        let region = region_nodes.with_value(|all| all.get(field_id).cloned());
        let (Some(field), Some(region)) = (field, region) else {
            return;
        };
        let origin = rect_of(&root);
        let field_rect = rect_of(&field);
        let region_rect = rect_of(&region);
        let measured = thread_of(field_id, origin, field_rect, region_rect);
        thread.set(Some(measured));
    });
    let enter = Callback::new(move |id: &'static str| hovered_id.set(Some(id)));
    let leave = Callback::new(move |()| hovered_id.set(None));
    let confirm = Callback::new(move |field_id: &'static str| {
        checks.update(|current| {
            current.insert(field_id, FieldCheck::Confirmed);
        });
        let label = label_of(field_id);
        notice.set(format!("{label} confirmed"));
    });
    let edit = Callback::new(move |(field_id, value): (&'static str, String)| {
        let label = label_of(field_id);
        notice.set(format!("{label} changed to {value}"));
        edits.update(|current| {
            current.insert(field_id, value);
        });
        checks.update(|current| {
            current.insert(field_id, FieldCheck::Edited);
        });
    });
    let accept_all = Callback::new(move |_: ev::MouseEvent| {
        if !is_reviewed.get_untracked() {
            return;
        }
        save_state.set(MorphState::Busy);
        let finish = move || {
            save_state.set(MorphState::Done);
            let fields = count_of(total, "field", None);
            notice.set(format!("Saved {fields} to Payables"));
        };
        timeouts.schedule(finish, SAVING_MS);
    });
    let replay = Callback::new(move |()| {
        timeouts.clear_all();
        checks.set(HashMap::new());
        edits.set(HashMap::new());
        hovered_id.set(None);
        save_state.set(MorphState::Idle);
        notice.set(String::new());
        restart.run(());
    });
    let change_tab = Callback::new(move |value: String| tab.set(tab_from(&value)));
    let regions = Pointing {
        active_id: active_id.into(),
        nodes: region_nodes,
        on_enter: enter,
        on_leave: leave,
    };
    let field_pointing = Pointing {
        nodes: field_nodes,
        ..regions
    };
    let field_rows = use_presence_list(
        read_fields,
        |field: &ExtractedField| field.id,
        PresenceMode::Sync,
    );
    let field_item = move |row: PresenceItem<&'static str, ExtractedField>| {
        let field = row.item;
        let value = Signal::derive(move || edits.with(|current| value_of(&field, current)));
        let status = Signal::derive(move || {
            let is_read = snapshot.with(|run| has_output(call_of(run, field.id)));
            let check = checks.with(|current| current.get(field.id).copied());
            status_of(&field, is_read, check)
        });
        view! {
            <FieldItem
                field=field
                value=value
                status=status
                presence=row.presence
                pointing=field_pointing
            />
        }
    };
    let slots = Memo::new(move |_| {
        let position = checked_count.get() + 1;
        slots_of(reviewing.get(), position, is_reviewed.get())
    });
    let slot_rows = use_presence_list(slots, slot_key_of, PresenceMode::PopLayout);
    let slot_item = move |row: PresenceItem<&'static str, Slot>| match row.item {
        Slot::Review { field, position } => view! {
            <ReviewSlot
                field=field
                position=position
                presence=row.presence
                motion=rise
                on_confirm=confirm
                on_edit=edit
            />
        }
        .into_any(),
        Slot::Accept => view! {
            <AcceptSlot
                presence=row.presence
                motion=rise
                save_state=save_state
                on_accept=accept_all
                on_replay=replay
            />
        }
        .into_any(),
    };
    use_kept_height(demo.node_ref);
    view! {
        <div
            node_ref=demo.node_ref
            class="bg-card hairline-ring ring-border @container relative w-full max-w-[52rem] rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="grid grid-cols-1 gap-4 @xl:grid-cols-[minmax(0,1.05fr)_minmax(0,1fr)]">
                <Invoice regions=regions />
                <div class="flex min-w-0 flex-col gap-3">
                    <Tabs value=tab_value on_value_change=change_tab class="gap-3">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                            <span class="text-muted-foreground text-xs">
                                <WordRoll words=progress />
                            </span>
                            <TabsList variant=TabsListVariant::Segmented>
                                <TabsTab value="fields">"Fields"</TabsTab>
                                <TabsTab value="json">"JSON"</TabsTab>
                            </TabsList>
                        </div>
                        <TabsPanel value="fields">
                            <ul aria-label="Extracted fields" class="flex flex-col">
                                <For
                                    each=move || field_rows.rows()
                                    key=|row| row.key
                                    children=field_item
                                />
                            </ul>
                        </TabsPanel>
                        <TabsPanel value="json">
                            <JsonView value=record class="max-h-80 overflow-y-auto" />
                        </TabsPanel>
                    </Tabs>
                    <AnimatedSize>
                        <For each=move || slot_rows.rows() key=|row| row.key children=slot_item />
                    </AnimatedSize>
                </div>
            </div>
            <ThreadLayer thread=shown_thread />
            <LiveRegion message=notice />
        </div>
    }
}
