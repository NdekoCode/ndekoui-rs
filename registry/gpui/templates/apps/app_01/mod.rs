pub mod data;
pub mod dom;
pub mod model;
pub mod nav_rail;
pub mod now_playing;
pub mod pages;
pub mod parts;
pub mod side_panel;
pub mod store;
pub mod track_list;

use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::effect::{on_cleanup, start_interval, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{MenuIcon, PlaylistIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::live_region::LiveRegion;

use self::dom::{focus_later, has_command, hold_typing, key_of};
use self::model::{Panel, first_player};
use self::nav_rail::NavRail;
use self::now_playing::NowPlaying;
use self::pages::PageView;
use self::side_panel::SidePanel;
use self::store::{Store, act};

const SHEETS_BELOW_REM: f64 = 56.0;

const TICK_MS: u64 = 500;

const TICK_SECONDS: f64 = 0.5;

const SEEK_STEP: f64 = 10.0;

fn root_look() -> Look {
    Look::new()
        .bg(theme().sidebar)
        .text_color(theme().foreground)
        .container()
        .h(vh(100.0))
        .min_h(rems(40.0))
        .w_full()
}

fn main_look() -> Look {
    Look::new()
        .bg(theme().background)
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .overflow_hidden()
        .at_container(px(896.0), |look| {
            look.ring(theme().hairline, theme().border)
                .rounded(theme().radius_xl)
                .shadow_css(&[
                    BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))
                ])
        })
}

fn press_shortcut(store: Store, key: &str) -> bool {
    match key {
        "k" => act(store, |player| player.toggle()),
        "j" => act(store, |player| player.seek(player.elapsed - SEEK_STEP)),
        "l" => act(store, |player| player.seek(player.elapsed + SEEK_STEP)),
        "n" => act(store, |player| player.next()),
        "p" => act(store, |player| player.previous()),
        "s" => act(store, |player| player.toggle_shuffle()),
        "m" => act(store, |player| player.is_muted = !player.is_muted),
        "/" => focus_later("[data-music-search]"),
        _ => return false,
    }
    true
}

fn inert_of(is_inert: bool) -> Option<bool> {
    is_inert.then_some(true)
}

struct TopBar {
    key: Key,
    store: Store,
    on_open_nav: EventHandler<()>,
    on_open_queue: EventHandler<()>,
}

component!(TopBar);

impl TopBar {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            on_open_nav: Callback::new(|_| {}),
            on_open_queue: Callback::new(|_| {}),
        }
    }

    pub fn on_open_nav(mut self, on_open_nav: impl Fn(()) + 'static) -> Self {
        self.on_open_nav = Callback::new(on_open_nav);
        self
    }

    pub fn on_open_queue(mut self, on_open_queue: impl Fn(()) + 'static) -> Self {
        self.on_open_queue = Callback::new(on_open_queue);
        self
    }
}

impl RenderOnce for TopBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            on_open_nav,
            on_open_queue,
            ..
        } = self;

        let query = store.read().query.clone();
        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                hold_typing(&event);
                if html::key_of(&event) == WebKey::Escape {
                    act(store, |player| player.query = String::new());
                }
            }
        };
        div()
            .look(
                Look::new()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .pt_3()
                    .at_container(px(896.0), |look| look.px_4()),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Open the library")
                    .data("sheet-open=library", true)
                    .on_click(move |_| on_open_nav.call(()))
                    .child(MenuIcon::new()),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .min_w_0()
                            .flex_1()
                            .at_container(px(896.0), |look| look.max_w_96()),
                    )
                    .role(Role::Search)
                    .child(
                        SearchIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .pointer_events_none()
                                .absolute()
                                .top_1_2()
                                .left_2p5()
                                .size_4()
                                .translate_y(relative(-0.5)),
                        ),
                    )
                    .child(
                        Input::new()
                            .look(Look::new().pl_8().pr_9())
                            .r#type("search")
                            .data("music-search", true)
                            .aria_label("Search songs, albums and artists")
                            .placeholder("Search your music")
                            .value(query)
                            .on_value_change(move |text: String| {
                                act(store, |player| player.query = text)
                            })
                            .on_key_down(press),
                    )
                    .child(
                        Kbd::new()
                            .look(
                                Look::new()
                                    .pointer_events_none()
                                    .absolute()
                                    .top_1_2()
                                    .right_2()
                                    .translate_y(relative(-0.5))
                                    .below_container(px(448.0), |look| look.hidden()),
                            )
                            .child("/"),
                    ),
            )
            .child(
                Button::new()
                    .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Icon)
                    .aria_label("Open the queue and lyrics")
                    .data("sheet-open=queue", true)
                    .on_click(move |_| on_open_queue.call(()))
                    .child(PlaylistIcon::new()),
            )
    }
}

pub struct App01 {
    key: Key,
}

component!(App01);
ndekoui_gpui::default_new!(App01);

