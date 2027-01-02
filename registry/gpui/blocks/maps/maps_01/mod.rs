pub mod data;
pub mod geo;
pub mod globe_stage;
pub mod region_list;
pub mod session;

use gpui::KeyDownEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_agent_run::use_document_visible;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ACTIVITY_TITLE, RegionId, agent_of, region_of};
use self::globe_stage::GlobeStage;
use self::region_list::RegionList;
use self::session::{
    ActivityAction, Handoff, LOOP_AFTER_MS, facing_line_of, handoff_line_of, initial, reducer,
    resting, script, total_runs_of,
};

fn is_arrow_key(key: &WebKey) -> bool {
    matches!(
        key,
        WebKey::ArrowLeft | WebKey::ArrowRight | WebKey::ArrowUp | WebKey::ArrowDown
    )
}

fn let_go(released_id: Signal<Option<RegionId>>, selected_id: RegionId) {
    released_id.set(Some(selected_id));
}

struct HandoffLine {
    key: Key,
    handoff: Handoff,
}

component!(HandoffLine);

impl HandoffLine {
    #[track_caller]
    pub fn new(handoff: Handoff) -> Self {
        Self {
            key: Key::here(),
            handoff,
        }
    }
}

impl RenderOnce for HandoffLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { handoff, .. } = self;

        let agent = agent_of(handoff.agent_id);
        let color = series_color_of(agent.series);
        let line = handoff_line_of(&handoff);
        let from = region_of(handoff.from).name;
        let to = region_of(handoff.to).name;
        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .h_5()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .line_height(rems(1.0))
                    .whitespace_nowrap(),
            )
            .child(div().look(Look::new().sr_only()).child(line.clone()))
            .child(Swap::new().swap_key(line.clone()).content(move || {
                div()
                    .look(Look::new().flex().items_center())
                    .child(
                        MeshTile::new()
                            .look(Look::new().mr_1p5())
                            .seed(agent.name)
                            .color(color.clone())
                            .size(MeshTileSize::Sm),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .mr_1p5()
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(agent.name),
                    )
                    .child(from)
                    .child(ArrowRightIcon::new().look(Look::new().mx_1().size_3()))
                    .child(to)
            }))
    }
}

pub struct Maps01 {
    key: Key,
}

component!(Maps01);
ndekoui_gpui::default_new!(Maps01);

#[allow(dead_code)]
impl Maps01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Maps01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let is_visible = use_document_visible(window, cx);
        let released_id = use_signal(window, cx, || None::<RegionId>);
        let is_in_view = session.is_in_view();
        let is_on_screen = is_in_view && is_visible();
        let is_autoplaying = session.is_autoplaying();
        let state = session.state();
        let selected_id = state.selected_id;
        let is_held = released_id() != Some(selected_id);
        let total = total_runs_of(&state);
        let can_replay = session.is_finished() && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.notice).to_string();
        let facing_line = facing_line_of(&state.facing);
        let globe_label = format!("Globe of agent activity, {facing_line}");
        let pick = {
            let released_id = released_id.clone();
            let session = session.clone();
            move |id: RegionId| {
                released_id.set(None);
                session.act(ActivityAction::Selected { id });
            }
        };
        let let_go_on_arrows = {
            let released_id = released_id.clone();
            let selected_id = selected_id.clone();
            move |event: KeyDownEvent| {
                let key = html::key_of(&event);
                if is_arrow_key(&key) {
                    let_go(released_id, selected_id);
                }
            }
        };
        let replay = {
            let released_id = released_id.clone();
            let session = session.clone();
            move |_: ()| {
                released_id.set(None);
                session.restart();
            }
        };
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
                                            .child(ACTIVITY_TITLE),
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
                                            .child("Live runs, tokens and spend by region")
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
                                    .label("Replay the activity"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(1)
                                    .items_center()
                                    .gap_6()
                                    .at_container(px(768.0), |look| look.grid_cols(2).gap_8()),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .items_center()
                                            // GPUI measures the column before the largest width of the globe counts.
                                            .justify_center()
                                            .gap_3(),
                                    )
                                    .child(
                                        html::tag()
                                            .look(
                                                Look::new()
                                                    .relative()
                                                    .aspect_square()
                                                    .w_full()
                                                    .max_w(rems(17.0))
                                                    .at_container(px(448.0), |look| look.max_w_80())
                                                    .at_container(px(768.0), |look| {
                                                        look.max_w(rems(26.0))
                                                    }),
                                            )
                                            .on_pointer_down({
                                                let selected_id = selected_id.clone();
                                                move |_| let_go(released_id, selected_id)
                                            })
                                            .on_key_down(let_go_on_arrows)
                                            .child(
                                                div().look(
                                                    Look::new()
                                                        .bg(theme().foreground.opacity(0.04))
                                                        .absolute()
                                                        .inset(relative(0.1))
                                                        .rounded_full(),
                                                ),
                                            )
                                            .child(
                                                GlobeStage::new(
                                                    selected_id,
                                                    state.last_handoff,
                                                    state.facing,
                                                )
                                                .when_some(
                                                    state.drawing_id,
                                                    |parent, drawing_id| {
                                                        parent.drawing_id(drawing_id)
                                                    },
                                                )
                                                .is_held(is_held)
                                                .is_active(is_on_screen)
                                                .label(globe_label),
                                            ),
                                    )
                                    .child(HandoffLine::new(state.last_handoff)),
                            )
                            .child(
                                RegionList::new(state.loads, selected_id)
                                    .total(total)
                                    .when_some(session.pressed(), |parent, pressed| {
                                        parent.pressed(pressed)
                                    })
                                    .on_select(pick),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
    }
}
