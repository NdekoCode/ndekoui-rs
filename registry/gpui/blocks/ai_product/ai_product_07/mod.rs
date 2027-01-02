pub mod brief_panel;
pub mod data;
pub mod direction_art;
pub mod direction_tiles;
pub mod generate_bar;
pub mod session;

use ndekoui_gpui::icons::SwatchBookIcon;
use ndekoui_gpui::motion::use_travel_group;
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::brief_panel::BriefPanel;
use self::data::SECTION;
use self::direction_tiles::DirectionTiles;
use self::session::{DirectionAction, LOOP_AFTER_MS, initial, reducer, resting, script};

const FIRST_TILE: &str = "[data-direction-tile]";

fn focus_later(selector: &str) {
    page::focus_on(selector);
}

pub struct AiProduct07 {
    key: Key,
}

component!(AiProduct07);
ndekoui_gpui::default_new!(AiProduct07);

#[allow(dead_code)]
impl AiProduct07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
        let group = use_travel_group(window, cx);
        let state = session.state();
        let pressed = session.pressed();
        let is_autoplaying = session.is_autoplaying();
        let message = spoken_unless(is_autoplaying, &state.spoken);
        let can_replay = session.is_finished() && !is_autoplaying;
        let start_over = move |_: ()| {
            session.act(DirectionAction::StartedOver);
            focus_later(FIRST_TILE);
        };
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .container()
                    .min_h(rems(96.0))
                    .at_container(px(768.0), |look| look.min_h(rems(52.0))),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24())
                            .at_container(px(1024.0), |look| look.px_8()),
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
                                    .look(Look::new().flex().max_w(rems(42.0)).flex_col().gap_3())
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
                                            .child(SwatchBookIcon::new().look(Look::new().size_4()))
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
                                                        look.text_3xl().line_height(rems(2.25))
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
                                ReplayButton::new()
                                    .is_shown(can_replay)
                                    .on_replay(move |_| session.restart())
                                    .label("Replay"),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_6().at_container(px(768.0), |look| {
                                look.grid_columns(&[Track::Rem(22.0), Track::Fr(1.0)])
                                    .items_start()
                            }))
                            .child(
                                DirectionTiles::new(group)
                                    .picked_id(state.picked_id)
                                    .pressed(pressed)
                                    .on_pick(move |id| session.act(DirectionAction::Picked(id))),
                            )
                            .child(
                                BriefPanel::new(state.clone(), group)
                                    .pressed(pressed)
                                    .on_keyword(move |(index, text): (usize, String)| {
                                        session.act(DirectionAction::KeywordEdited { index, text });
                                    })
                                    .on_generate(move |_| {
                                        session.act(DirectionAction::GenerateStarted)
                                    })
                                    .on_start_over(start_over),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message.to_string()))
            .child(session.probe())
            .child(kept.probe())
    }
}
