use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ArrowRightIcon, CircleCheckIcon, CircleXIcon, CpuIcon, FileTextIcon, MessageSquareTextIcon,
    MinusIcon, PlusIcon, ScissorsIcon, SearchIcon,
};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuLabel, DropdownMenuRadioGroup,
    DropdownMenuRadioItem, DropdownMenuShortcut, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::slider::Slider;

use super::data::{
    CHUNK_SIZE, EMBED_MODELS, NODES, NodeId, Params, PortType, TOP_K, node_of, type_word_of,
};
use super::layout::{NodePlace, Point};
use super::pipeline::refusal_of;
use super::session::{GraphAction, NodeRun, ParamsChange, RunStatus, Wire};
use super::wires::type_color_of;

/// What a held wire makes of a node: where it leaves, a node that can take it, the one it is over,
/// or one that cannot.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Aim {
    Idle,
    Source,
    Open,
    Aimed,
    Refusing,
    Closed,
}

const CARD: &str = "bg-card hairline-ring ring-border flex size-full flex-col rounded-xl p-2.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[box-shadow,opacity] duration-150";

const PORT: &str = "group/port absolute top-0 left-0 flex size-6 items-center justify-center rounded-full outline-none";

const DOT: &str = "ring-card size-3 rounded-full ring-2 transition-[scale] duration-150 ease-(--ease-out-strong) group-hover/port:scale-125 group-focus-visible/port:scale-125";

const NOTHING: &str = "nothing";

const RING: &str = "stroke-primary fill-none stroke-2 transition-[stroke-dashoffset] ease-linear [stroke-dashoffset:0] [stroke-linecap:round] starting:[stroke-dashoffset:1]";

fn glyph_of(id: NodeId) -> Element {
    match id {
        NodeId::Load => rsx! {
            FileTextIcon { class: "size-3.5" }
        },
        NodeId::Split => rsx! {
            ScissorsIcon { class: "size-3.5" }
        },
        NodeId::Embed => rsx! {
            CpuIcon { class: "size-3.5" }
        },
        NodeId::Search => rsx! {
            SearchIcon { class: "size-3.5" }
        },
        NodeId::Answer => rsx! {
            MessageSquareTextIcon { class: "size-3.5" }
        },
    }
}

fn status_word_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Idle => "Not run",
        RunStatus::Running => "Running",
        RunStatus::Done => "Done",
        RunStatus::Cached => "Served from cache",
        RunStatus::Failed => "Failed",
        RunStatus::Skipped => "Skipped",
    }
}

fn status_ring_of(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Running => "ring-primary/60 ring-2",
        RunStatus::Failed => "ring-destructive/50 ring-2",
        _ => "",
    }
}

fn aim_ring_of(aim: Aim) -> &'static str {
    match aim {
        Aim::Idle => "",
        Aim::Source => "",
        Aim::Open => "ring-primary/45 ring-2",
        Aim::Aimed => "ring-primary ring-2",
        Aim::Refusing => "ring-destructive/70 ring-2",
        Aim::Closed => "opacity-50",
    }
}

/// A port sits on the edge of its node, in a square large enough for a finger.
fn port_style_of(port: Point, place: &NodePlace) -> String {
    let x = port.x - place.rect.x - 12.0;
    let y = port.y - place.rect.y - 12.0;
    format!("transform:translate({x}px, {y}px)")
}

fn dot_style_of(port_type: PortType) -> String {
    let color = type_color_of(port_type);
    format!("background-color:{color}")
}

fn held_dot_of(is_held: bool) -> &'static str {
    if is_held {
        return "scale-150";
    }
    ""
}

fn stale_tone_of(is_stale: bool) -> &'static str {
    if is_stale {
        return "opacity-50";
    }
    ""
}

#[component]
fn TypeMark(port_type: PortType) -> Element {
    let dot_style = dot_style_of(port_type);
    rsx! {
        span { class: "flex items-center gap-1",
            span {
                "aria-hidden": "true",
                style: "{dot_style}",
                class: "size-1.5 rounded-full",
            }
            {type_word_of(port_type)}
        }
    }
}

/// The ring closes over the time the node runs. It is drawn once per run and never loops.
#[component]
fn ProgressRing(ms: u64) -> Element {
    let ring_style = format!("transition-duration:{ms}ms");
    rsx! {
        svg {
            "viewBox": "0 0 16 16",
            "aria-hidden": "true",
            class: "size-4 -rotate-90",
            circle {
                "cx": "8",
                "cy": "8",
                "r": "6",
                class: "stroke-foreground/15 fill-none stroke-2",
            }
            circle {
                "cx": "8",
                "cy": "8",
                "r": "6",
                "pathLength": "1",
                "stroke-dasharray": "1",
                style: "{ring_style}",
                class: RING,
            }
        }
    }
}

