pub mod data;
pub mod dates;
pub mod day_agenda;
pub mod dom;
pub mod event_block;
pub mod event_details;
pub mod event_form;
pub mod model;
pub mod sidebar;
pub mod store;
pub mod time_grid;
pub mod toolbar;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::data::TODAY;
use self::day_agenda::DayAgenda;
use self::dom::{focus_later, has_command};
use self::event_form::EventForm;
use self::model::{View, first_agenda};
use self::sidebar::{Sidebar, start_event};
use self::store::{Store, act};
use self::time_grid::TimeGrid;
use self::toolbar::Toolbar;

const SHEETS_BELOW_REM: f64 = 56.0;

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

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "n" => start_event(store),
        "t" => act(store, |agenda| agenda.go_to(TODAY)),
        "j" => act(store, |agenda| agenda.step(true)),
        "k" => act(store, |agenda| agenda.step(false)),
        "w" => act(store, |agenda| agenda.view = View::Week),
        "d" => act(store, |agenda| agenda.view = View::Day),
        _ => return false,
    }
    true
}

pub struct App05 {
    key: Key,
}

component!(App05);
ndekoui_gpui::default_new!(App05);

#[allow(dead_code)]
impl App05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_agenda);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let is_narrow = narrow.is_narrow();
        let is_nav_shown = is_narrow && store.read().is_nav_open;
        let message = store.read().message.clone();

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                let is_ignored = has_command(&event) || store.peek().is_writing;
                if is_ignored {
                    return;
                }
                if press_shortcut(store, &html::key_of(&event).to_string()) {
                    prevent_default();
                }
            }
        };
        let close_nav = {
            let store = store.clone();
            move |()| {
                act(store, |agenda| agenda.is_nav_open = false);
                focus_later("[data-sheet-open=\"calendars\"]");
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
                            .look(Look::new().flex().min_w_0().flex_1())
                            .inert(inert_of(is_nav_shown).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().sidebar)
                                            .flex()
                                            .w(rems(15.0))
                                            .flex_shrink_0()
                                            .p_3()
                                            .below_container(px(896.0), |look| look.hidden()),
                                    )
                                    .role(Role::Complementary)
                                    .aria_label("Calendars")
                                    .child(Sidebar::new(store)),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().flex_1().flex_col())
                                    .role(Role::Main)
                                    .child(Toolbar::new(store).is_narrow(is_narrow))
                                    .map(|parent| {
                                        if is_narrow {
                                            return parent.child(DayAgenda::new(store));
                                        }
                                        parent.child(TimeGrid::new(store))
                                    }),
                            ),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("calendars")
                            .label("Calendars")
                            .close_label("Close the calendars")
                            .side(InlineSheetSide::Start)
                            .is_open(is_nav_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                            .on_close(close_nav)
                            .when(is_narrow, |parent| parent.child(Sidebar::new(store))),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(EventForm::new(store))
            .child(narrow.probe())
    }
}
