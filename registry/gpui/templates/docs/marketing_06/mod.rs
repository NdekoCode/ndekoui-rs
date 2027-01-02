pub mod callout;
pub mod code_block;
pub mod data;
pub mod doc_blocks;
pub mod doc_page;
pub mod docs_header;
pub mod docs_nav;
pub mod home_page;
pub mod inline_text;
pub mod install;
pub mod on_this_page;
pub mod page_footer;
pub mod pages;
pub mod search;
pub mod search_field;
pub mod search_results;
pub mod session;

use gpui::{Role, ScrollEvent};
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;
use ndekoui_gpui::time::wait_ms;
use ndekoui_gpui::{html, page};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;

use self::data::{InstallTab, Manager};
use self::doc_page::DocPage;
use self::docs_header::DocsHeader;
use self::docs_nav::DocsNav;
use self::home_page::HomePage;
use self::install::{InstallControls, init_command_of};
use self::pages::{DocPage as DocPageContent, PageId, page_of};
use self::search::{SearchResult, search_of};
use self::session::{
    DocsAction, DocsState, LOOP_AFTER_MS, Route, TOP, initial, reducer, resting, script,
};

const COPIED_FOR_MS: u64 = 1600;

const SIDEBAR_FROM_REM: f64 = 48.0;

fn heading_id_of(base_id: &str, heading_id: &str) -> String {
    format!("{base_id}-{heading_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn target_of(heading_id: &'static str) -> Option<&'static str> {
    if heading_id == TOP {
        return None;
    }
    Some(heading_id)
}

fn doc_page_of(route: Route) -> Option<&'static DocPageContent> {
    let Route::Page(page_id) = route else {
        return None;
    };
    Some(page_of(page_id))
}

fn active_heading_of(page: &'static DocPageContent, active_id: &'static str) -> &'static str {
    let is_on_page = page.sections.iter().any(|section| section.id == active_id);
    if is_on_page {
        return active_id;
    }
    page.sections[0].id
}

fn scroll_frame_to(heading_id: Option<&'static str>, behavior: &'static str, should_focus: bool) {
    scroll_frame_script(heading_id, behavior, should_focus);
}

fn focus_later(selector: &'static str) {
    page::focus_on(selector);
}

async fn name_read_heading(
    script: Script,
    session: Session<DocsState, DocsAction>,
    active_id: Signal<&'static str>,
) {
    loop {
        let received = script.recv::<String>().await;
        let Ok(heading_id) = received else {
            return;
        };
        let route = session.state().route;
        let Some(page) = doc_page_of(route) else {
            continue;
        };
        let found = page
            .sections
            .iter()
            .find(|section| section.id == heading_id);
        let Some(section) = found else {
            continue;
        };
        active_id.set(section.id);
    }
}

fn follow_reading(
    session: Session<DocsState, DocsAction>,
    active_id: Signal<&'static str>,
) -> Script {
    let running = follow_reading_script();
    spawn(name_read_heading(running, session, active_id));
    running
}

