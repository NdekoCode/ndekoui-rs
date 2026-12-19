use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ChevronDownIcon, Trash2Icon};
use ndekoui_leptos::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbSize, StatusOrbTone};
use crate::components::ui::switch::Switch;

use super::data::{Server, Tool};
use super::session::{ConnectionStatus, McpAction, ServerLive, enabled_count_of};

const STATUS_WORDS: [&str; 3] = ["Connected", "Token expired", "Reconnecting"];

const STATUS_WORD: &str = "hidden text-xs transition-colors duration-200 @md:block";

const REASON_WORD: &str = "font-medium transition-colors duration-200 @md:hidden";

const CHEVRON: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

const TOOL_ROW: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex flex-col gap-2 rounded-lg px-2.5 py-2 @xl:flex-row @xl:items-center @xl:gap-4";

const ASK_LABEL: &str =
    "flex cursor-pointer items-center gap-2 text-xs transition-opacity duration-200";

const FADE_IN: &str = "transition-opacity duration-200 starting:opacity-0";

const LOST_LINE: &str =
    "text-muted-foreground text-xs transition-opacity duration-200 starting:opacity-0";

/// What a row draws. A row that leaves keeps the last of it, as React's
/// leaving row keeps its last props.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownServer {
    pub server: Server,
    pub live: ServerLive,
    pub is_open: bool,
    pub is_removing: bool,
}

fn status_word_of(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Connected => "Connected",
        ConnectionStatus::Expired => "Token expired",
        ConnectionStatus::Reconnecting => "Reconnecting",
        ConnectionStatus::Restored => "Connected",
    }
}

fn status_words() -> Vec<String> {
    let words = STATUS_WORDS.map(String::from);
    Vec::from(words)
}

/// The key the reason line swaps on.
fn status_key_of(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Connected => "connected",
        ConnectionStatus::Expired => "expired",
        ConnectionStatus::Reconnecting => "reconnecting",
        ConnectionStatus::Restored => "restored",
    }
}

fn orb_tone_of(status: ConnectionStatus) -> StatusOrbTone {
    match status {
        ConnectionStatus::Connected => StatusOrbTone::Success,
        ConnectionStatus::Expired => StatusOrbTone::Error,
        ConnectionStatus::Reconnecting => StatusOrbTone::Loading,
        ConnectionStatus::Restored => StatusOrbTone::Success,
    }
}

fn word_tone_of(status: ConnectionStatus) -> &'static str {
    if status == ConnectionStatus::Expired {
        return "text-destructive-ink";
    }
    "text-muted-foreground"
}

fn reason_tone_of(status: ConnectionStatus) -> &'static str {
    if status == ConnectionStatus::Expired {
        return "text-destructive-ink";
    }
    "text-foreground"
}

fn reconnect_state_of(status: ConnectionStatus) -> MorphState {
    match status {
        ConnectionStatus::Connected => MorphState::Done,
        ConnectionStatus::Expired => MorphState::Idle,
        ConnectionStatus::Reconnecting => MorphState::Busy,
        ConnectionStatus::Restored => MorphState::Done,
    }
}

fn reconnect_labels() -> MorphLabels {
    MorphLabels::new("Reconnect", "Reconnecting", "Connected")
}

fn reason_line_of(status: ConnectionStatus) -> &'static str {
    match status {
        ConnectionStatus::Connected => "Signed in. The tools are back",
        ConnectionStatus::Expired => "The agent cannot use these tools until you sign in again",
        ConnectionStatus::Reconnecting => "Asking for a new token",
        ConnectionStatus::Restored => "Signed in. The tools are back",
    }
}

fn tools_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "tool on";
    }
    "tools on"
}

fn lost_line_of(count: usize) -> String {
    if count == 1 {
        return String::from("The agent loses its tool");
    }
    format!("The agent loses its {count} tools")
}

fn chevron_turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-180";
    }
    "rotate-0"
}

