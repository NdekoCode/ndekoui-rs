use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronDownIcon, Trash2Icon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::core::motion_number::MotionNumber;
use crate::components::core::word_roll::WordRoll;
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
use super::session::{ConnectionStatus, McpAction, ServerLive, ToolSetting, enabled_count_of};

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

#[component]
fn ToolRow(
    server_id: String,
    tool: Tool,
    setting: ToolSetting,
    on_action: EventHandler<McpAction>,
) -> Element {
    let enabled_id = server_id.clone();
    let set_enabled = move |is_enabled: bool| {
        on_action.call(McpAction::ToolEnabled {
            id: enabled_id.clone(),
            tool: tool.name,
            is_enabled,
        });
    };
    let set_asks_first = move |asks_first: bool| {
        on_action.call(McpAction::ToolAsks {
            id: server_id.clone(),
            tool: tool.name,
            asks_first,
        });
    };
    let ask_class = cn(&[ASK_LABEL, ask_look_of(setting.is_enabled)]);
    let enabled_label = format!("Let the agent use {}", tool.name);
    let ask_label = format!("Ask first before {}", tool.name);

    rsx! {
        li { class: TOOL_ROW,
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "flex flex-wrap items-center gap-2",
                    code { class: "font-mono text-xs", "{tool.name}" }
                    Chip { color: tool.access.color(), "{tool.access.word()}" }
                }
                p { class: "text-muted-foreground text-xs", "{tool.summary}" }
            }
            div { class: "flex shrink-0 items-center gap-4",
                label { class: "flex cursor-pointer items-center gap-2 text-xs",
                    Switch {
                        checked: setting.is_enabled,
                        on_checked_change: set_enabled,
                        aria_label: enabled_label,
                    }
                    "Enabled"
                }
                label { class: ask_class,
                    Switch {
                        checked: setting.asks_first,
                        disabled: !setting.is_enabled,
                        on_checked_change: set_asks_first,
                        aria_label: ask_label,
                    }
                    "Ask first"
                }
            }
        }
    }
}

/// A server: its mark, how many tools it lets the agent use, its status,
/// the reason and the fix when it needs a person, and its tools folded
/// under it.
#[component]
pub fn ServerRow(
    shown: ShownServer,
    #[props(!optional)] pressed: Option<&'static str>,
    on_action: EventHandler<McpAction>,
    on_reconnect: EventHandler<String>,
) -> Element {
    let panel_id = use_id();
    let server = shown.server;
    let live = shown.live;
    let is_open = shown.is_open;
    let is_removing = shown.is_removing;
    let status = live.status;
    let enabled_count = enabled_count_of(&live) as f64;
    let tool_count = server.tools.len();
    let tools_word = tools_word_of(tool_count);
    let tools_line = format!("of {tool_count} {tools_word}");
    let needs_attention = status != ConnectionStatus::Connected;
    let toggle_control = format!("toggle-{}", server.id);
    let reconnect_control = format!("reconnect-{}", server.id);
    let is_toggle_pressed = pressed == Some(toggle_control.as_str());
    let is_reconnect_pressed = pressed == Some(reconnect_control.as_str());
    let toggle_class = cn(&["text-muted-foreground", pressed_quiet_of(is_toggle_pressed)]);
    let chevron_class = cn(&[CHEVRON, chevron_turn_of(is_open)]);
    let toggle_label = toggle_label_of(&server.name, is_open);
    let word = status_word_of(status);
    let word_class = cn(&[STATUS_WORD, word_tone_of(status)]);
    let reason_class = cn(&[REASON_WORD, reason_tone_of(status)]);
    let reason = reason_line_of(status);
    let remove_label = remove_label_of(&server.name, is_removing);
    let list_label = format!("Tools of {}", server.name);
    let lost_line = lost_line_of(tool_count);
    let toggle_id = server.id.clone();
    let reconnect_id = server.id.clone();
    let remove_id = server.id.clone();
    let remove_step = move |_: MouseEvent| {
        let id = remove_id.clone();
        if is_removing {
            on_action.call(McpAction::Removed(id));
            return;
        }
        on_action.call(McpAction::RemoveAsked(id));
    };
    let settings = server.tools.iter().zip(live.tools.iter());

    rsx! {
        div { class: "flex flex-col px-2 py-2.5",
            div { class: "flex items-center gap-3",
                if let Some(brand) = server.brand {
                    BrandTile { brand, size: BrandTileSize::Lg }
                } else {
                    MeshTile { seed: server.name.clone(), size: MeshTileSize::Lg }
                }
                div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    p { class: "flex flex-wrap items-center gap-x-2 gap-y-0.5",
                        span { class: "text-[13px] leading-5 font-medium", "{server.name}" }
                        Badge { variant: BadgeVariant::Secondary, "{server.transport.word()}" }
                    }
                    p { class: "text-muted-foreground flex min-w-0 items-center gap-1 text-xs",
                        MotionNumber { value: enabled_count }
                        span { class: "shrink-0", "{tools_line}" }
                        if let Some(address) = &server.address {
                            code { class: "min-w-0 truncate ps-1 font-mono", "{address}" }
                        }
                    }
                }
                div { class: "flex shrink-0 items-center gap-2",
                    span { class: word_class,
                        WordRoll { text: word, labels: status_words() }
                    }
                    StatusOrb { tone: orb_tone_of(status), size: StatusOrbSize::Sm }
                    span { class: "sr-only @md:hidden", "{word}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_expanded: "{is_open}",
                    aria_controls: "{panel_id}",
                    aria_label: toggle_label,
                    onclick: move |_| on_action.call(McpAction::Toggled(toggle_id.clone())),
                    class: toggle_class,
                    ChevronDownIcon { class: chevron_class }
                }
            }

            Fold { open: needs_attention, class: "ps-10",
                div { class: "flex flex-wrap items-center gap-x-3 gap-y-2 pt-2",
                    p { class: "min-w-0 flex-1 text-xs",
                        span { class: reason_class, "{word}. " }
                        span { class: "text-muted-foreground",
                            Swap { swap_key: status_key_of(status), "{reason}" }
                        }
                    }
                    MorphButton {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Outline,
                        state: reconnect_state_of(status),
                        labels: reconnect_labels(),
                        onclick: move |_| on_reconnect.call(reconnect_id.clone()),
                        class: pressed_quiet_of(is_reconnect_pressed),
                    }
                }
            }

            Fold { open: is_open, id: panel_id.clone(), class: "ps-10",
                ul { aria_label: list_label, class: "flex flex-col gap-1 pt-2",
                    for (tool, setting) in settings {
                        ToolRow {
                            key: "{tool.name}",
                            server_id: server.id.clone(),
                            tool: *tool,
                            setting: *setting,
                            on_action,
                        }
                    }
                }
                div { class: "flex flex-wrap items-center gap-x-3 gap-y-2 pt-2",
                    Button {
                        r#type: "button",
                        size: ButtonSize::Sm,
                        variant: remove_variant_of(is_removing),
                        onclick: remove_step,
                        class: remove_class_of(is_removing),
                        Trash2Icon {}
                        Swap { swap_key: remove_label.clone(), "{remove_label}" }
                    }
                    if is_removing {
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| on_action.call(McpAction::RemoveCancelled),
                            class: FADE_IN,
                            "Keep it"
                        }
                        p { class: LOST_LINE, "{lost_line}" }
                    }
                }
            }
        }
    }
}
