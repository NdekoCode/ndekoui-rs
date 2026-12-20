pub mod choices;
pub mod config_block;
pub mod data;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::CheckIcon;
use ndekoui_leptos::motion::PresenceList;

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

/// The item of the row `key`: the latest while it is in the list, the last
/// one while it leaves.
fn item_in<K, T>(list: &PresenceList<K, T>, key: &K) -> Option<T>
where
    K: Clone + PartialEq + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
{
    let rows = list.rows();
    let row = rows.into_iter().find(|row| row.key == *key);
    row.map(|row| row.item)
}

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

fn status_glyph_of(connection: Connection) -> AnyView {
    match connection {
        Connection::Waiting => view! { <Spinner label="Waiting" /> }.into_any(),
        Connection::Connected => {
            view! { <CheckIcon class="text-success-foreground size-4" /> }.into_any()
        }
        Connection::Idle => view! {
            <span
                aria-hidden="true"
                class="bg-muted-foreground/40 m-auto size-1.5 rounded-full"
            ></span>
        }
        .into_any(),
    }
}

/// Adding an MCP server to an editor: pick the editor and where the server
/// runs, copy the config it reads, and the card waits for the editor's
/// first connection.
#[component]
pub fn AgentOps05() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let editor = Memo::new(move |_| state.with(|state| editor_of(state.editor_id)));
    let transport = Memo::new(move |_| state.with(|state| state.transport));
    let connection = Memo::new(move |_| state.with(|state| state.connection));
    let scope = Memo::new(move |_| {
        let chosen = state.with(|state| state.scope);
        editor.with(|editor| shown_scope_of(editor, chosen))
    });
    let editor_id = Signal::derive(move || editor.get().id);
    let snippet = Memo::new(move |_| snippet_of(editor_id.get(), transport.get(), scope.get()));
    let config_key = Signal::derive(move || (editor_id.get(), transport.get(), scope.get()));
    let is_copied = Signal::derive(move || connection.get() != Connection::Idle);
    let has_scope_note = Signal::derive(move || editor.get().scope_note.is_some());
    let scope_note = move || editor.get().scope_note;
    let status_line = Memo::new(move |_| {
        let current = editor.get();
        let current_connection = connection.get();
        snippet.with(|snippet| status_line_of(current_connection, snippet, &current))
    });
    let edge_style = move || {
        let color = series_color_of(editor.get().series);
        format!("--edge:{color}")
    };
    let section_class = move || cn(&[SECTION, edge_of(is_copied.get())]);
    let status_class = move || cn(&[STATUS, status_tone_of(connection.get())]);
    let message = Signal::derive(move || {
        let line = status_line.get();
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let is_copy_pressed = Signal::derive(move || pressed.get() == Some("copy"));
    let transport_value = Signal::derive(move || transport.get().value());
    let scope_value = Signal::derive(move || scope.get().value());
    let connection_key = Signal::derive(move || format!("{:?}", connection.get()));
    let copy = Callback::new(move |_: ()| {
        let copied_text = snippet.with_untracked(|snippet| snippet.copy_text.clone());
        spawn_local(async move {
            let has_written = write_text(&copied_text).await;
            if !has_written {
                return;
            }
            act.run(InstallAction::Copied);
            let connect = move || act.run(InstallAction::Connected);
            timeouts.schedule(connect, u64::from(CONNECT_MS));
        });
    });
    let pick_editor = Callback::new(move |id: EditorId| act.run(InstallAction::Editor(id)));
    let pick_transport = Callback::new(move |value: &'static str| {
        let picked = transport_of(value);
        act.run(InstallAction::Transport(picked));
    });
    let pick_scope = Callback::new(move |value: &'static str| {
        let picked = scope_of(value);
        act.run(InstallAction::Scope(picked));
    });

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full"
            >
                <div class="mx-auto flex max-w-2xl flex-col gap-5 p-4 @3xl:p-8">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <BrandTile brand=BrandSlug::Mcp size=BrandTileSize::Lg />
                        <div class="flex min-w-40 flex-1 flex-col gap-0.5 leading-tight">
                            <h1 class="text-lg font-semibold text-balance">
                                "Add " {SERVER_TITLE} " to your editor"
                            </h1>
                            <code class="text-muted-foreground truncate font-mono text-xs">
                                {SERVER_URL}
                            </code>
                        </div>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the install"
                        />
                    </header>

                    <section aria-label="Install" style=edge_style class=section_class>
                        <EditorTiles value=editor_id on_value_change=pick_editor />

                        <div class="flex flex-col gap-2">
                            <div class="flex flex-wrap items-center gap-2">
                                <OptionSwitch
                                    label="Where the server runs"
                                    value=transport_value
                                    options=TRANSPORTS
                                    on_value_change=pick_transport
                                    class="w-40"
                                />
                                <OptionSwitch
                                    label="Where the editor uses it"
                                    value=scope_value
                                    options=SCOPES
                                    is_disabled=has_scope_note
                                    on_value_change=pick_scope
                                    class="w-52"
                                />
                            </div>
                            <Fold open=has_scope_note>
                                <p class="text-muted-foreground text-xs">{scope_note}</p>
                            </Fold>
                        </div>

                        <ConfigBlock
                            config_key=config_key
                            snippet=snippet
                            is_copied=is_copied
                            is_copy_pressed=is_copy_pressed
                            on_copy=copy
                        />

                        <p class=status_class>
                            <Swap swap_key=connection_key class="size-4 shrink-0">
                                {status_glyph_of(connection.get_untracked())}
                            </Swap>
                            <Swap swap_key=status_line>{status_line.get_untracked()}</Swap>
                        </p>
                    </section>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