/// The look of a quiet control the demonstration presses.
fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07] text-foreground";
    }
    ""
}

fn toggle_label_of(name: &str, is_open: bool) -> String {
    if is_open {
        return format!("Hide the tools of {name}");
    }
    format!("Show the tools of {name}")
}

fn remove_variant_of(is_removing: bool) -> ButtonVariant {
    if is_removing {
        return ButtonVariant::Destructive;
    }
    ButtonVariant::Ghost
}

fn remove_class_of(is_removing: bool) -> &'static str {
    if is_removing {
        return "";
    }
    "text-destructive-ink"
}

fn remove_label_of(name: &str, is_removing: bool) -> String {
    if is_removing {
        return format!("Remove {name}");
    }
    String::from("Remove server")
}

fn ask_look_of(is_enabled: bool) -> &'static str {
    if is_enabled {
        return "";
    }
    "cursor-not-allowed opacity-50"
}

fn is_enabled_at(live: &ServerLive, index: usize) -> bool {
    let setting = live.tools.get(index);
    setting.is_some_and(|setting| setting.is_enabled)
}

fn asks_first_at(live: &ServerLive, index: usize) -> bool {
    let setting = live.tools.get(index);
    setting.is_some_and(|setting| setting.asks_first)
}

fn server_tile_of(brand: Option<BrandSlug>, name: String) -> AnyView {
    match brand {
        Some(brand) => view! { <BrandTile brand=brand size=BrandTileSize::Lg /> }.into_any(),
        None => view! { <MeshTile seed=name size=MeshTileSize::Lg /> }.into_any(),
    }
}

#[component]
fn ToolRow(
    server_id: StoredValue<String>,
    tool: Tool,
    #[prop(into)] is_enabled: Signal<bool>,
    #[prop(into)] asks_first: Signal<bool>,
    on_action: Callback<McpAction>,
) -> impl IntoView {
    let is_ask_disabled = Signal::derive(move || !is_enabled.get());
    let set_enabled = Callback::new(move |is_enabled: bool| {
        let id = server_id.get_value();
        on_action.run(McpAction::ToolEnabled {
            id,
            tool: tool.name,
            is_enabled,
        });
    });
    let set_asks_first = Callback::new(move |asks_first: bool| {
        let id = server_id.get_value();
        on_action.run(McpAction::ToolAsks {
            id,
            tool: tool.name,
            asks_first,
        });
    });
    let ask_class = move || cn(&[ASK_LABEL, ask_look_of(is_enabled.get())]);
    let enabled_label = format!("Let the agent use {}", tool.name);
    let ask_label = format!("Ask first before {}", tool.name);

    view! {
        <li class=TOOL_ROW>
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="flex flex-wrap items-center gap-2">
                    <code class="font-mono text-xs">{tool.name}</code>
                    <Chip color=tool.access.color()>{tool.access.word()}</Chip>
                </p>
                <p class="text-muted-foreground text-xs">{tool.summary}</p>
            </div>
            <div class="flex shrink-0 items-center gap-4">
                <label class="flex cursor-pointer items-center gap-2 text-xs">
                    <Switch
                        checked=is_enabled
                        on_checked_change=set_enabled
                        attr:aria-label=enabled_label
                    />
                    "Enabled"
                </label>
                <label class=ask_class>
                    <Switch
                        checked=asks_first
                        disabled=is_ask_disabled
                        on_checked_change=set_asks_first
                        attr:aria-label=ask_label
                    />
                    "Ask first"
                </label>
            </div>
        </li>
    }
}

/// The status in words on wide rows, as a light on every row.
#[component]
fn StatusMark(#[prop(into)] status: Signal<ConnectionStatus>) -> impl IntoView {
    let word = Signal::derive(move || status_word_of(status.get()).to_string());
    let word_class = move || cn(&[STATUS_WORD, word_tone_of(status.get())]);
    let tone = Signal::derive(move || orb_tone_of(status.get()));

    view! {
        <div class="flex shrink-0 items-center gap-2">
            <span class=word_class>
                <WordRoll text=word labels=status_words() />
            </span>
            <StatusOrb tone=tone size=StatusOrbSize::Sm />
            <span class="sr-only @md:hidden">{move || word.get()}</span>
        </div>
    }
}