#[allow(dead_code)]
impl App01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for App01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let store: Store = use_signal(window, cx, first_player);
        let narrow = use_is_narrow(window, cx, SHEETS_BELOW_REM);
        let is_queue_open = use_signal(window, cx, || false);
        let is_playing = use_memo(window, cx, {
            let store = store.clone();
            move || store.read().is_playing
        });
        let is_narrow = narrow.is_narrow();
        let is_nav_shown = is_narrow && store.read().is_nav_open;
        let is_queue_shown = is_narrow && is_queue_open();
        let is_behind = is_nav_shown || is_queue_shown;
        let panel = store.read().panel;
        let sheet_panel = panel.unwrap_or(Panel::Queue);
        let message = store.read().message.clone();

        use_cleanup_effect(window, cx, {
            let store = store.clone();
            move || {
                if !is_playing() {
                    return;
                }
                let beat = {
                    let store = store.clone();
                    move || act(store, |player| player.tick(TICK_SECONDS))
                };
                let timer = start_interval(beat, TICK_MS);
                on_cleanup(move || timer.clear());
            }
        });

        let press = {
            let store = store.clone();
            move |event: KeyDownEvent| {
                if has_command(&event) {
                    return;
                }
                let is_handled = press_shortcut(store, &key_of(&event));
                if is_handled {
                    prevent_default();
                }
            }
        };
        let open_nav = {
            let store = store.clone();
            move |()| {
                act(store, |player| player.is_nav_open = true);
                focus_later("[data-sheet-close=\"library\"]");
            }
        };
        let close_nav = {
            let store = store.clone();
            move |()| {
                act(store, |player| player.is_nav_open = false);
                focus_later("[data-sheet-open=\"library\"]");
            }
        };
        let open_queue = move |()| {
            is_queue_open.set(true);
            focus_later("[data-sheet-close=\"queue\"]");
        };
        let close_queue = move |()| {
            is_queue_open.set(false);
            focus_later("[data-sheet-open=\"queue\"]");
        };

        html::tag()
            .look(root_look())
            .tabindex(-1)
            .on_key_down(press)
            .child(
                div()
                    .look(
                        Look::new()
                            .relative()
                            .flex()
                            .h_full()
                            .flex_col()
                            .overflow_hidden(),
                    )
                    .child(
                        html::tag()
                            .look(Look::new().flex().min_h_0().flex_1().flex_col())
                            .inert(inert_of(is_behind).is_some())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_h_0()
                                            .flex_1()
                                            .gap_2()
                                            .at_container(px(896.0), |look| look.px_2().pt_2()),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .hidden()
                                                    .w_56()
                                                    .flex_shrink_0()
                                                    .at_container(px(896.0), |look| look.flex()),
                                            )
                                            .role(Role::Complementary)
                                            .aria_label("Library")
                                            .child(NavRail::new(store)),
                                    )
                                    .child(
                                        div()
                                            .look(main_look())
                                            .role(Role::Main)
                                            .child(
                                                TopBar::new(store)
                                                    .on_open_nav(open_nav)
                                                    .on_open_queue(open_queue),
                                            )
                                            .child(PageView::new(store)),
                                    )
                                    .when_some(panel, |parent, panel| {
                                        parent.child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .hidden()
                                                        .w_72()
                                                        .flex_shrink_0()
                                                        .p_1()
                                                        .transition(
                                                            Moves::OPACITY,
                                                            200,
                                                            Curve::Default,
                                                        )
                                                        .at_container(px(896.0), |look| look.flex())
                                                        .starting(|look| look.opacity(0.0)),
                                                )
                                                .role(Role::Complementary)
                                                .aria_label("Queue and lyrics")
                                                .child(SidePanel::new(store, panel)),
                                        )
                                    }),
                            )
                            .child(NowPlaying::new(store)),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("library")
                            .label("Library")
                            .close_label("Close the library")
                            .side(InlineSheetSide::Start)
                            .is_open(is_nav_shown)
                            .panel_look(Look::new().bg(theme().sidebar).gap_1().p_3())
                            .on_close(close_nav)
                            .when(is_narrow, |parent| parent.child(NavRail::new(store))),
                    )
                    .child(
                        InlineSheet::new()
                            .look(Look::new().at_container(px(896.0), |look| look.hidden()))
                            .name("queue")
                            .label("Queue and lyrics")
                            .close_label("Close the queue")
                            .side(InlineSheetSide::Bottom)
                            .is_open(is_queue_shown)
                            .panel_look(Look::new().bg(theme().sidebar).h_4_5().gap_1().p_3())
                            .on_close(close_queue)
                            .when(is_narrow, |parent| {
                                parent.child(SidePanel::new(store, sheet_panel))
                            }),
                    )
                    .child(LiveRegion::new().message(message)),
            )
            .child(narrow.probe())
    }
}