fn status_glyph_of(status: RunStatus, ms: u64) -> Element {
    match status {
        RunStatus::Running => rsx! {
            ProgressRing { ms }
        },
        RunStatus::Done => rsx! {
            CircleCheckIcon { class: "text-success-foreground size-4" }
        },
        RunStatus::Cached => rsx! {
            Badge { variant: BadgeVariant::Secondary, "Cached" }
        },
        RunStatus::Failed => rsx! {
            CircleXIcon { class: "text-destructive-ink size-4" }
        },
        RunStatus::Skipped => rsx! {
            Badge { variant: BadgeVariant::Outline, "Skipped" }
        },
        RunStatus::Idle => rsx! {},
    }
}

#[component]
fn StatusMark(status: RunStatus, ms: u64) -> Element {
    rsx! {
        span { class: "flex h-5 shrink-0 items-center",
            Swap { swap_key: status.key().to_string(), {status_glyph_of(status, ms)} }
            span { class: "sr-only", {status_word_of(status)} }
        }
    }
}

#[component]
fn SizeWidget(
    title: &'static str,
    chunk_size: u32,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
) -> Element {
    let change = move |next: Vec<f64>| {
        let Some(first) = next.first() else {
            return;
        };
        let size = first.round() as u32;
        let change = ParamsChange::ChunkSize(size);
        on_action.call(GraphAction::ParamsChanged(change));
    };
    let thumb_label = format!("Chunk size of {title}, in tokens");
    rsx! {
        span { class: "text-muted-foreground shrink-0 text-xs", "Size" }
        Slider {
            value: vec![f64::from(chunk_size)],
            min: f64::from(CHUNK_SIZE.min),
            max: f64::from(CHUNK_SIZE.max),
            step: f64::from(CHUNK_SIZE.step),
            disabled: is_locked,
            thumb_labels: vec![thumb_label],
            on_value_change: change,
        }
        span { class: "w-9 shrink-0 text-end text-xs tabular-nums", "{chunk_size}" }
    }
}

fn model_labels() -> Vec<ItemLabel> {
    let labels = EMBED_MODELS.iter().map(|model| {
        let value = model.value.value();
        ItemLabel::new(value.to_string(), model.label)
    });
    labels.collect()
}

#[component]
fn ModelWidget(
    title: &'static str,
    model: &'static str,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
) -> Element {
    let picked = Some(model.to_string());
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = EMBED_MODELS
            .iter()
            .find(|candidate| candidate.value.value() == next);
        let Some(chosen) = found else {
            return;
        };
        let change = ParamsChange::Model(chosen.value);
        on_action.call(GraphAction::ParamsChanged(change));
    };
    let trigger_label = format!("Model of {title}");
    let items = EMBED_MODELS.iter().map(|candidate| {
        let value = candidate.value.value();
        rsx! {
            SelectItem { key: "{value}", value, "{candidate.label}" }
        }
    });
    rsx! {
        Select {
            items: model_labels(),
            value: picked,
            disabled: is_locked,
            on_value_change: change,
            SelectTrigger { size: ControlSize::Sm, aria_label: trigger_label, SelectValue {} }
            SelectContent { {items} }
        }
    }
}

#[component]
fn TopWidget(top_k: u32, is_locked: bool, on_action: EventHandler<GraphAction>) -> Element {
    let is_lowest = top_k <= TOP_K.min;
    let is_highest = top_k >= TOP_K.max;
    let cannot_lower = is_locked || is_lowest;
    let cannot_raise = is_locked || is_highest;
    let lower = move |_: MouseEvent| {
        let fewer = top_k.saturating_sub(1);
        let change = ParamsChange::TopK(fewer);
        on_action.call(GraphAction::ParamsChanged(change));
    };
    let raise = move |_: MouseEvent| {
        let more = top_k + 1;
        let change = ParamsChange::TopK(more);
        on_action.call(GraphAction::ParamsChanged(change));
    };
    rsx! {
        span { class: "text-muted-foreground flex-1 text-xs", "Passages" }
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconSm,
            aria_label: "One passage fewer",
            disabled: cannot_lower,
            focusable_when_disabled: true,
            onclick: lower,
            class: "size-6",
            MinusIcon { class: "size-3.5" }
        }
        output {
            "aria-label": "Passages to keep",
            class: "w-5 text-center text-xs font-medium",
            MotionNumber { value: f64::from(top_k) }
        }
        Button {
            r#type: "button",
            variant: ButtonVariant::Outline,
            size: ButtonSize::IconSm,
            aria_label: "One passage more",
            disabled: cannot_raise,
            focusable_when_disabled: true,
            onclick: raise,
            class: "size-6",
            PlusIcon { class: "size-3.5" }
        }
    }
}

