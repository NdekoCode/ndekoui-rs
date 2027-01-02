pub mod data;
pub mod inbox_list;
pub mod reading_pane;
pub mod session;

use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{CONVERSATIONS, WRITER, conversation_of};
use self::inbox_list::InboxList;
use self::reading_pane::ReadingPane;
use self::session::{
    InboxAction, LOOP_AFTER_MS, SEND_MS, handled_count_of, initial, live_of, next_open_after,
    reducer, resting, script,
};

const PANE_HEADING: &str = "[data-pane-heading]";

const SEND: &str = "[data-send]";

const EDIT: &str = "[data-edit]";

fn list_look() -> Look {
    Look::new()
        .w_full()
        .at_container(px(768.0), |look| look.flex().w_80().flex_shrink_0())
}

fn pane_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .at_container(px(768.0), |look| look.sticky().top_8().flex().self_start())
}

fn list_visibility_of(is_reading: bool) -> Look {
    if is_reading {
        return Look::new().hidden();
    }
    Look::new().flex()
}

fn pane_visibility_of(is_reading: bool) -> Look {
    if is_reading {
        return Look::new().flex();
    }
    Look::new().hidden()
}

fn row_selector_of(id: &str) -> String {
    format!("[data-row=\"{id}\"]")
}

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

fn focus_heading_if_row_hidden(id: &str) {
    focus_heading_if_row_hidden_script(id);
}

fn focus_next_step() {
    focus_next_step_script();
}

fn focus_draft_end() {
    page::caret_at_end_on("[data-draft-field]");
}

pub struct AiData03 {
    key: Key,
}

component!(AiData03);
ndekoui_gpui::default_new!(AiData03);