fn stop_script(script: CopyValue<Option<Script>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

pub struct Marketing06 {
    key: Key,
}

component!(Marketing06);
ndekoui_gpui::default_new!(Marketing06);

#[allow(dead_code)]
impl Marketing06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Marketing06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let narrow = use_is_narrow(window, cx, SIDEBAR_FROM_REM);
        let base_id = use_id(window, cx);
        let active_id = use_signal(window, cx, || "");
        let reading = use_hook(window, cx, || CopyValue::new(None::<Script>));
        let command_timer = use_timeouts(window, cx);
        let state = session.state();
        let is_autoplaying = session.is_autoplaying();
        let pressed = session.pressed();
        let should_reduce = should_reduce_motion();
        let page = doc_page_of(state.route);
        let is_home = page.is_none();
        let has_sidebar = !is_home;
        let is_narrow = narrow.is_narrow();
        let can_show_sheet = is_narrow && has_sidebar;
        let is_sheet_shown = can_show_sheet && state.is_nav_open;
        let can_replay = session.is_finished() && !is_autoplaying;
        let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
        let search_id = format!("{base_id}-search");
        use_effect(window, cx, {
            let active_id = active_id.clone();
            let reading = reading.clone();
            let session = session.clone();
            move || {
                stop_script(reading);
                let running = follow_reading(session, active_id);
                reading.set(Some(running));
            }
        });
        use_drop(window, cx, move || stop_script(reading));
        use_reactive_effect(
            window,
            cx,
            (state.read_request, state.read_to, should_reduce),
            move |(request, heading, should_reduce)| {
                if request == 0 {
                    return;
                }
                let target = target_of(heading);
                let behavior = scroll_behavior_of(should_reduce);
                scroll_frame_to(target, behavior, false);
            },
        );
        use_reactive_effect(window, cx, (state.is_command_copied,), {
            let session = session.clone();
            move |(is_copied,)| {
                command_timer.clear_all();
                if !is_copied {
                    return;
                }
                command_timer.schedule(
                    {
                        let session = session.clone();
                        move || session.act(DocsAction::CommandReset)
                    },
                    COPIED_FOR_MS,
                );
            }
        });
        let start_reading = move || focus_later("[data-frame]");
        let open_page = {
            let session = session.clone();
            let start_reading = start_reading.clone();
            move |page_id: PageId| {
                let route = Route::Page(page_id);
                session.act(DocsAction::Opened {
                    route,
                    heading: None,
                });
                start_reading();
            }
        };
        let open_home = {
            let session = session.clone();
            let start_reading = start_reading.clone();
            move |()| {
                session.act(DocsAction::Opened {
                    route: Route::Home,
                    heading: None,
                });
                start_reading();
            }
        };
        let open_result = {
            let session = session.clone();
            move |result: SearchResult| {
                let route = Route::Page(result.entry.page_id);
                let heading = result.entry.heading_id;
                session.act(DocsAction::Opened { route, heading });
                start_reading();
            }
        };
        let open_first_result = {
            let open_result = open_result.clone();
            let session = session.clone();
            move |()| {
                let typed = session.state().query;
                let results = search_of(&typed);
                let Some(first) = results.into_iter().next() else {
                    return;
                };
                open_result(first);
            }
        };
        let search = {
            let session = session.clone();
            move |query: String| session.act(DocsAction::Searched { query })
        };
        let yield_to_wheel = {
            let session = session.clone();
            move |_: ScrollEvent| {
                if session.is_autoplaying() {
                    session.take_over();
                }
            }
        };
        let jump_to = move |heading_id: &'static str| {
            let behavior = scroll_behavior_of(should_reduce_motion());
            scroll_frame_to(Some(heading_id), behavior, true);
        };
        let copy_command = use_callback(window, cx, {
            let session = session.clone();
            move |()| {
                let manager = session.state().manager;
                let command = init_command_of(manager);
                spawn({
                    let session = session.clone();
                    async move {
                        let is_copied = write_text(command).await;
                        if !is_copied {
                            return;
                        }
                        session.act(DocsAction::CommandCopied);
                    }
                });
            }
        });
        let pick_manager = use_callback(window, cx, {
            let session = session.clone();
            move |manager: Manager| session.act(DocsAction::ManagerPicked { manager })
        });
        let pick_tab = use_callback(window, cx, {
            let session = session.clone();
            move |tab: InstallTab| session.act(DocsAction::TabPicked { tab })
        });
        let open_sheet = {
            let session = session.clone();
            move |()| {
                session.act(DocsAction::Nav { is_open: true });
                focus_later("[data-docs-search]");
            }
        };
        let close_sheet = {
            let session = session.clone();
            move |()| {
                session.act(DocsAction::Nav { is_open: false });
                focus_later("[data-sheet-trigger]");
            }
        };
        let replay = {
            let session = session.clone();
            move |()| {
                scroll_frame_to(None, "auto", false);
                session.restart();
            }
        };
        let install = InstallControls {
            manager: state.manager,
            tab: state.install_tab,
            is_command_copied: state.is_command_copied,
            pressed,
            on_pick_manager: pick_manager,
            on_pick_tab: pick_tab,
            on_copy_command: copy_command,
        };
        let nav_of = |page_id: PageId| {
            DocsNav::new(page_id)
                .search_id(search_id.clone())
                .query(state.query.clone())
                .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                .on_search(search)
                .on_enter(open_first_result)
                .on_open_result(open_result)
                .on_open_page(open_page)
                .into_any_element()
        };
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .relative()
                    .flex()
                    .h(vh(100.0))
                    .min_h(rems(36.0))
                    .w_full()
                    .flex_col()
                    .overflow_hidden(),
            )
            .child(
                html::tag()
                    .look(Look::new().flex().min_h_0().flex_1().flex_col())
                    .inert(is_sheet_shown)
                    .child(
                        DocsHeader::new()
                            .is_home(is_home)
                            .when_some(pressed, |parent, pressed| parent.pressed(pressed))
                            .can_replay(can_replay)
                            .on_open_home(open_home)
                            .on_open_menu(open_sheet)
                            .on_replay(replay),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_h_0().flex_1())
                            .when_some(page, |parent, page| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .hairline_r()
                                                .border_color(theme().border)
                                                .hidden()
                                                .w_64()
                                                .flex_shrink_0()
                                                .overflow_y_scroll()
                                                .p_4()
                                                .at_container(px(768.0), |look| look.block()),
                                        )
                                        .role(Role::Complementary)
                                        .aria_label("Sidebar")
                                        .when(!is_narrow, |parent| parent.child(nav_of(page.id))),
                                )
                            })
                            .child(
                                html::tag()
                                    .look(
                                        Look::new()
                                            .relative()
                                            .min_h_0()
                                            .flex_1()
                                            .overflow_y_scroll(),
                                    )
                                    .data("frame", true)
                                    .tabindex(-1)
                                    .on_wheel(yield_to_wheel)
                                    .when(is_home, |parent| {
                                        parent.child(
                                            HomePage::new()
                                                .search_id(search_id.clone())
                                                .query(state.query.clone())
                                                .when_some(pressed, |parent, pressed| {
                                                    parent.pressed(pressed)
                                                })
                                                .on_search(search)
                                                .on_enter(open_first_result)
                                                .on_open_result(open_result)
                                                .on_open_page(open_page),
                                        )
                                    })
                                    .when_some(page, |parent, page| {
                                        parent.child(
                                            DocPage::new(page, install)
                                                .active_id(active_heading_of(page, active_id()))
                                                .when_some(pressed, |parent, pressed| {
                                                    parent.pressed(pressed)
                                                })
                                                .base_id(base_id.clone())
                                                .on_jump(jump_to)
                                                .on_open_page(open_page)
                                                .on_open_home(open_home),
                                        )
                                    }),
                            ),
                    ),
            )
            .child(
                InlineSheet::new()
                    .look(
                        Look::new()
                            .z(40)
                            .at_container(px(768.0), |look| look.hidden()),
                    )
                    .side(InlineSheetSide::Start)
                    .is_open(is_sheet_shown)
                    .on_close(close_sheet)
                    .label("Docs")
                    .close_label("Close the docs menu")
                    .panel_look(Look::new().gap_2().overflow_y_scroll().p_3())
                    .child(
                        html::tag()
                            .look(Look::new().px_1().pb_2())
                            .data("sheet-nav", true)
                            .when_some(page, |parent, page| {
                                parent.when(is_narrow, |parent| parent.child(nav_of(page.id)))
                            }),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(session.probe())
            .child(narrow.probe())
    }
}

const READING_LINE_PX: f64 = 96.0;

fn follow_reading_script() -> Script {
    Script::run(|item| async move {
        let mut last = None;
        while !item.has_heard() {
            let index = page::read_index("[data-heading]", READING_LINE_PX);
            let headings = page::places_of("[data-heading]");
            if let Some(heading) = headings.get(index)
                && last.as_ref() != Some(&heading.value)
            {
                last = Some(heading.value.clone());
                let _ = item.send(heading.value.clone());
            }
            wait_ms(100).await;
        }
    })
}

const HEADING_GAP_PX: f64 = 64.0;

fn scroll_frame_script(heading_id: Option<&'static str>, behavior: &str, takes_focus: bool) {
    let glides = behavior == "smooth";
    let Some(heading_id) = heading_id else {
        page::scroll_around_to("[data-heading]", 0.0, glides);
        return;
    };
    let heading = format!("[data-heading=\"{heading_id}\"]");
    page::start_on(&heading, HEADING_GAP_PX, glides);
    if takes_focus {
        page::focus_on(&heading);
    }
}