#[component]
fn PromptWidget(
    title: &'static str,
    prompt: String,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
) -> Element {
    let field_label = format!("Question for {title}");
    let change = move |text: String| {
        let change = ParamsChange::Prompt(text);
        on_action.call(GraphAction::ParamsChanged(change));
    };
    rsx! {
        Input {
            size: ControlSize::Sm,
            value: prompt,
            disabled: is_locked,
            autocomplete: "off",
            aria_label: field_label,
            placeholder: "Ask the help center",
            on_value_change: change,
        }
    }
}

/// The setting of each node, edited where it applies. Loading has nothing to set.
fn widget_of(
    id: NodeId,
    params: &Params,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
) -> Element {
    let title = node_of(id).title;
    match id {
        NodeId::Split => rsx! {
            SizeWidget {
                title,
                chunk_size: params.chunk_size,
                is_locked,
                on_action,
            }
        },
        NodeId::Embed => rsx! {
            ModelWidget {
                title,
                model: params.model.value(),
                is_locked,
                on_action,
            }
        },
        NodeId::Search => rsx! {
            TopWidget { top_k: params.top_k, is_locked, on_action }
        },
        NodeId::Answer => rsx! {
            PromptWidget {
                title,
                prompt: params.prompt.clone(),
                is_locked,
                on_action,
            }
        },
        NodeId::Load => rsx! {
            span { class: "text-muted-foreground truncate text-xs", "Source · Help center" }
        },
    }
}

fn message_of(run: &NodeRun) -> String {
    run.message.clone().unwrap_or_default()
}

/// What the node last produced. A result older than its settings stays, dimmed, until the next
/// run.
fn preview_of(
    id: NodeId,
    run: &NodeRun,
    is_stale: bool,
    is_retry_pressed: bool,
    on_run: EventHandler<()>,
) -> Element {
    if run.status == RunStatus::Running {
        let working_line = node_of(id).working_line;
        return rsx! {
            p { class: "text-muted-foreground text-xs", "{working_line}" }
        };
    }
    if run.status == RunStatus::Failed {
        let pressed = pressed_quiet_of(is_retry_pressed);
        let retry_class = cn(&["h-6 shrink-0 px-2", pressed]);
        let message = message_of(run);
        return rsx! {
            div { class: "flex items-start gap-2",
                p { class: "text-destructive-ink line-clamp-2 min-w-0 flex-1 text-xs",
                    "{message}"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    "data-canvas-control": "true",
                    onclick: move |_| on_run.call(()),
                    class: retry_class,
                    "Retry"
                }
            }
        };
    }
    if run.status == RunStatus::Skipped {
        let message = message_of(run);
        return rsx! {
            p { class: "text-muted-foreground text-xs", "{message}" }
        };
    }
    let Some(result) = run.result.as_ref() else {
        return rsx! {
            p { class: "text-muted-foreground text-xs", "Not run yet" }
        };
    };
    let tone = cn(&[
        "flex flex-col transition-opacity duration-200",
        stale_tone_of(is_stale),
    ]);
    let lines = result.lines.join(", ");
    rsx! {
        div { class: tone,
            p { class: "text-[13px] leading-5 font-medium tabular-nums",
                "{result.headline}"
                if is_stale {
                    span { class: "sr-only", ", out of date" }
                }
            }
            p { class: "text-muted-foreground line-clamp-2 text-xs leading-4", "{lines}" }
        }
    }
}

fn source_word_of(source_id: Option<NodeId>) -> String {
    let Some(id) = source_id else {
        return "Not connected".to_string();
    };
    let title = node_of(id).title;
    format!("Fed by {title}")
}

