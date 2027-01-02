pub mod app_tile;
pub mod data;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::{PointerEvent, WebKey};
use ndekoui_gpui::icons::PlugIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::Frames;
use ndekoui_gpui::{html, page};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;

use self::app_tile::{Anchor, AppTile};
use self::data::{APPS, AppId, DEMO_CONNECT, RESTING_ID, SECTION, app_of};

const LOOP_AFTER_MS: f64 = 2800.0;

#[derive(Clone, Copy)]
struct ShelfState {
    active_id: Signal<Option<AppId>>,
    connected: Signal<Vec<AppId>>,
    message: Signal<String>,
}

fn anchor_of(index: usize) -> Anchor {
    let last_index = APPS.len() - 1;
    if index <= 1 {
        return Anchor::Start;
    }
    if index >= last_index - 1 {
        return Anchor::End;
    }
    Anchor::Center
}

fn shown_id_of(active_id: Option<AppId>, should_reduce_motion: bool) -> Option<AppId> {
    let is_idle = active_id.is_none();
    if is_idle && should_reduce_motion {
        return Some(RESTING_ID);
    }
    active_id
}

fn tab_stop_id_of(shown_id: Option<AppId>) -> AppId {
    let Some(shown_id) = shown_id else {
        return APPS[0].id;
    };
    shown_id
}

fn target_index_of(key: &WebKey, index: usize) -> Option<usize> {
    let last_index = APPS.len() - 1;
    match key {
        WebKey::ArrowRight => {
            let after = index + 1;
            Some(after.min(last_index))
        }
        WebKey::ArrowLeft => {
            let before = index.saturating_sub(1);
            Some(before)
        }
        WebKey::Home => Some(0),
        WebKey::End => Some(last_index),
        _ => None,
    }
}

fn is_dimmed_of(shown_id: Option<AppId>, app_id: AppId) -> bool {
    let has_active = shown_id.is_some();
    let is_other = shown_id != Some(app_id);
    has_active && is_other
}

fn show(state: ShelfState, id: Option<AppId>) {
    let active_id = state.active_id;
    active_id.set(id);
}

fn walk_to(state: ShelfState, index: usize) {
    let app = APPS[index];
    show(state, Some(app.id));
}

fn connect(state: ShelfState, id: AppId) {
    let app = app_of(id);
    let is_connected = state.connected.peek().contains(&id);
    show(state, Some(id));
    if is_connected {
        return;
    }
    let connected = state.connected;
    connected.write().push(id);
    let message = state.message;
    let said = format!("{} connected", app.name);
    message.set(said);
}

fn reset_demonstration(state: ShelfState) {
    show(state, None);
    let connected = state.connected;
    connected.set(Vec::new());
    let message = state.message;
    message.set(String::new());
}

fn track_focus_leaving(state: ShelfState) {
    spawn(async move {
        let script = read_focus_left_script();
        let answer = script.join::<bool>().await;
        let has_left = answer.unwrap_or(false);
        if has_left {
            show(state, None);
        }
    });
}

fn focus_tile(id: AppId) {
    page::focus_on(&format!("[data-app-tile=\"{}\"]", id.key()));
}

pub struct AiProduct06 {
    key: Key,
}

component!(AiProduct06);
ndekoui_gpui::default_new!(AiProduct06);

