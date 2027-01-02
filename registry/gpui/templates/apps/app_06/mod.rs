pub mod canvas;
pub mod data;
pub mod dom;
pub mod fields;
pub mod layers;
pub mod model;
pub mod properties;
pub mod shape_view;
pub mod store;
pub mod tool_dock;
pub mod top_bar;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::canvas::Canvas;
use self::dom::{focus_later, has_command};
use self::layers::Layers;
use self::model::{Kind, Tool, first_studio};
use self::properties::Properties;
use self::store::{Store, act};
use self::tool_dock::ToolDock;
use self::top_bar::TopBar;

const SHEETS_BELOW_REM: f64 = 64.0;

fn root_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
        .container()
        .h(vh(100.0))
        .min_h(rems(40.0))
        .w_full()
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

fn press_command(store: Store, key: &str, has_shift: bool) -> bool {
    match (key, has_shift) {
        ("z", false) => act(store, |studio| studio.undo()),
        ("z" | "Z", true) => act(store, |studio| studio.redo()),
        ("d", false) => act(store, |studio| studio.duplicate()),
        ("a", false) => act(store, |studio| studio.select_all()),
        _ => return false,
    }
    true
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "v" => act(store, |studio| studio.tool = Tool::Select),
        "r" => act(store, |studio| studio.tool = Tool::Draw(Kind::Rectangle)),
        "o" => act(store, |studio| studio.tool = Tool::Draw(Kind::Ellipse)),
        "g" => act(store, |studio| studio.tool = Tool::Draw(Kind::Triangle)),
        "t" => act(store, |studio| studio.tool = Tool::Draw(Kind::Text)),
        "+" | "=" => act(store, |studio| studio.zoom_by(true)),
        "-" => act(store, |studio| studio.zoom_by(false)),
        "0" => act(store, |studio| studio.is_fitted = true),
        "]" => act(store, |studio| studio.restack(true)),
        "[" => act(store, |studio| studio.restack(false)),
        "Delete" | "Backspace" => act(store, |studio| studio.delete()),
        _ => return false,
    }
    true
}

fn press_key(store: Store, key: &str, has_command: bool, has_shift: bool) -> bool {
    if has_command {
        return press_command(store, key, has_shift);
    }
    press_shortcut(store, key)
}

pub struct App06 {
    key: Key,
}

component!(App06);
ndekoui_gpui::default_new!(App06);

#[allow(dead_code)]
impl App06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_studio);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let is_narrow = narrow.is_narrow();
        let are_layers_shown = is_narrow && store.read().are_layers_open;
        let is_panel_shown = is_narrow && store.read().is_panel_open;
        let is_covered = are_layers_shown || is_panel_shown;
        let message = store.read().message.clone();

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                let has_shift = event.keystroke.modifiers.shift;
                let key = html::key_of(&event).to_string();
                if press_key(store, &key, has_command(&event), has_shift) {
                    prevent_default();
                }
            }
        };
        let close_layers = {
            let store = store.clone();
            move |()| {
                act(store, |studio| studio.are_layers_open = false);
                focus_later("[data-sheet-open=\"layers\"]");
            }
        };
        let close_panel = {
            let store = store.clone();
            move |()| {
                act(store, |studio| studio.is_panel_open = false);
                focus_later("[data-sheet-open=\"properties\"]");
            }
        };

        html::tag()
            .look(root_look())
            .tabindex(-1)
            .on_key_down(press)
            .child(
                div()
                    .look(Look::new().relative().flex().h_full().overflow_hidden())
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col())
                            .inert(inert_of(is_covered).is_some())
                            .child(TopBar::new(store))
                            .child(
                                div()
                                    .look(Look::new().flex().min_h_0().flex_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().sidebar)
                                                    .flex()
                                                    .w_56()
                                                    .flex_shrink_0()
                                                    .p_2()
                                                    .below_container(px(1024.0), |look| {
                                                        look.hidden()
                                                    }),
                                            )
                                            .role(Role::Complementary)
                                            .aria_label("Layers")
                                            .child(Layers::new(store)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().foreground.opacity(0.04))
                                                    .relative()
                                                    .flex()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .flex_col(),
                                            )
                                            .role(Role::Main)
                                            .child(Canvas::new(store))
                                            .child(ToolDock::new(store)),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .bg(theme().sidebar)
                                                    .flex()
                                                    .w(rems(15.0))
                                                    .flex_shrink_0()
                                                    .p_2()
                                                    .below_container(px(1024.0), |look| {
                                                        look.hidden()
                                                    }),
                                            )
                                            .role(Role::Complementary)
                                            .aria_label("Properties")
                                            .child(Properties::new(store)),
                                    ),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(1024.0), |look| look.hidden()))
                            .name("layers")
                            .label("Layers")
                            .close_label("Close the layers")
                            .side(InlineSheetSide::Start)
                            .is_open(are_layers_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_2())
                            .on_close(close_layers)
                            .when(is_narrow, |parent| parent.child(Layers::new(store))),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(1024.0), |look| look.hidden()))
                            .name("properties")
                            .label("Properties")
                            .close_label("Close the properties")
                            .side(InlineSheetSide::Bottom)
                            .is_open(is_panel_shown)
                            .panel_look(Look::new().max_h(relative(0.7)).p_3())
                            .on_close(close_panel)
                            .when(is_narrow, |parent| parent.child(Properties::new(store))),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(narrow.probe())
    }
}
