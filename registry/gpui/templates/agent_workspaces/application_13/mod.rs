pub mod data;
pub mod glyph_field;
pub mod prompt_box;
pub mod prompt_keys;
pub mod recent_runs;
pub mod session;
pub mod session_sidebar;
pub mod suggestions;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::MenuIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{Attachment, BRAND_NAME, ModeId, ModelId};
use self::glyph_field::GlyphField;
use self::prompt_box::PromptBox;
use self::recent_runs::RecentRuns;
use self::session::{Decision, RUN_MS, START_MS, StartAction, sent_run_id_of, session};
use self::session_sidebar::SessionSidebar;
use self::suggestions::Suggestions;

const SHEET_BELOW_REM: f64 = 48.0;

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .relative()
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(768.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn focus_prompt_at_end() {
    page::caret_at_end_on("[data-prompt-field]");
}

fn run_selector_of(id: &str) -> String {
    format!("[data-run=\"{id}\"]")
}

pub struct Application13 {
    key: Key,
}

component!(Application13);
ndekoui_gpui::default_new!(Application13);

#[allow(dead_code)]
impl Application13 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Application13 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let config = session();
        let session = use_session(window, cx, config);
        let timeouts = use_timeouts(window, cx);
        let narrow = use_is_narrow(window, cx, SHEET_BELOW_REM);
        let state = session.state();
        let pressed = session.pressed();
        let is_in_view = session.is_in_view();
        let is_autoplaying = session.is_autoplaying();
        let is_finished = session.is_finished();
        let is_narrow = narrow.is_narrow();
        let is_sidebar_shown = is_narrow && state.is_sidebar_open;
        let can_replay = is_finished && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let send = {
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |()| {
                let current = session.state();
                session.act(StartAction::Sent);
                let is_empty = current.draft.trim().is_empty();
                if is_empty {
                    return;
                }
                let id = sent_run_id_of(current.sent_count + 1);
                let finished_id = id.clone();
                let ends_after = START_MS + RUN_MS;
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(StartAction::RunStarted(id))
                    },
                    START_MS,
                );
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(StartAction::RunFinished(finished_id))
                    },
                    ends_after,
                );
            }
        };
        let close_sidebar = {
            let session = session.clone();
            move |()| {
                session.act(StartAction::Sidebar(false));
                page::focus_on("[data-sidebar-open]");
            }
        };
        let open_sidebar = {
            let session = session.clone();
            move |_: ClickEvent| {
                session.act(StartAction::Sidebar(true));
                page::focus_on("[data-sheet-close=\"sessions\"]");
            }
        };
        let fill_prompt = {
            let is_sidebar_shown = is_sidebar_shown.clone();
            let session = session.clone();
            move |prompt: String| {
                session.act(StartAction::Picked(prompt));
                if is_sidebar_shown {
                    session.act(StartAction::Sidebar(false));
                }
                focus_prompt_at_end();
            }
        };
        let start_new_session = {
            let fill_prompt = fill_prompt.clone();
            move |()| fill_prompt(String::new())
        };
        let decide = {
            let session = session.clone();
            move |(id, decision): (String, Decision)| {
                session.act(StartAction::Decided(id.clone(), decision));
                page::focus_on(&run_selector_of(&id));
                if decision == Decision::Denied {
                    return;
                }
                timeouts.schedule(
                    {
                        let session = session.clone();
                        move || session.act(StartAction::RunStarted(id))
                    },
                    START_MS,
                );
            }
        };
        let type_prompt = {
            let session = session.clone();
            move |text: String| session.act(StartAction::Typed(text))
        };
        let attach = {
            let session = session.clone();
            move |added: Vec<Attachment>| session.act(StartAction::Attached(added))
        };
        let detach = {
            let session = session.clone();
            move |id: String| session.act(StartAction::Detached(id))
        };
        let set_model = {
            let session = session.clone();
            move |next: ModelId| session.act(StartAction::ModelSet(next))
        };
        let set_mode = {
            let session = session.clone();
            move |next: ModeId| session.act(StartAction::ModeSet(next))
        };

        let sidebar = SessionSidebar::new(state.sessions.clone())
            .on_new_session(start_new_session)
            .on_ask_again(fill_prompt.clone());
        let mut docked_sidebar = None;
        let mut sheet_sidebar = None;
        if is_narrow {
            sheet_sidebar = Some(sidebar);
        } else {
            docked_sidebar = Some(sidebar);
        }

        ClockGate::new()
            .is_active(is_in_view)
            .child(
                html::tag()
                    .look(
                        Look::new()
                            .bg(theme().sidebar)
                            .text_color(theme().foreground)
                            .container()
                            .min_h(vh(100.0))
                            .w_full(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .relative()
                                    .flex()
                                    .h(vh(100.0))
                                    .min_h(rems(40.0))
                                    .overflow_hidden(),
                            )
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .at_container(px(768.0), |look| look.p_2()),
                                    )
                                    .inert(is_sidebar_shown)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .w(rems(15.0))
                                                    .flex_shrink_0()
                                                    .pr_2()
                                                    .at_container(px(768.0), |look| look.flex()),
                                            )
                                            .role(Role::Complementary)
                                            .aria_label("Sessions")
                                            .children(docked_sidebar),
                                    )
                                    .child(
                                        div()
                                            .look(main_look())
                                            .role(Role::Main)
                                            .child(
                                                GlyphField::new()
                                                    .is_active(is_in_view)
                                                    .when_some(
                                                        state.demo_lens,
                                                        |parent, demo_lens| parent.demo_lens(demo_lens),
                                                    )
                                                    .demo_ripples(state.demo_ripples),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .relative()
                                                            .flex()
                                                            .min_h_0()
                                                            .flex_1()
                                                            .flex_col()
                                                            .overflow_y_scroll(),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .h_12()
                                                                    .flex_shrink_0()
                                                                    .items_center()
                                                                    .gap_2()
                                                                    .px_3(),
                                                            )
                                                            .child(
                                                                Button::new()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(theme().muted_foreground)
                                                                            .at_container(px(768.0), |look| look.hidden()),
                                                                    )
                                                                    .r#type("button")
                                                                    .variant(ButtonVariant::Ghost)
                                                                    .size(ButtonSize::IconSm)
                                                                    .data("sidebar-open", true)
                                                                    .aria_label("Open the recent sessions")
                                                                    .aria_haspopup("dialog")
                                                                    .on_click(open_sidebar)
                                                                    .child(MenuIcon::new()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_size(px(13.0))
                                                                            .font_weight(FontWeight::SEMIBOLD)
                                                                            .at_container(px(768.0), |look| look.hidden()),
                                                                    )
                                                                    .child(BRAND_NAME),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().ml_auto())
                                                                    .child(
                                                                        ReplayButton::new()
                                                                            .is_shown(can_replay)
                                                                            .on_replay({
                                                                                let session = session.clone();
                                                                                move |()| session.restart()
                                                                            })
                                                                            .label("Replay"),
                                                                    ),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .mx_auto()
                                                                    .flex()
                                                                    .w_full()
                                                                    .max_w(rems(42.0))
                                                                    .flex_col()
                                                                    .gap_8()
                                                                    .px_4()
                                                                    .pt_4()
                                                                    .pb_10()
                                                                    .at_container(px(768.0), |look| look.pt_8()),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().flex_col().gap_1p5())
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_xl()
                                                                                    .line_height(rems(1.75))
                                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                                    .balance()
                                                                                    .at_container(
                                                                                        px(448.0),
                                                                                        |look| look.text_2xl().line_height(rems(2.0)),
                                                                                    ),
                                                                            )
                                                                            .child("Start a session"),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(
                                                                                Look::new()
                                                                                    .text_color(theme().muted_foreground)
                                                                                    .text_sm()
                                                                                    .line_height(rems(1.25))
                                                                                    .balance(),
                                                                            )
                                                                            .child(
                                                                                "Say what you need, attach what it takes and choose how far the agent may go on its own",
                                                                            ),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(Look::new().flex().flex_col().gap_3())
                                                                    .child(
                                                                        PromptBox::new(
                                                                                state.attachments.clone(),
                                                                                state.model,
                                                                                state.mode,
                                                                                state.hint,
                                                                            )
                                                                            .draft(state.draft.clone())
                                                                            .refusals(state.refusals)
                                                                            .when_some(
                                                                                pressed,
                                                                                |parent, pressed| parent.pressed(pressed),
                                                                            )
                                                                            .on_type(type_prompt)
                                                                            .on_send(send)
                                                                            .on_attach(attach)
                                                                            .on_detach(detach)
                                                                            .on_model_change(set_model)
                                                                            .on_mode_change(set_mode),
                                                                    )
                                                                    .child(
                                                                        Suggestions::new()
                                                                            .draft(state.draft.clone())
                                                                            .when_some(
                                                                                pressed,
                                                                                |parent, pressed| parent.pressed(pressed),
                                                                            )
                                                                            .on_pick(fill_prompt),
                                                                    ),
                                                            )
                                                            .child(
                                                                RecentRuns::new(state.runs.clone())
                                                                    .when_some(
                                                                        pressed,
                                                                        |parent, pressed| parent.pressed(pressed),
                                                                    )
                                                                    .on_decide(decide),
                                                            ),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                InlineSheet::new()
                                    .look(
                                        Look::new().at_container(px(768.0), |look| look.hidden()),
                                    )
                                    .name("sessions")
                                    .label("Recent sessions")
                                    .close_label("Close the recent sessions")
                                    .side(InlineSheetSide::Start)
                                    .is_open(is_sidebar_shown)
                                    .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                                    .on_close(close_sidebar)
                                    .children(sheet_sidebar),
                            )
                            .child(LiveRegion::new().message(message)),
                    )
                    .child(session.probe())
                    .child(narrow.probe()),
            )
    }
}