#[allow(dead_code)]
impl AiProduct06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = ShelfState {
            active_id: use_signal(window, cx, || None),
            connected: use_signal(window, cx, Vec::new),
            message: use_signal(window, cx, String::new),
        };
        let is_pointer_inside = use_signal(window, cx, || false);
        let (pressed, press) = use_press::<AppId>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let steps = vec![
            AutoplayStep::new(900.0, {
                let state = state.clone();
                move || walk_to(state, 0)
            }),
            AutoplayStep::new(1800.0, {
                let state = state.clone();
                move || walk_to(state, 1)
            }),
            AutoplayStep::new(1800.0, {
                let state = state.clone();
                move || walk_to(state, 2)
            }),
            AutoplayStep::new(1200.0, move || press.call(DEMO_CONNECT)),
            AutoplayStep::new(PRESS_LEAD_MS as f64, {
                let state = state.clone();
                move || connect(state, DEMO_CONNECT)
            }),
            AutoplayStep::new(1800.0, {
                let state = state.clone();
                move || walk_to(state, 3)
            }),
            AutoplayStep::new(1800.0, {
                let state = state.clone();
                move || walk_to(state, 4)
            }),
        ];
        let options = AutoplayOptions::new()
            .loop_after(LOOP_AFTER_MS)
            .on_reset({
                let state = state.clone();
                move || reset_demonstration(state)
            })
            .enabled(!is_pointer_inside());
        let autoplay = use_autoplay(window, cx, steps, options);
        let active_id = (state.active_id)();
        let shown_id = shown_id_of(active_id, should_reduce_motion());
        let tab_stop_id = tab_stop_id_of(shown_id);
        let message = state.message.read().clone();
        let spoken = spoken_unless(autoplay.is_autoplaying(), &message);
        let connected = state.connected.read().clone();
        let connected_count = connected.len() as f64;
        let pressed_now = pressed();
        let enter_row = {
            let is_pointer_inside = is_pointer_inside.clone();
            move |event: PointerEvent| {
                let is_mouse = event.pointer_type() == "mouse";
                if is_mouse {
                    is_pointer_inside.set(true);
                }
            }
        };
        let leave_row = {
            let state = state.clone();
            move |event: PointerEvent| {
                let is_mouse = event.pointer_type() == "mouse";
                if !is_mouse {
                    return;
                }
                is_pointer_inside.set(false);
                show(state, None);
            }
        };
        let close_on_escape = {
            let state = state.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                if is_escape {
                    show(state, None);
                }
            }
        };
        let walk = move |(id, event): (AppId, KeyDownEvent)| {
            let key = html::key_of(&event);
            let Some(index) = APPS.iter().position(|app| app.id == id) else {
                return;
            };
            let Some(next_index) = target_index_of(&key, index) else {
                return;
            };
            prevent_default();
            let next = APPS[next_index];
            focus_tile(next.id);
        };
        div()
            .look(Look::new().container())
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(48.0))
                            .flex_col()
                            .gap_10()
                            .px_4()
                            .py_16()
                            .at_container(px(672.0), |look| look.px_6().py_24()),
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
                                    .gap_y_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().max_w(rems(36.0)).flex_col().gap_3())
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
                                            .child(PlugIcon::new().look(Look::new().size_4()))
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
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_baseline()
                                            .gap_1()
                                            .text_size(px(13.0)),
                                    )
                                    .child(
                                        MotionNumber::new()
                                            .look(Look::new().text_color(theme().foreground))
                                            .value(connected_count),
                                    )
                                    .child(format!("of {} connected", APPS.len())),
                            ),
                    )
                    .child(
                        html::tag()
                            .look(
                                Look::new()
                                    .flex()
                                    .justify_center()
                                    .gap_2()
                                    .pb(rems(11.0))
                                    .at_container(px(512.0), |look| look.gap_5())
                                    .at_container(px(672.0), |look| look.gap_6()),
                            )
                            .role(Role::List)
                            .aria_label("Apps")
                            .on_key_down(close_on_escape)
                            .on_focus_out({
                                let state = state.clone();
                                move |_| track_focus_leaving(state)
                            })
                            .on_pointer_enter(enter_row)
                            .on_pointer_leave(leave_row)
                            .children(APPS.into_iter().enumerate().map(|(index, app)| {
                                AppTile::new(app, anchor_of(index))
                                    .key(app.id.key())
                                    .is_active(shown_id == Some(app.id))
                                    .is_dimmed(is_dimmed_of(shown_id, app.id))
                                    .is_connected(connected.contains(&app.id))
                                    .is_tab_stop(tab_stop_id == app.id)
                                    .is_pressed(pressed_now == Some(app.id))
                                    .on_activate({
                                        let state = state.clone();
                                        move |id: AppId| show(state, Some(id))
                                    })
                                    .on_connect({
                                        let state = state.clone();
                                        move |id: AppId| connect(state, id)
                                    })
                                    .on_walk(walk)
                            })),
                    ),
            )
            .child(LiveRegion::new().message(spoken.to_string()))
            .child(autoplay.probe())
    }
}

fn read_focus_left_script() -> Script {
    Script::run(|item| async move {
        Frames::start().next().await;
        let is_inside = page::has_focus_inside("[data-app-tile]");
        let has_focus = page::has_focus();
        let _ = item.send(!is_inside && has_focus);
    })
}
