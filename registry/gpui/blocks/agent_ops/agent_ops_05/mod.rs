pub mod choices;
pub mod config_block;
pub mod data;
pub mod session;

use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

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

fn section_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .transition(Moves::SHADOW, 300, Curve::OutStrong)
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn status_look() -> Look {
    Look::new()
        .flex()
        .min_h_6()
        .items_center()
        .gap_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 200, Curve::Default)
}

fn edge_of(is_lit: bool) -> Look {
    if is_lit {
        return Look::new().using(|look, vars| look.ring(px(2.0), vars.color("edge")));
    }
    Look::new().ring(theme().hairline, theme().border)
}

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

fn status_tone_of(connection: Connection) -> Look {
    if connection == Connection::Idle {
        return Look::new().text_color(theme().muted_foreground);
    }
    Look::new().text_color(theme().foreground)
}

pub struct AgentOps05 {
    key: Key,
}

component!(AgentOps05);
ndekoui_gpui::default_new!(AgentOps05);

#[allow(dead_code)]
impl AgentOps05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AgentOps05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(window, cx, session());
        let timeouts = use_timeouts(window, cx);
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
        let edge_style = Look::new().var("edge", edge_color);
        let message = spoken_unless(is_autoplaying, &status_line).to_string();
        let can_replay = session.is_finished() && !is_autoplaying;
        let is_copy_pressed = session.pressed() == Some("copy");
        let own_section_look = cn([section_look(), edge_of(is_copied)]);
        let own_status_look = cn([status_look(), status_tone_of(connection)]);
        let connection_key = format!("{connection:?}");
        let copied_text = snippet.copy_text.clone();
        let copy = {
            let session = session.clone();
            move |_: ()| {
                let copied_text = copied_text.clone();
                spawn({
                    let session = session.clone();
                    let timeouts = timeouts.clone();
                    async move {
                        let has_written = write_text(copied_text).await;
                        if !has_written {
                            return;
                        }
                        session.act(InstallAction::Copied);
                        let connect = move || session.act(InstallAction::Connected);
                        timeouts.schedule(connect, u64::from(CONNECT_MS));
                    }
                });
            }
        };
        let pick_editor = {
            let session = session.clone();
            move |id: EditorId| session.act(InstallAction::Editor(id))
        };
        let pick_transport = {
            let session = session.clone();
            move |value: &'static str| {
                let picked = transport_of(value);
                session.act(InstallAction::Transport(picked));
            }
        };
        let pick_scope = {
            let session = session.clone();
            move |value: &'static str| {
                let picked = scope_of(value);
                session.act(InstallAction::Scope(picked));
            }
        };

        ClockGate::new().is_active(session.is_in_view()).child(
            div()
                .look(
                    Look::new()
                        .bg(theme().background)
                        .text_color(theme().foreground)
                        .container()
                        .min_h(vh(100.0))
                        .w_full(),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .mx_auto()
                                .flex()
                                .max_w(rems(42.0))
                                .flex_col()
                                .gap_5()
                                .p_4()
                                .at_container(px(768.0), |look| look.p_8()),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_x_3()
                                        .gap_y_2(),
                                )
                                .child(
                                    BrandTile::new()
                                        .brand(BrandSlug::Mcp)
                                        .size(BrandTileSize::Lg),
                                )
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_40()
                                                .flex_1()
                                                .flex_col()
                                                .gap_0p5()
                                                .line_height(relative(1.25)),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_lg()
                                                        .line_height(rems(1.75))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .balance(),
                                                )
                                                .child(format!(
                                                    "Add {SERVER_TITLE} to your editor"
                                                )),
                                        )
                                        .child(
                                            div()
                                                .look(cn([
                                                    Look::new().font_family(MONO),
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .truncate()
                                                        .font_family(MONO)
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                ]))
                                                .child(SERVER_URL),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay({
                                            let session = session.clone();
                                            move |_| session.restart()
                                        })
                                        .label("Replay the install"),
                                ),
                        )
                        .child(
                            div()
                                .look(cn([edge_style, own_section_look]))
                                .role(Role::Region)
                                .aria_label("Install")
                                .child(EditorTiles::new(editor.id).on_value_change(pick_editor))
                                .child(
                                    div()
                                        .look(Look::new().flex().flex_col().gap_2())
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .gap_2(),
                                                )
                                                .child(
                                                    OptionSwitch::new(TRANSPORTS)
                                                        .look(Look::new().w_40())
                                                        .label("Where the server runs")
                                                        .value(state.transport.value())
                                                        .on_value_change(pick_transport),
                                                )
                                                .child(
                                                    OptionSwitch::new(SCOPES)
                                                        .look(Look::new().w(rems(13.0)))
                                                        .label("Where the editor uses it")
                                                        .value(scope.value())
                                                        .is_disabled(has_scope_note)
                                                        .on_value_change(pick_scope),
                                                ),
                                        )
                                        .child(
                                            Fold::new().open(has_scope_note).child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(scope_note),
                                            ),
                                        ),
                                )
                                .child(
                                    ConfigBlock::new(config_key, snippet)
                                        .is_copied(is_copied)
                                        .is_copy_pressed(is_copy_pressed)
                                        .on_copy(copy),
                                )
                                .child(
                                    div()
                                        .look(own_status_look)
                                        .child(
                                            Swap::new()
                                                .look(Look::new().size_4().flex_shrink_0())
                                                .swap_key(connection_key)
                                                .content(move || {
                                                    Roots::new()
                                                        .when(is_waiting, |parent| {
                                                            parent.child(
                                                                Spinner::new().label("Waiting"),
                                                            )
                                                        })
                                                        .when(is_connected, |parent| {
                                                            parent.child(
                                                                CheckIcon::new().look(
                                                                    Look::new()
                                                                        .text_color(
                                                                            theme()
                                                                                .success_foreground,
                                                                        )
                                                                        .size_4(),
                                                                ),
                                                            )
                                                        })
                                                        .when(!is_copied, |parent| {
                                                            parent.child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .bg(theme()
                                                                                .muted_foreground
                                                                                .opacity(0.4))
                                                                            .m_auto()
                                                                            .size_1p5()
                                                                            .rounded_full(),
                                                                    )
                                                                    .data("aria-hidden", true),
                                                            )
                                                        })
                                                }),
                                        )
                                        .child(
                                            Swap::new()
                                                .swap_key(status_line.clone())
                                                .content(move || status_line.clone()),
                                        ),
                                ),
                        ),
                )
                .child(LiveRegion::new().message(message))
                .child(session.probe()),
        )
    }
}
