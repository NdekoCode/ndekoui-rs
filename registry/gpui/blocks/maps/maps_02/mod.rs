pub mod data;
pub mod map_stage;
pub mod projection;
pub mod session;

use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{AGENT_IDS, AgentId, MAP_TITLE, REGIONS, RegionId, agent_of};
use self::map_stage::MapStage;
use self::session::{LOOP_AFTER_MS, MapAction, initial, reducer, resting, script, total_runs_of};

fn live_word_of(count: i32) -> &'static str {
    if count == 1 {
        return "run live";
    }
    "runs live"
}

fn regions_word_of(count: usize) -> String {
    if count == 1 {
        return "1 region".to_string();
    }
    format!("{count} regions")
}

struct AgentEntry {
    key: Key,
    agent_id: AgentId,
}

component!(AgentEntry);

impl AgentEntry {
    #[track_caller]
    pub fn new(agent_id: AgentId) -> Self {
        Self {
            key: Key::here(),
            agent_id,
        }
    }
}

impl RenderOnce for AgentEntry {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { agent_id, .. } = self;

        let agent = agent_of(agent_id);
        let color = series_color_of(agent.series);
        div()
            .look(Look::new().flex().items_center().gap_1p5())
            .child(
                MeshTile::new()
                    .seed(agent.name)
                    .color(color)
                    .size(MeshTileSize::Sm),
            )
            .child(agent.name)
    }
}

struct Legend {
    key: Key,
}

component!(Legend);

impl Legend {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Legend {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x_5()
                    .gap_y_2()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .role(Role::List)
            .aria_label("Legend")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().primary)
                                .ring(px(2.0), theme().card)
                                .size_2p5()
                                .rounded_full(),
                        ),
                    )
                    .child("Region, larger with more runs"),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1p5())
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.3))
                                .h_px()
                                .w_4()
                                .rounded_full(),
                        ),
                    )
                    .child("Route"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1(),
                    )
                    .child(div().child("Run handed off by"))
                    .children(
                        AGENT_IDS
                            .into_iter()
                            .map(|agent_id| AgentEntry::new(agent_id).key(format!("{agent_id:?}"))),
                    ),
            )
    }
}

pub struct Maps02 {
    key: Key,
}

component!(Maps02);
ndekoui_gpui::default_new!(Maps02);

#[allow(dead_code)]
impl Maps02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Maps02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let is_visible = use_document_visible(window, cx);
        let is_in_view = session.is_in_view();
        let is_on_screen = is_in_view && is_visible();
        let is_autoplaying = session.is_autoplaying();
        let state = session.state();
        let total = total_runs_of(&state);
        let can_replay = session.is_finished() && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.notice).to_string();
        let regions_word = regions_word_of(REGIONS.len());
        let live_word = live_word_of(total);
        let total_value = f64::from(total);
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
                            .max_w(rems(64.0))
                            .flex_col()
                            .gap_4()
                            .p_4()
                            .at_container(px(768.0), |look| look.gap_5().p_8()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .gap_x_4()
                                    .gap_y_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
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
                                            .child(MAP_TITLE),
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
                                            .child(format!(
                                                "Runs handed off between {regions_word}"
                                            ))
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
                                    .on_replay({
                                        let session = session.clone();
                                        move |_| session.restart()
                                    })
                                    .label("Replay the map"),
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
                                            .value(total_value),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .child(live_word),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .rounded(theme().radius_xl)
                                    .p_3()
                                    .at_container(px(672.0), |look| look.p_6()),
                            )
                            .child(
                                MapStage::new(state.runs, state.flights.clone(), state.landings)
                                    .when_some(state.selected_id, |parent, selected_id| {
                                        parent.selected_id(selected_id)
                                    })
                                    .when_some(session.pressed(), |parent, pressed| {
                                        parent.pressed(pressed)
                                    })
                                    .is_active(is_on_screen)
                                    .on_toggle({
                                        let session = session.clone();
                                        move |id: RegionId| session.act(MapAction::Toggled { id })
                                    })
                                    .on_clear({
                                        let session = session.clone();
                                        move |_| session.act(MapAction::Cleared)
                                    }),
                            ),
                    )
                    .child(Legend::new()),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}