/// Connecting without dragging: the port opens the nodes that can feed it. The others say what
/// they give.
#[component]
fn InputPort(
    id: NodeId,
    port_type: PortType,
    place: NodePlace,
    wires: Vec<Wire>,
    source_id: Option<NodeId>,
    is_locked: bool,
    on_action: EventHandler<GraphAction>,
) -> Element {
    let node = node_of(id);
    let choose = move |next: String| {
        let others = NODES.iter().filter(|candidate| candidate.id != id);
        let mut found = others.filter(|candidate| candidate.key == next);
        if let Some(source) = found.next() {
            on_action.call(GraphAction::Connected {
                from: source.id,
                to: id,
            });
            return;
        }
        on_action.call(GraphAction::Disconnected { to: id });
    };
    let word = type_word_of(port_type);
    let source = source_word_of(source_id);
    let trigger_label = format!("Input of {}: {word}. {source}", node.title);
    let port = place.input.unwrap_or(place.output);
    let trigger_style = port_style_of(port, &place);
    let picked = source_id.map(|source| node_of(source).key);
    let picked = picked.unwrap_or(NOTHING);
    let trigger_class = cn(&[
        PORT,
        "focus-visible:ring-ring cursor-pointer focus-visible:ring-2",
    ]);
    let dot_style = dot_style_of(port_type);
    let others = NODES.iter().filter(|candidate| candidate.id != id);
    let items = others.map(|candidate| {
        let refusal = refusal_of(&wires, candidate.id, id);
        let is_refused = refusal.is_some();
        let output_word = type_word_of(candidate.output);
        rsx! {
            DropdownMenuRadioItem {
                key: "{candidate.key}",
                value: candidate.key,
                disabled: is_refused,
                "{candidate.title}"
                DropdownMenuShortcut { "{output_word}" }
            }
        }
    });
    rsx! {
        DropdownMenu {
            DropdownMenuTrigger {
                "data-canvas-control": "true",
                disabled: is_locked,
                aria_label: trigger_label,
                style: trigger_style,
                class: trigger_class,
                span { style: "{dot_style}", class: DOT }
            }
            DropdownMenuContent { class: "min-w-60",
                DropdownMenuLabel { "Feed {node.title} from" }
                DropdownMenuRadioGroup { value: picked, on_value_change: choose,
                    {items}
                    DropdownMenuRadioItem { value: NOTHING, "Nothing" }
                }
            }
        }
    }
}

fn spoken_of(id: NodeId, status: RunStatus, source_id: Option<NodeId>) -> String {
    let node = node_of(id);
    let word = status_word_of(status);
    if node.input.is_none() {
        return format!("{}. {word}", node.title);
    }
    let source = source_word_of(source_id);
    format!("{}. {source}. {word}", node.title)
}

/// One node of the pipeline: what it takes and gives, its setting, what it last produced, and
/// its ports. `signature` is what the node would compute now: a result with another one is out of
/// date. `is_output_held` says a wire is held out of its output, by a pointer or by the
/// demonstration. While `is_locked`, a run is going: settings and wires wait until it ends.
#[component]
pub fn NodeCard(
    id: NodeId,
    place: NodePlace,
    run: NodeRun,
    params: Params,
    wires: Vec<Wire>,
    source_id: Option<NodeId>,
    signature: String,
    aim: Aim,
    is_output_held: bool,
    is_locked: bool,
    is_retry_pressed: bool,
    on_action: EventHandler<GraphAction>,
    on_run: EventHandler<()>,
    on_reveal: EventHandler<NodeId>,
) -> Element {
    let node = node_of(id);
    let label = spoken_of(id, run.status, source_id);
    let rect = place.rect;
    let card_style = format!("transform:translate({}px, {}px)", rect.x, rect.y);
    let status_ring = status_ring_of(run.status);
    let aim_ring = aim_ring_of(aim);
    let card_class = cn(&[CARD, status_ring, aim_ring]);
    let is_stale = run.signature.as_ref() != Some(&signature);
    let output_style = port_style_of(place.output, &place);
    let held = held_dot_of(is_output_held);
    let output_dot = cn(&[DOT, held]);
    let output_dot_style = dot_style_of(node.output);
    let port_class = cn(&[PORT, "cursor-crosshair"]);
    rsx! {
        div {
            "data-node": node.key,
            role: "group",
            "aria-label": label,
            style: "{card_style}",
            onfocusin: move |_| on_reveal.call(id),
            class: "absolute top-0 left-0 h-[168px] w-[216px]",
            div { class: card_class,
                p { class: "text-muted-foreground flex h-5 items-center gap-1.5 text-[11px]",
                    if let Some(input) = node.input {
                        TypeMark { port_type: input }
                        ArrowRightIcon { class: "size-3" }
                    }
                    TypeMark { port_type: node.output }
                }
                div { class: "mt-1 flex h-7 items-center gap-2",
                    span {
                        "aria-hidden": "true",
                        class: "keycap-3d text-muted-foreground inline-flex size-6 shrink-0 items-center justify-center rounded-md",
                        {glyph_of(id)}
                    }
                    h3 { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        "{node.title}"
                    }
                    StatusMark { status: run.status, ms: node.run_ms }
                }
                div {
                    "data-canvas-control": "true",
                    class: "mt-1.5 flex h-8 items-center gap-2",
                    {widget_of(id, &params, is_locked, on_action)}
                }
                div { class: "mt-2 h-[46px] overflow-hidden",
                    {preview_of(id, &run, is_stale, is_retry_pressed, on_run)}
                }
            }
            if let Some(input) = node.input {
                InputPort {
                    id,
                    port_type: input,
                    place,
                    wires,
                    source_id,
                    is_locked,
                    on_action,
                }
            }
            span {
                "data-port": node.key,
                "aria-hidden": "true",
                style: "{output_style}",
                class: port_class,
                span { style: "{output_dot_style}", class: output_dot }
            }
        }
    }
}
