pub mod answers;
pub mod canvas;
pub mod composer;
pub mod data;
pub mod dom;
pub mod format;
pub mod model;
pub mod sidebar;
pub mod thread;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::canvas::Canvas;
use self::dom::keep_focus;
use self::model::Studio;
use self::sidebar::Sidebar;
use self::thread::Thread;

/// From this width the canvas stands beside the thread.
const BESIDE_FROM_REM: f64 = 72.0;

const BEAT_MS: u64 = 45;

fn canvas_side_look() -> Look {
    Look::new()
        .bg(theme().card)
        .absolute()
        .inset_0()
        .z(20)
        .min_w_0()
        .flex_col()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .motion_reduce(|look| look.no_transition())
        .at_container(px(1152.0), |look| {
            look.relative()
                .flex()
                .flex_1()
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
                .ring(theme().hairline, theme().border)
        })
        .starting(|look| look.opacity(0.0))
}

fn thread_side_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_h_0()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(768.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
        })
}

fn thread_look_of(is_canvas_open: bool) -> Look {
    if is_canvas_open {
        return Look::new()
            .invisible()
            .at_container(px(1152.0), |look| look.visible());
    }
    Look::new()
}

fn canvas_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().flex();
    }
    Look::new().hidden()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    if is_inert {
        return Some(true);
    }
    None
}

#[derive(Clone, Copy)]
struct Place {
    editing: Option<usize>,
    is_side_open: bool,
    is_canvas_open: bool,
}

fn place_of(studio: &Studio) -> Place {
    Place {
        editing: studio.editing,
        is_side_open: studio.is_side_open,
        is_canvas_open: studio.is_canvas_open,
    }
}

fn landings_of(before: Place, now: Place) -> Vec<String> {
    let mut landings = Vec::new();
    if now.editing.is_some() {
        landings.push("textarea[aria-label='Edit this passage']".to_string());
    }
    if let Some(index) = before.editing {
        landings.push(format!("[data-passage='{index}']"));
    }
    if now.is_side_open {
        landings.push("[data-sheet-close='projects']".to_string());
    }
    if now.is_canvas_open {
        landings.push("[aria-label='Close the canvas']".to_string());
    }
    if before.is_side_open {
        landings.push("[aria-label='Open projects and files']".to_string());
    }
    if before.is_canvas_open {
        landings.push("[aria-label='Open the canvas']".to_string());
    }
    landings
}

pub struct App10 {
    key: Key,
}

component!(App10);
ndekoui_gpui::default_new!(App10);

#[allow(dead_code)]
impl App10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let room = use_is_narrow(window, cx, BESIDE_FROM_REM);
        let studio = use_signal(window, cx, Studio::new);
        let is_streaming = use_memo(window, cx, {
            let studio = studio.clone();
            move || studio.read().is_streaming()
        });
        let is_side_open = studio.read().is_side_open;
        let is_canvas_open = studio.read().is_canvas_open;
        let message = studio.read().spoken.clone();

        use_cleanup_effect(window, cx, {
            let studio = studio.clone();
            move || {
                if !is_streaming() {
                    return;
                }
                let timer = start_interval(
                    {
                        let studio = studio.clone();
                        move || studio.write().beat()
                    },
                    BEAT_MS,
                );
                on_cleanup(move || timer.clear());
            }
        });

        let last = use_signal(window, cx, || place_of(&studio.peek()));
        let keep = {
            let last = last.clone();
            let studio = studio.clone();
            move || {
                let now = place_of(&studio.peek());
                let before = std::mem::replace(&mut *last.write(), now);
                keep_focus(landings_of(before, now));
            }
        };
        let handle_keys = {
            let keep = keep.clone();
            let studio = studio.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                if !is_escape {
                    return;
                }

                let was_side_open = last.peek().is_side_open;
                if was_side_open {
                    studio.write().is_side_open = false;
                } else {
                    studio.write().escape();
                }
                keep();
            }
        };

        let canvas = div()
            .look(cn([canvas_side_look(), canvas_look_of(is_canvas_open)]))
            .role(Role::Region)
            .aria_label("Canvas")
            .children(Canvas::new(studio).roots(window, cx));
        // GPUI places an element in its parent alone: over the whole app, the canvas stands in it.
        let (canvas_over, canvas_beside) = if room.is_narrow() {
            (Some(canvas), None)
        } else {
            (None, Some(canvas))
        };

        html::tag()
            .look(
                Look::new()
                    .bg(theme().sidebar)
                    .text_color(theme().foreground)
                    .container()
                    .h(vh(100.0))
                    .min_h(rems(40.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .tabindex(-1)
            .on_click(move |_| keep())
            .on_key_down(handle_keys)
            .child(
                div()
                    .look(Look::new().relative().flex().h_full().overflow_hidden())
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_w_0().flex_1())
                            .inert(inert_of(is_side_open).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hidden()
                                            .w(rems(15.0))
                                            .flex_shrink_0()
                                            .at_container(px(768.0), |look| look.block()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Projects and files")
                                    .child(Sidebar::new(studio)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .flex_1()
                                            .gap_2()
                                            .at_container(px(768.0), |look| look.py_2().pr_2()),
                                    )
                                    .child(
                                        html::tag()
                                            .look(cn([
                                                thread_side_look(),
                                                thread_look_of(is_canvas_open),
                                            ]))
                                            .role(Role::Main)
                                            .tabindex(-1)
                                            .children(Thread::new(studio).roots(window, cx)),
                                    )
                                    .children(canvas_beside),
                            ),
                    )
                    .children(canvas_over)
                    .child(room.probe())
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(768.0), |look| look.hidden()))
                            .name("projects")
                            .label("Projects and files")
                            .close_label("Close projects and files")
                            .side(InlineSheetSide::Start)
                            .is_open(is_side_open)
                            .panel_look(Look::new().bg(theme().sidebar))
                            .on_close({
                                let studio = studio.clone();
                                move |()| studio.write().is_side_open = false
                            })
                            .child(Sidebar::new(studio)),
                    )
                    .child(LiveRegion::new().message(message)),
            )
    }
}