/// Why a server needs a person, and the button that signs it in again.
#[component]
fn AttentionFold(
    #[prop(into)] status: Signal<ConnectionStatus>,
    #[prop(into)] is_reconnect_pressed: Signal<bool>,
    on_reconnect: Callback<()>,
) -> impl IntoView {
    let needs_attention = Signal::derive(move || status.get() != ConnectionStatus::Connected);
    let word_class = move || cn(&[REASON_WORD, reason_tone_of(status.get())]);
    let word_line = move || format!("{}. ", status_word_of(status.get()));
    let reason_key = Signal::derive(move || status_key_of(status.get()).to_string());
    let reason = move || reason_line_of(status.get());
    let morph_state = Signal::derive(move || reconnect_state_of(status.get()));
    let reconnect_class = Signal::derive(move || {
        let is_pressed = is_reconnect_pressed.get();
        pressed_quiet_of(is_pressed).to_string()
    });

    view! {
        <Fold open=needs_attention class="ps-10">
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2 pt-2">
                <p class="min-w-0 flex-1 text-xs">
                    <span class=word_class>{word_line}</span>
                    <span class="text-muted-foreground">
                        <Swap swap_key=reason_key>{reason}</Swap>
                    </span>
                </p>
                <MorphButton
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    state=morph_state
                    labels=reconnect_labels()
                    on_click=move |_| on_reconnect.run(())
                    class=reconnect_class
                />
            </div>
        </Fold>
    }
}

/// The server's tools, each with its two switches, and the two-step
/// remove.
#[component]
fn ToolsPanel(
    server_id: StoredValue<String>,
    name: String,
    tools: &'static [Tool],
    panel_id: String,
    #[prop(into)] live: Signal<ServerLive>,
    #[prop(into)] is_open: Signal<bool>,
    #[prop(into)] is_removing: Signal<bool>,
    on_action: Callback<McpAction>,
) -> impl IntoView {
    let tool_count = tools.len();
    let list_label = format!("Tools of {name}");
    let remove_label = Signal::derive(move || remove_label_of(&name, is_removing.get()));
    let remove_variant = Signal::derive(move || remove_variant_of(is_removing.get()));
    let remove_class = Signal::derive(move || remove_class_of(is_removing.get()).to_string());
    let remove_step = move |_: ev::MouseEvent| {
        let id = server_id.get_value();
        if is_removing.get_untracked() {
            on_action.run(McpAction::Removed(id));
            return;
        }
        on_action.run(McpAction::RemoveAsked(id));
    };
    let tool_rows = move || {
        let rows = tools.iter().enumerate();
        let rows = rows.map(|(index, tool)| {
            let is_enabled = Signal::derive(move || live.with(|live| is_enabled_at(live, index)));
            let asks_first = Signal::derive(move || live.with(|live| asks_first_at(live, index)));
            view! {
                <ToolRow
                    server_id=server_id
                    tool=*tool
                    is_enabled=is_enabled
                    asks_first=asks_first
                    on_action=on_action
                />
            }
        });
        rows.collect_view()
    };

    view! {
        <Fold open=is_open id=panel_id class="ps-10">
            <ul aria-label=list_label class="flex flex-col gap-1 pt-2">
                {tool_rows}
            </ul>
            <div class="flex flex-wrap items-center gap-x-3 gap-y-2 pt-2">
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    variant=remove_variant
                    on_click=remove_step
                    class=remove_class
                >
                    <Trash2Icon />
                    <Swap swap_key=remove_label>{move || remove_label.get()}</Swap>
                </Button>
                <Show when=move || is_removing.get()>
                    <Button
                        r#type="button"
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Ghost
                        on_click=move |_| on_action.run(McpAction::RemoveCancelled)
                        class=FADE_IN
                    >
                        "Keep it"
                    </Button>
                    <p class=LOST_LINE>
                        {lost_line_of(tool_count)}
                    </p>
                </Show>
            </div>
        </Fold>
    }
}