#[allow(dead_code)]
impl AiData03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiData03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let timeouts = use_timeouts(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let selected_id = state.selected_id;
        let conversation = conversation_of(selected_id);
        let live = live_of(&state.live, selected_id);
        let handled = handled_count_of(&state);
        let handled_value = handled as f64;
        let next = next_open_after(&state, selected_id);
        let has_next = next.is_some();
        let is_selected_streaming = state.streaming_id == Some(selected_id);
        let reduces_motion = should_reduce_motion();
        let is_streaming = is_selected_streaming && !reduces_motion;
        let message = spoken_unless(is_autoplaying, &state.spoken);
        let can_replay = session.is_finished() && !is_autoplaying;
        let own_list_look = cn([list_look(), list_visibility_of(state.is_reading)]);
        let own_pane_look = cn([pane_look(), pane_visibility_of(state.is_reading)]);
        let total = CONVERSATIONS.len();
        let open = {
            let session = session.clone();
            move |id: &'static str| {
                session.act(InboxAction::Opened(id));
                focus_heading_if_row_hidden(id);
            }
        };
        let back = {
            let selected_id = selected_id;
            let session = session.clone();
            move |_: ()| {
                session.act(InboxAction::Closed);
                let selector = row_selector_of(selected_id);
                focus_later(&selector);
            }
        };
        let deliver = {
            let session = session.clone();
            move |id: &'static str| {
                focus_next_step();
                session.act(InboxAction::Delivered(id));
            }
        };
        let send = {
            let selected_id = selected_id;
            let session = session.clone();
            let timeouts = timeouts.clone();
            move |_: ()| {
                session.act(InboxAction::SendPressed(selected_id));
                timeouts.schedule(
                    {
                        let deliver = deliver.clone();
                        let selected_id = selected_id;
                        move || deliver(selected_id)
                    },
                    SEND_MS,
                );
            }
        };
        let edit = {
            let selected_id = selected_id;
            let session = session.clone();
            move |_: ()| {
                session.act(InboxAction::EditStarted(selected_id));
                focus_draft_end();
            }
        };
        let on_type = {
            let selected_id = selected_id;
            let session = session.clone();
            move |text: String| {
                let action = InboxAction::DraftTyped {
                    id: selected_id,
                    text,
                };
                session.act(action);
            }
        };
        let save = {
            let selected_id = selected_id;
            let session = session.clone();
            move |_: ()| {
                session.act(InboxAction::EditSaved(selected_id));
                focus_later(EDIT);
            }
        };
        let cancel = {
            let selected_id = selected_id;
            let session = session.clone();
            move |_: ()| {
                session.act(InboxAction::EditCancelled(selected_id));
                focus_later(EDIT);
            }
        };
        let regenerate = {
            let selected_id = selected_id;
            let session = session.clone();
            move |_: ()| session.act(InboxAction::Regenerated(selected_id))
        };
        let reopen = {
            let selected_id = selected_id;
            let session = session.clone();
            move |_: ()| {
                session.act(InboxAction::Reopened(selected_id));
                focus_later(SEND);
            }
        };
        let open_next = {
            let session = session.clone();
            move |_: ()| {
                let Some(conversation) = next else {
                    return;
                };
                session.act(InboxAction::Opened(conversation.id));
                focus_later(PANE_HEADING);
            }
        };
        let replay = {
            let session = session.clone();
            move |_: ()| {
                timeouts.clear_all();
                session.restart();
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
                                .max_w(rems(72.0))
                                .flex_col()
                                .gap_5()
                                .p_4()
                                .at_container(px(768.0), |look| look.gap_6().p_8()),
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
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .min_w_0()
                                                .flex_1()
                                                .flex_col()
                                                .gap_0p5(),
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
                                                .child("Inbox"),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .flex()
                                                        .flex_wrap()
                                                        .items_center()
                                                        .gap_x_2()
                                                        .gap_y_1()
                                                        .text_xs()
                                                        .line_height(rems(1.0)),
                                                )
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .flex()
                                                                .items_center()
                                                                .gap_1p5(),
                                                        )
                                                        .child(
                                                            MeshTile::new()
                                                                .seed(WRITER.name)
                                                                .size(MeshTileSize::Sm)
                                                                .color(series_color_of(
                                                                    WRITER.series,
                                                                )),
                                                        )
                                                        .child(format!(
                                                            "Sorted and drafted by {}",
                                                            WRITER.name
                                                        )),
                                                )
                                                .child(
                                                    Badge::new()
                                                        .variant(BadgeVariant::Secondary)
                                                        .child("Illustrative"),
                                                ),
                                        ),
                                )
                                .child(
                                    ReplayButton::new()
                                        .is_shown(can_replay)
                                        .on_replay(replay)
                                        .label("Replay"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().items_baseline().gap_1p5())
                                        .child(
                                            MotionNumber::new()
                                                .look(
                                                    Look::new()
                                                        .text_2xl()
                                                        .line_height(rems(2.0))
                                                        .font_weight(FontWeight::SEMIBOLD),
                                                )
                                                .value(handled_value),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .text_xs()
                                                        .line_height(rems(1.0))
                                                        .tabular(),
                                                )
                                                .child(format!("of {total} handled")),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .look(Look::new().flex().gap_6())
                                .child(
                                    div().look(own_list_look).child(
                                        InboxList::new()
                                            .live(state.live.clone())
                                            .selected_id(selected_id)
                                            .pressed(pressed)
                                            .on_open(open),
                                    ),
                                )
                                .child(div().look(own_pane_look).children(
                                    [selected_id].into_iter().map(|id| {
                                        ReadingPane::new(conversation, live.clone())
                                            .key(id)
                                            .is_streaming(is_streaming)
                                            .has_next(has_next)
                                            .pressed(pressed)
                                            .on_back(back)
                                            .on_send(send)
                                            .on_edit(edit)
                                            .on_type(on_type)
                                            .on_save(save)
                                            .on_cancel(cancel)
                                            .on_regenerate(regenerate)
                                            .on_reopen(reopen)
                                            .on_next(open_next)
                                    }),
                                )),
                        ),
                )
                .child(LiveRegion::new().message(message.to_string()))
                .child(session.probe()),
        )
    }
}

pub(super) fn focus_next_step_script() {
    if page::has_focus_inside("[data-send]") {
        page::focus_on("[data-next],[data-reopen]");
    }
}

pub(super) fn focus_heading_if_row_hidden_script(id: &str) {
    let is_shown = page::place_of(&format!("[data-row={id}]")).is_some();
    if !is_shown {
        page::focus_on("[data-pane-heading]");
    }
}
