use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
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
    CHUNK_SIZE, EMBED_MODELS, EmbedModel, NODES, NodeId, NodeSpec, Params, PortType, TOP_K,
    node_of, type_word_of,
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

fn glyph_of(id: NodeId) -> AnyView {
    match id {
        NodeId::Load => view! { <FileTextIcon class="size-3.5" /> }.into_any(),
        NodeId::Split => view! { <ScissorsIcon class="size-3.5" /> }.into_any(),
        NodeId::Embed => view! { <CpuIcon class="size-3.5" /> }.into_any(),
        NodeId::Search => view! { <SearchIcon class="size-3.5" /> }.into_any(),
        NodeId::Answer => view! { <MessageSquareTextIcon class="size-3.5" /> }.into_any(),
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
fn TypeMark(port_type: PortType) -> impl IntoView {
    view! {
        <span class="flex items-center gap-1">
            <span
                aria-hidden="true"
                style=dot_style_of(port_type)
                class="size-1.5 rounded-full"
            ></span>
            {type_word_of(port_type)}
        </span>
    }
}

/// The ring closes over the time the node runs. It is drawn once per run and never loops.
#[component]
fn ProgressRing(ms: u64) -> impl IntoView {
    let ring_style = format!("transition-duration:{ms}ms");
    view! {
        <svg viewBox="0 0 16 16" aria-hidden="true" class="size-4 -rotate-90">
            <circle cx="8" cy="8" r="6" class="stroke-foreground/15 fill-none stroke-2"></circle>
            <circle
                cx="8"
                cy="8"
                r="6"
                pathLength="1"
                stroke-dasharray="1"
                style=ring_style
                class=RING
            ></circle>
        </svg>
    }
}

fn status_glyph_of(status: RunStatus, ms: u64) -> AnyView {
    match status {
        RunStatus::Running => view! { <ProgressRing ms=ms /> }.into_any(),
        RunStatus::Done => {
            view! { <CircleCheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        RunStatus::Cached => {
            view! { <Badge variant=BadgeVariant::Secondary>"Cached"</Badge> }.into_any()
        }
        RunStatus::Failed => {
            view! { <CircleXIcon class="text-destructive-ink size-4" /> }.into_any()
        }
        RunStatus::Skipped => {
            view! { <Badge variant=BadgeVariant::Outline>"Skipped"</Badge> }.into_any()
        }
        RunStatus::Idle => ().into_any(),
    }
}

#[component]
fn StatusMark(status: Signal<RunStatus>, ms: u64) -> impl IntoView {
    let swap_key = Signal::derive(move || status.get().key().to_string());
    view! {
        <span class="flex h-5 shrink-0 items-center">
            <Swap swap_key=swap_key>{move || status_glyph_of(status.get(), ms)}</Swap>
            <span class="sr-only">{move || status_word_of(status.get())}</span>
        </span>
    }
}

#[component]
fn SizeWidget(
    node: &'static NodeSpec,
    params: Signal<Params>,
    is_locked: Signal<bool>,
    on_action: Callback<GraphAction>,
) -> impl IntoView {
    let size = move || params.with(|params| params.chunk_size);
    let value = Signal::derive(move || {
        let chunk_size = size();
        vec![f64::from(chunk_size)]
    });
    let change = move |next: Vec<f64>| {
        let Some(first) = next.first() else {
            return;
        };
        let chunk_size = first.round() as u32;
        let change = ParamsChange::ChunkSize(chunk_size);
        on_action.run(GraphAction::ParamsChanged(change));
    };
    let thumb_label = format!("Chunk size of {}, in tokens", node.title);
    view! {
        <span class="text-muted-foreground shrink-0 text-xs">"Size"</span>
        <Slider
            value=value
            min=f64::from(CHUNK_SIZE.min)
            max=f64::from(CHUNK_SIZE.max)
            step=f64::from(CHUNK_SIZE.step)
            disabled=is_locked
            thumb_labels=vec![thumb_label]
            on_value_change=change
        />
        <span class="w-9 shrink-0 text-end text-xs tabular-nums">{size}</span>
    }
}

fn model_labels() -> Vec<ItemLabel> {
    let labels = EMBED_MODELS.iter().map(|model| {
        let value = model.value.value();
        ItemLabel::new(value.to_string(), model.label)
    });
    labels.collect()
}

fn model_item_of(model: &'static EmbedModel) -> impl IntoView + use<> {
    let value = model.value.value();
    view! { <SelectItem value=value>{model.label}</SelectItem> }
}

#[component]
fn ModelWidget(
    node: &'static NodeSpec,
    params: Signal<Params>,
    is_locked: Signal<bool>,
    on_action: Callback<GraphAction>,
) -> impl IntoView {
    let picked = Signal::derive(move || {
        let model = params.with(|params| params.model);
        Some(model.value().to_string())
    });
    let change = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = EMBED_MODELS
            .iter()
            .find(|model| model.value.value() == next);
        let Some(model) = found else {
            return;
        };
        let change = ParamsChange::Model(model.value);
        on_action.run(GraphAction::ParamsChanged(change));
    };
    let trigger_label = format!("Model of {}", node.title);
    // The list draws its items again each time it opens.
    let items = move || {
        let items = EMBED_MODELS.iter().map(model_item_of);
        items.collect_view()
    };
    view! {
        <Select items=model_labels() value=picked disabled=is_locked on_value_change=change>
            <SelectTrigger size=ControlSize::Sm attr:aria-label=trigger_label>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>{items}</SelectContent>
        </Select>
    }
}

#[component]
fn TopWidget(
    params: Signal<Params>,
    is_locked: Signal<bool>,
    on_action: Callback<GraphAction>,
) -> impl IntoView {
    let top_k = move || params.with(|params| params.top_k);
    let shown = Signal::derive(move || f64::from(top_k()));
    let cannot_lower = Signal::derive(move || {
        let is_lowest = top_k() <= TOP_K.min;
        is_locked.get() || is_lowest
    });
    let cannot_raise = Signal::derive(move || {
        let is_highest = top_k() >= TOP_K.max;
        is_locked.get() || is_highest
    });
    let lower = move |_: ev::MouseEvent| {
        let fewer = top_k().saturating_sub(1);
        let change = ParamsChange::TopK(fewer);
        on_action.run(GraphAction::ParamsChanged(change));
    };
    let raise = move |_: ev::MouseEvent| {
        let more = top_k() + 1;
        let change = ParamsChange::TopK(more);
        on_action.run(GraphAction::ParamsChanged(change));
    };
    view! {
        <span class="text-muted-foreground flex-1 text-xs">"Passages"</span>
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::IconSm
            attr:aria-label="One passage fewer"
            disabled=cannot_lower
            focusable_when_disabled=true
            on_click=lower
            class="size-6"
        >
            <MinusIcon class="size-3.5" />
        </Button>
        <output aria-label="Passages to keep" class="w-5 text-center text-xs font-medium">
            <MotionNumber value=shown />
        </output>
        <Button
            r#type="button"
            variant=ButtonVariant::Outline
            size=ButtonSize::IconSm
            attr:aria-label="One passage more"
            disabled=cannot_raise
            focusable_when_disabled=true
            on_click=raise
            class="size-6"
        >
            <PlusIcon class="size-3.5" />
        </Button>
    }
}

#[component]
fn PromptWidget(
    node: &'static NodeSpec,
    params: Signal<Params>,
    is_locked: Signal<bool>,
    on_action: Callback<GraphAction>,
) -> impl IntoView {
    let prompt = Signal::derive(move || params.with(|params| params.prompt.clone()));
    let change = move |text: String| {
        let change = ParamsChange::Prompt(text);
        on_action.run(GraphAction::ParamsChanged(change));
    };
    let field_label = format!("Question for {}", node.title);
    view! {
        <Input
            size=ControlSize::Sm
            value=prompt
            disabled=is_locked
            attr:autocomplete="off"
            attr:aria-label=field_label
            attr:placeholder="Ask the help center"
            on_value_change=change
        />
    }
}

/// The setting of each node, edited where it applies. Loading has nothing to set.
fn widget_of(
    node: &'static NodeSpec,
    params: Signal<Params>,
    is_locked: Signal<bool>,
    on_action: Callback<GraphAction>,
) -> AnyView {
    match node.id {
        NodeId::Split => view! {
            <SizeWidget node=node params=params is_locked=is_locked on_action=on_action />
        }
        .into_any(),
        NodeId::Embed => view! {
            <ModelWidget node=node params=params is_locked=is_locked on_action=on_action />
        }
        .into_any(),
        NodeId::Search => {
            view! { <TopWidget params=params is_locked=is_locked on_action=on_action /> }.into_any()
        }
        NodeId::Answer => view! {
            <PromptWidget node=node params=params is_locked=is_locked on_action=on_action />
        }
        .into_any(),
        NodeId::Load => view! {
            <span class="text-muted-foreground truncate text-xs">"Source · Help center"</span>
        }
        .into_any(),
    }
}

fn message_of(run: &NodeRun) -> String {
    run.message.clone().unwrap_or_default()
}

/// What the node last produced. A result older than its settings stays, dimmed, until the next
/// run.
fn preview_of(
    node: &'static NodeSpec,
    run: NodeRun,
    is_stale: bool,
    is_retry_pressed: Signal<bool>,
    on_run: Callback<()>,
) -> AnyView {
    if run.status == RunStatus::Running {
        return view! { <p class="text-muted-foreground text-xs">{node.working_line}</p> }
            .into_any();
    }
    if run.status == RunStatus::Failed {
        let retry_class = Signal::derive(move || {
            let pressed = pressed_quiet_of(is_retry_pressed.get());
            cn(&["h-6 shrink-0 px-2", pressed])
        });
        let retry = move |_: ev::MouseEvent| on_run.run(());
        return view! {
            <div class="flex items-start gap-2">
                <p class="text-destructive-ink line-clamp-2 min-w-0 flex-1 text-xs">
                    {message_of(&run)}
                </p>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    attr:data-canvas-control="true"
                    on_click=retry
                    class=retry_class
                >
                    "Retry"
                </Button>
            </div>
        }
        .into_any();
    }
    if run.status == RunStatus::Skipped {
        return view! { <p class="text-muted-foreground text-xs">{message_of(&run)}</p> }
            .into_any();
    }
    let Some(result) = run.result else {
        return view! { <p class="text-muted-foreground text-xs">"Not run yet"</p> }.into_any();
    };
    let tone = cn(&[
        "flex flex-col transition-opacity duration-200",
        stale_tone_of(is_stale),
    ]);
    let lines = result.lines.join(", ");
    view! {
        <div class=tone>
            <p class="text-[13px] leading-5 font-medium tabular-nums">
                {result.headline}
                {is_stale.then(|| view! { <span class="sr-only">", out of date"</span> })}
            </p>
            <p class="text-muted-foreground line-clamp-2 text-xs leading-4">{lines}</p>
        </div>
    }
    .into_any()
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
    node: &'static NodeSpec,
    port_type: PortType,
    place: Signal<NodePlace>,
    wires: Signal<Vec<Wire>>,
    source_id: Signal<Option<NodeId>>,
    is_locked: Signal<bool>,
    on_action: Callback<GraphAction>,
) -> impl IntoView {
    let id = node.id;
    let choose = move |next: String| {
        let others = NODES.iter().filter(|candidate| candidate.id != id);
        let mut found = others.filter(|candidate| candidate.key == next);
        if let Some(source) = found.next() {
            on_action.run(GraphAction::Connected {
                from: source.id,
                to: id,
            });
            return;
        }
        on_action.run(GraphAction::Disconnected { to: id });
    };
    let trigger_label = move || {
        let word = type_word_of(port_type);
        let source = source_word_of(source_id.get());
        format!("Input of {}: {word}. {source}", node.title)
    };
    let trigger_style = move || {
        let place = place.get();
        let Some(input) = place.input else {
            return String::new();
        };
        port_style_of(input, &place)
    };
    let picked = Signal::derive(move || {
        let Some(source) = source_id.get() else {
            return NOTHING.to_string();
        };
        node_of(source).key.to_string()
    });
    // Built inside the radio group, so the items see its context.
    let items = move || {
        let others = NODES.iter().filter(|candidate| candidate.id != id);
        let items = others.map(|candidate| {
            let from = candidate.id;
            let is_refused = Signal::derive(move || {
                let refusal = wires.with(|wires| refusal_of(wires, from, id));
                refusal.is_some()
            });
            view! {
                <DropdownMenuRadioItem value=candidate.key disabled=is_refused>
                    {candidate.title}
                    <DropdownMenuShortcut>{type_word_of(candidate.output)}</DropdownMenuShortcut>
                </DropdownMenuRadioItem>
            }
        });
        items.collect_view()
    };
    let trigger_class = cn(&[
        PORT,
        "focus-visible:ring-ring cursor-pointer focus-visible:ring-2",
    ]);
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger
                attr:data-canvas-control="true"
                disabled=is_locked
                attr:aria-label=trigger_label
                attr:style=trigger_style
                class=trigger_class
            >
                <span style=dot_style_of(port_type) class=DOT></span>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="min-w-60">
                <DropdownMenuLabel>"Feed " {node.title} " from"</DropdownMenuLabel>
                <DropdownMenuRadioGroup value=picked on_value_change=choose>
                    {items}
                    <DropdownMenuRadioItem value=NOTHING>"Nothing"</DropdownMenuRadioItem>
                </DropdownMenuRadioGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn spoken_of(node: &NodeSpec, status: RunStatus, source_id: Option<NodeId>) -> String {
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
    node: &'static NodeSpec,
    #[prop(into)] place: Signal<NodePlace>,
    #[prop(into)] run: Signal<NodeRun>,
    #[prop(into)] params: Signal<Params>,
    #[prop(into)] wires: Signal<Vec<Wire>>,
    #[prop(into)] source_id: Signal<Option<NodeId>>,
    #[prop(into)] signature: Signal<String>,
    #[prop(into)] aim: Signal<Aim>,
    #[prop(into)] is_output_held: Signal<bool>,
    #[prop(into)] is_locked: Signal<bool>,
    #[prop(into)] is_retry_pressed: Signal<bool>,
    on_action: Callback<GraphAction>,
    on_run: Callback<()>,
    on_reveal: Callback<NodeId>,
) -> impl IntoView {
    let id = node.id;
    let status = Signal::derive(move || run.with(|run| run.status));
    let label = move || spoken_of(node, status.get(), source_id.get());
    let card_style = move || {
        let rect = place.with(|place| place.rect);
        format!("transform:translate({}px, {}px)", rect.x, rect.y)
    };
    let card_class = move || {
        let status_ring = status_ring_of(status.get());
        let aim_ring = aim_ring_of(aim.get());
        cn(&[CARD, status_ring, aim_ring])
    };
    let preview = move || {
        let current = run.get();
        let is_stale = signature.with(|signature| current.signature.as_ref() != Some(signature));
        preview_of(node, current, is_stale, is_retry_pressed, on_run)
    };
    let input_port = node.input.map(|port_type| {
        view! {
            <InputPort
                node=node
                port_type=port_type
                place=place
                wires=wires
                source_id=source_id
                is_locked=is_locked
                on_action=on_action
            />
        }
    });
    let output_style = move || {
        let place = place.get();
        port_style_of(place.output, &place)
    };
    let output_dot = move || {
        let held = held_dot_of(is_output_held.get());
        cn(&[DOT, held])
    };
    view! {
        <div
            data-node=node.key
            role="group"
            aria-label=label
            style=card_style
            on:focusin=move |_| on_reveal.run(id)
            class="absolute top-0 left-0 h-[168px] w-[216px]"
        >
            <div class=card_class>
                <p class="text-muted-foreground flex h-5 items-center gap-1.5 text-[11px]">
                    {node.input.map(|port_type| view! { <TypeMark port_type=port_type /> })}
                    {node.input.map(|_| view! { <ArrowRightIcon class="size-3" /> })}
                    <TypeMark port_type=node.output />
                </p>
                <div class="mt-1 flex h-7 items-center gap-2">
                    <span
                        aria-hidden="true"
                        class="keycap-3d text-muted-foreground inline-flex size-6 shrink-0 items-center justify-center rounded-md"
                    >
                        {glyph_of(id)}
                    </span>
                    <h3 class="min-w-0 flex-1 truncate text-[13px] font-medium">{node.title}</h3>
                    <StatusMark status=status ms=node.run_ms />
                </div>
                <div data-canvas-control="true" class="mt-1.5 flex h-8 items-center gap-2">
                    {widget_of(node, params, is_locked, on_action)}
                </div>
                <div class="mt-2 h-[46px] overflow-hidden">{preview}</div>
            </div>
            {input_port}
            <span
                data-port=node.key
                aria-hidden="true"
                style=output_style
                class=cn(&[PORT, "cursor-crosshair"])
            >
                <span style=dot_style_of(node.output) class=output_dot></span>
            </span>
        </div>
    }
}