/// A server: its mark, how many tools it lets the agent use, its status,
/// the reason and the fix when it needs a person, and its tools folded
/// under it.
#[component]
pub fn ServerRow(
    #[prop(into)] shown: Signal<ShownServer>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_action: Callback<McpAction>,
    on_reconnect: Callback<String>,
) -> impl IntoView {
    let panel_id = StoredValue::new(use_id());
    let server = shown.with_untracked(|shown| shown.server.clone());
    let server_id = StoredValue::new(server.id.clone());
    let name = StoredValue::new(server.name.clone());
    let live = Memo::new(move |_| shown.with(|shown| shown.live.clone()));
    let is_open = Memo::new(move |_| shown.with(|shown| shown.is_open));
    let is_removing = Memo::new(move |_| shown.with(|shown| shown.is_removing));
    let status = Memo::new(move |_| live.with(|live| live.status));
    let enabled_count = Signal::derive(move || live.with(enabled_count_of) as f64);
    let tool_count = server.tools.len();
    let tools_word = tools_word_of(tool_count);
    let tools_line = format!("of {tool_count} {tools_word}");
    let toggle_control = format!("toggle-{}", server.id);
    let reconnect_control = format!("reconnect-{}", server.id);
    let is_reconnect_pressed = Signal::derive(move || {
        let current = pressed.get();
        current == Some(reconnect_control.as_str())
    });
    let toggle_class = move || {
        let current = pressed.get();
        let is_toggle_pressed = current == Some(toggle_control.as_str());
        cn(&["text-muted-foreground", pressed_quiet_of(is_toggle_pressed)])
    };
    let toggle_label = move || name.with_value(|name| toggle_label_of(name, is_open.get()));
    let aria_expanded = move || is_open.get().to_string();
    let chevron_class = move || cn(&[CHEVRON, chevron_turn_of(is_open.get())]);
    let toggle = move |_: ev::MouseEvent| on_action.run(McpAction::Toggled(server_id.get_value()));
    let reconnect = Callback::new(move |_: ()| on_reconnect.run(server_id.get_value()));
    let address = server.address.clone().map(|address| {
        view! { <code class="min-w-0 truncate ps-1 font-mono">{address}</code> }
    });
    let tile = server_tile_of(server.brand, server.name.clone());

    view! {
        <div class="flex flex-col px-2 py-2.5">
            <div class="flex items-center gap-3">
                {tile}
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <p class="flex flex-wrap items-center gap-x-2 gap-y-0.5">
                        <span class="text-[13px] leading-5 font-medium">{name.get_value()}</span>
                        <Badge variant=BadgeVariant::Secondary>{server.transport.word()}</Badge>
                    </p>
                    <p class="text-muted-foreground flex min-w-0 items-center gap-1 text-xs">
                        <MotionNumber value=enabled_count />
                        <span class="shrink-0">{tools_line}</span>
                        {address}
                    </p>
                </div>
                <StatusMark status=status />
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-expanded=aria_expanded
                    attr:aria-controls=panel_id.get_value()
                    attr:aria-label=toggle_label
                    on_click=toggle
                    class=Signal::derive(toggle_class)
                >
                    <ChevronDownIcon class=Signal::derive(chevron_class) />
                </Button>
            </div>
            <AttentionFold
                status=status
                is_reconnect_pressed=is_reconnect_pressed
                on_reconnect=reconnect
            />
            <ToolsPanel
                server_id=server_id
                name=name.get_value()
                tools=server.tools
                panel_id=panel_id.get_value()
                live=live
                is_open=is_open
                is_removing=is_removing
                on_action=on_action
            />
        </div>
    }
}
