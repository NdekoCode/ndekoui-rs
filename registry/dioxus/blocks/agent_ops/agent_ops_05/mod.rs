pub mod choices;
pub mod config_block;
pub mod data;
pub mod session;

use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::CheckIcon;

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::spinner::Spinner;

use self::choices::{Choice, EditorTiles, OptionSwitch};
use self::config_block::ConfigBlock;
use self::data::{
    Editor, EditorId, SERVER_TITLE, SERVER_URL, Scope, Snippet, SnippetLanguage, TOOL_COUNT,
    Transport, editor_of, scope_of, snippet_of, transport_of,
};
use self::session::{CONNECT_MS, Connection, InstallAction, session};

static TRANSPORTS: &[Choice] = &[
    (Transport::Remote.value(), "Remote"),
    (Transport::Local.value(), "Local"),
];

static SCOPES: &[Choice] = &[
    (Scope::Project.value(), "This project"),
    (Scope::Everywhere.value(), "Everywhere"),
];

const SECTION: &str = "bg-card dark:bg-foreground/[0.03] flex flex-col gap-4 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-shadow duration-300 ease-(--ease-out-strong)";

const STATUS: &str = "flex min-h-6 items-center gap-2 text-[13px] transition-colors duration-200";

/// The edge takes the colour of the editor the card waits for, and keeps
/// it once connected.
fn edge_of(is_lit: bool) -> &'static str {
    if is_lit {
        return "ring-2 ring-(--edge)";
    }
    "hairline-ring ring-border"
}

/// An editor with one list of servers has no project choice to offer.
fn shown_scope_of(editor: &Editor, scope: Scope) -> Scope {
    if editor.scope_note.is_some() {
        return Scope::Everywhere;
    }
    scope
}

fn idle_line_of(snippet: &Snippet, editor: &Editor) -> String {
    if snippet.language == SnippetLanguage::Bash {
        return "Copy the command and run it in a terminal".to_string();
    }
    if snippet.language == SnippetLanguage::Fields {
        return format!("Copy the values into the MCP settings of {}", editor.name);
    }
    format!("Copy the config into {}", snippet.label)
}

fn tools_word_of(count: u32) -> String {
    if count == 1 {
        return "1 tool".to_string();
    }
    format!("{count} tools")
}

fn status_line_of(connection: Connection, snippet: &Snippet, editor: &Editor) -> String {
    if connection == Connection::Waiting {
        return format!("Waiting for the first connection from {}", editor.name);
    }
    if connection == Connection::Connected {
        let tools = tools_word_of(TOOL_COUNT);
        return format!("Connected, {tools}");
    }
    idle_line_of(snippet, editor)
}

fn status_tone_of(connection: Connection) -> &'static str {
    if connection == Connection::Idle {
        return "text-muted-foreground";
    }
    "text-foreground"
}

/// Adding an MCP server to an editor: pick the editor and where the server
/// runs, copy the config it reads, and the card waits for the editor's
/// first connection.
#[component]
pub fn AgentOps05() -> Element {
    let session = use_session(session());
    let timeouts = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let editor = editor_of(state.editor_id);
    let scope = shown_scope_of(&editor, state.scope);
    let snippet = snippet_of(editor.id, state.transport, scope);
    let config_key = (editor.id, state.transport, scope);
    let connection = state.connection;
    let is_copied = connection != Connection::Idle;
    let is_waiting = connection == Connection::Waiting;
    let is_connected = connection == Connection::Connected;
    let has_scope_note = editor.scope_note.is_some();
    let scope_note = editor.scope_note.unwrap_or_default();
    let status_line = status_line_of(connection, &snippet, &editor);
    let edge_color = series_color_of(editor.series);
    let edge_style = format!("--edge:{edge_color}");
    let message = spoken_unless(is_autoplaying, &status_line);
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_copy_pressed = session.pressed() == Some("copy");
    let section_class = cn(&[SECTION, edge_of(is_copied)]);
    let status_class = cn(&[STATUS, status_tone_of(connection)]);
    let connection_key = format!("{connection:?}");
    let copied_text = snippet.copy_text.clone();
    let copy = move |_: ()| {
        let copied_text = copied_text.clone();
        spawn(async move {
            let has_written = write_text(copied_text).await;
            if !has_written {
                return;
            }
            session.act(InstallAction::Copied);
            let connect = move || session.act(InstallAction::Connected);
            timeouts.schedule(connect, u64::from(CONNECT_MS));
        });
    };
    let pick_editor = move |id: EditorId| session.act(InstallAction::Editor(id));
    let pick_transport = move |value: &'static str| {
        let picked = transport_of(value);
        session.act(InstallAction::Transport(picked));
    };
    let pick_scope = move |value: &'static str| {
        let picked = scope_of(value);
        session.act(InstallAction::Scope(picked));
    };

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full",
                div { class: "mx-auto flex max-w-2xl flex-col gap-5 p-4 @3xl:p-8",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        BrandTile { brand: BrandSlug::Mcp, size: BrandTileSize::Lg }
                        div { class: "flex min-w-40 flex-1 flex-col gap-0.5 leading-tight",
                            h1 { class: "text-lg font-semibold text-balance",
                                "Add {SERVER_TITLE} to your editor"
                            }
                            code { class: "text-muted-foreground truncate font-mono text-xs",
                                "{SERVER_URL}"
                            }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the install",
                        }
                    }

                    section {
                        aria_label: "Install",
                        style: edge_style,
                        class: section_class,
                        EditorTiles { value: editor.id, on_value_change: pick_editor }

                        div { class: "flex flex-col gap-2",
                            div { class: "flex flex-wrap items-center gap-2",
                                OptionSwitch {
                                    label: "Where the server runs",
                                    value: state.transport.value(),
                                    options: TRANSPORTS,
                                    on_value_change: pick_transport,
                                    class: "w-40",
                                }
                                OptionSwitch {
                                    label: "Where the editor uses it",
                                    value: scope.value(),
                                    options: SCOPES,
                                    is_disabled: has_scope_note,
                                    on_value_change: pick_scope,
                                    class: "w-52",
                                }
                            }
                            Fold { open: has_scope_note,
                                p { class: "text-muted-foreground text-xs", "{scope_note}" }
                            }
                        }

                        ConfigBlock {
                            config_key,
                            snippet,
                            is_copied,
                            is_copy_pressed,
                            on_copy: copy,
                        }

                        p { class: status_class,
                            Swap {
                                swap_key: connection_key,
                                class: "size-4 shrink-0",
                                if is_waiting {
                                    Spinner { label: "Waiting" }
                                }
                                if is_connected {
                                    CheckIcon { class: "text-success-foreground size-4" }
                                }
                                if !is_copied {
                                    span {
                                        "aria-hidden": "true",
                                        class: "bg-muted-foreground/40 m-auto size-1.5 rounded-full",
                                    }
                                }
                            }
                            Swap { swap_key: status_line.clone(), "{status_line}" }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
