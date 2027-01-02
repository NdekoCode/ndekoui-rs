pub mod approval_tile;
pub mod context_tile;
pub mod cost_tile;
pub mod data;
pub mod plan_tile;
pub mod prompt_tile;
pub mod session;
pub mod tile;

use gpui::Role;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::ListChecksIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::approval_tile::ApprovalTile;
use self::context_tile::ContextTile;
use self::cost_tile::CostTile;
use self::data::{APPROVAL, SECTION};
use self::plan_tile::PlanTile;
use self::prompt_tile::PromptTile;
use self::session::{
    Approval, LOOP_AFTER_MS, RunAction, RunState, TRAY_READ_MS, TrayStatus, done_count_of, initial,
    reducer, resting, script,
};

fn spoken_line_of(state: &RunState) -> String {
    if state.approval == Approval::Waiting {
        return format!("Ledgerfinch asks: {}. Approve or decline.", APPROVAL.title);
    }
    if state.approval == Approval::Approved {
        return "Approved, the matches are posted".to_string();
    }
    if state.approval == Approval::Declined {
        return "Declined, the step was skipped".to_string();
    }
    "".to_string()
}

pub struct Features04 {
    key: Key,
}

component!(Features04);
ndekoui_gpui::default_new!(Features04);

#[allow(dead_code)]
impl Features04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Features04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(
                reducer,
                initial(),
                resting(),
                script(),
                f64::from(LOOP_AFTER_MS),
            ),
        );
        let is_autoplaying = use_memo(window, cx, {
            let session = session.clone();
            move || session.is_autoplaying()
        });
        let state = use_memo(window, cx, {
            let session = session.clone();
            move || session.state()
        });
        let pressed = use_memo(window, cx, {
            let session = session.clone();
            move || session.pressed()
        });
        let is_finished = use_memo(window, cx, {
            let session = session.clone();
            move || session.is_finished()
        });
        let restart = {
            let session = session.clone();
            move || session.restart()
        };
        let done_count = done_count_of(&state());
        let message = spoken_unless(is_autoplaying(), &spoken_line_of(&state())).to_string();
        let can_replay = is_finished() && !is_autoplaying();
        let kept = use_kept_height(window, cx);
        let prompt = state.read().prompt.clone();
        let tray = state.read().tray;
        let is_send_pressed = pressed() == Some("send");
        let steps = state.read().steps.clone();
        let done_count_2 = done_count as i32;
        let approval = state.read().approval;
        let is_approve_pressed = pressed() == Some("approve");
        let percent = state.read().context;
        let cost = state.read().cost;
        use_cleanup_effect(window, cx, {
            let session = session.clone();
            move || {
                let is_reading = state.read().tray == TrayStatus::Reading;
                let is_sent_by_person = is_reading && !is_autoplaying();
                if !is_sent_by_person {
                    return;
                }
                let timer = start_timeout(
                    {
                        let session = session.clone();
                        move || session.act(RunAction::Planned)
                    },
                    u64::try_from(TRAY_READ_MS).unwrap_or_default(),
                );
                on_cleanup(move || timer.clear());
            }
        });
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new().container().min_h(rems(60.0)),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .mx_auto()
                                    .flex()
                                    .max_w(rems(72.0))
                                    .flex_col()
                                    .gap_10(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_end()
                                            .justify_between()
                                            .gap_x_6()
                                            .gap_y_4(),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .max_w(rems(42.0))
                                                    .flex_col()
                                                    .gap_3(),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().primary_ink)
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(
                                                        ListChecksIcon::new()
                                                            .look(Look::new().size_4()),
                                                    )
                                                    .child(SECTION.label),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_2xl()
                                                            .line_height(rems(2.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .balance()
                                                            .at_container(px(672.0), |look| {
                                                                look.text_3xl()
                                                                    .line_height(rems(2.25))
                                                            }),
                                                    )
                                                    .child(SECTION.title),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_base()
                                                            .line_height(rems(1.5)),
                                                    )
                                                    .child(SECTION.lead),
                                            ),
                                    )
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
                                                ReplayButton::new()
                                                    .is_shown(can_replay)
                                                    .on_replay(move |_| restart())
                                                    .label("Replay"),
                                            )
                                            .child(
                                                Badge::new()
                                                    .variant(BadgeVariant::Secondary)
                                                    .child(SECTION.figures),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .grid()
                                            .gap_3()
                                            .at_container(px(896.0), |look| look.grid_cols(6)),
                                    )
                                    .role(Role::List)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .at_container(px(896.0), |look| {
                                                        look.col_span(3)
                                                    }),
                                            )
                                            .child(
                                                PromptTile::new(tray)
                                                    .prompt(prompt)
                                                    .is_send_pressed(is_send_pressed)
                                                    .on_type({
                                                        let session = session.clone();
                                                        move |value: String| {
                                                            session.act(RunAction::Typed { value })
                                                        }
                                                    })
                                                    .on_send({
                                                        let session = session.clone();
                                                        move |_| session.act(RunAction::Sent)
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .at_container(px(896.0), |look| {
                                                        look.col_span(3)
                                                    }),
                                            )
                                            .child(PlanTile::new(steps).done_count(done_count_2)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .at_container(px(896.0), |look| {
                                                        look.col_span(2)
                                                    }),
                                            )
                                            .child(
                                                ApprovalTile::new(approval)
                                                    .is_approve_pressed(is_approve_pressed)
                                                    .on_approve({
                                                        let session = session.clone();
                                                        move |_| session.act(RunAction::Approved)
                                                    })
                                                    .on_decline({
                                                        let session = session.clone();
                                                        move |_| session.act(RunAction::Declined)
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .at_container(px(896.0), |look| {
                                                        look.col_span(2)
                                                    }),
                                            )
                                            .child(ContextTile::new().percent(percent)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .at_container(px(896.0), |look| {
                                                        look.col_span(2)
                                                    }),
                                            )
                                            .child(CostTile::new().cost(cost)),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
            .child(kept.probe())
    }
}
