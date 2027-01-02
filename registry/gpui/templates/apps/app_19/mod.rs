pub mod approval_card;
pub mod data;
pub mod files;
pub mod marks;
pub mod model;
pub mod pane_bar;
pub mod run_view;
pub mod tasks;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::live_region::LiveRegion;

use self::files::Files;
use self::model::{Desk, Pane};
use self::pane_bar::PaneBar;
use self::run_view::RunView;
use self::tasks::Tasks;

const TICK_MS: u64 = 1_100;

fn act_on_key(event: &KeyDownEvent, desk: Signal<Desk>) {
    let modifiers = event.keystroke.modifiers;
    let is_command = modifiers.control || modifiers.platform;
    if is_command {
        return;
    }
    desk.write().press_key(&html::key_of(&event).to_string());
}

fn pane_look_of(is_shown: bool) -> Look {
    if is_shown {
        return Look::new();
    }
    Look::new().hidden()
}

pub struct App19 {
    key: Key,
}

component!(App19);
ndekoui_gpui::default_new!(App19);

#[allow(dead_code)]
impl App19 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App19 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let desk = use_signal(window, cx, Desk::new);
        let is_working = use_memo(window, cx, {
            let desk = desk.clone();
            move || desk.read().is_working()
        });
        use_cleanup_effect(window, cx, {
            let desk = desk.clone();
            move || {
                if !is_working() {
                    return;
                }
                let timer = start_interval(
                    {
                        let desk = desk.clone();
                        move || desk.write().tick()
                    },
                    TICK_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });
        let pane = desk.read().pane;
        let message = desk.read().spoken.clone();
        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .flex_col()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_key_down({
                let desk = desk.clone();
                move |event: KeyDownEvent| act_on_key(&event, desk)
            })
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_0()
                            .flex_1()
                            .at_container(px(768.0), |look| {
                                look.grid()
                                    .grid_columns(&[Track::Rem(18.0), Track::Fr(1.0)])
                                    .grid_lines(&[Track::Fr(1.0), Track::Auto])
                            })
                            .at_container(px(1024.0), |look| {
                                look.grid_columns(&[
                                    Track::Rem(18.0),
                                    Track::Fr(1.0),
                                    Track::Rem(18.0),
                                ])
                                .grid_rows(1)
                            }),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .min_h_0()
                                    .w_full()
                                    .min_w_0()
                                    .at_container(px(768.0), |look| {
                                        look.col_start(1).row_start(1).block()
                                    }),
                                pane_look_of(pane == Pane::Tasks),
                            ]))
                            .role(Role::Complementary)
                            .aria_label("Tasks")
                            .child(Tasks::new(desk)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .bg(theme().card)
                                    .min_h_0()
                                    .min_w_0()
                                    .flex_1()
                                    .at_container(px(768.0), |look| {
                                        look.ring(theme().hairline, theme().border)
                                            .col_start(2)
                                            .row_span(2)
                                            .row_start(1)
                                            .my_3()
                                            .mr_3()
                                            .block()
                                            .rounded(theme().radius_xl)
                                            .shadow_css(&[BoxShadow::new(
                                                px(0.0),
                                                px(1.0),
                                                black().opacity(0.04),
                                            )
                                            .blur_radius(px(2.0))])
                                    })
                                    .at_container(px(1024.0), |look| look.row_span(1).mr_0()),
                                pane_look_of(pane == Pane::Run),
                            ]))
                            .role(Role::Main)
                            .child(RunView::new(desk)),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new()
                                    .min_h_0()
                                    .w_full()
                                    .min_w_0()
                                    .at_container(px(768.0), |look| {
                                        look.col_start(1)
                                            .row_start(2)
                                            .block()
                                            .max_h_80()
                                            .overflow_y_scroll()
                                    })
                                    .at_container(px(1024.0), |look| {
                                        look.col_start(3).row_start(1).max_h_auto()
                                    }),
                                pane_look_of(pane == Pane::Files),
                            ]))
                            .role(Role::Complementary)
                            .aria_label("Files")
                            .child(Files::new(desk)),
                    ),
            )
            .child(PaneBar::new(desk))
            .child(LiveRegion::new().message(message))
    }
}
