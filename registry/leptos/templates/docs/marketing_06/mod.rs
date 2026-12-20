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

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, ScrollBehavior, ScrollToOptions};
use ndekoui_leptos::aria_interactions::focus_without_scrolling;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::motion::use_travel_group;
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_is_narrow::use_is_narrow;
use crate::components::hooks::use_session::{SessionConfig, use_session};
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
use self::session::{DocsAction, LOOP_AFTER_MS, Route, TOP, initial, reducer, resting, script};

/// A heading counts as read once it rises above this line of the frame.
const READ_LINE_PX: f64 = 96.0;

/// Where a heading lands after a jump, just under the read line.
const LANDING_PX: f64 = 64.0;

const COPIED_FOR_MS: u64 = 1600;

/// The width of the `@3xl` container step, where the sidebar takes the place of the sheet.
const SIDEBAR_FROM_REM: f64 = 48.0;

/// The id a heading carries in the page, unique for each copy of the template.
fn heading_id_of(base_id: &str, heading_id: &str) -> String {
    format!("{base_id}-{heading_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn page_id_of(route: Route) -> Option<PageId> {
    let Route::Page(page_id) = route else {
        return None;
    };
    Some(page_id)
}

/// The heading the rail marks, once the page it belongs to is the one on screen.
fn active_heading_of(page: &'static DocPageContent, active_id: &'static str) -> &'static str {
    let is_on_page = page.sections.iter().any(|section| section.id == active_id);
    if is_on_page {
        return active_id;
    }
    page.sections[0].id
}

fn read_heading_of(frame: &Element, page: &'static DocPageContent) -> &'static str {
    let frame_top = frame.get_bounding_client_rect().top();
    let mut active = page.sections[0].id;
    for section in page.sections {
        let selector = format!("[data-heading=\"{}\"]", section.id);
        let found = frame.query_selector(&selector).ok().flatten();
        let Some(heading) = found else {
            continue;
        };
        let top = heading.get_bounding_client_rect().top() - frame_top;
        let is_read = top <= READ_LINE_PX;
        if is_read {
            active = section.id;
        }
    }
    active
}

/// Scrolls the frame to the heading of `heading_id`, or to the top, and gives back the heading.
fn scroll_frame_to(
    frame: &Element,
    heading_id: &str,
    should_reduce_motion: bool,
) -> Option<HtmlElement> {
    let options = ScrollToOptions::new();
    if heading_id == TOP {
        options.set_top(0.0);
        options.set_behavior(ScrollBehavior::Auto);
        frame.scroll_to_with_scroll_to_options(&options);
        return None;
    }
    let selector = format!("[data-heading=\"{heading_id}\"]");
    let found = frame.query_selector(&selector).ok().flatten()?;
    let heading = found.dyn_into::<HtmlElement>().ok()?;
    let heading_top = heading.get_bounding_client_rect().top();
    let frame_top = frame.get_bounding_client_rect().top();
    let scrolled = f64::from(frame.scroll_top());
    let top = heading_top - frame_top + scrolled - LANDING_PX;
    let behavior = scroll_behavior_of(should_reduce_motion);
    options.set_top(top);
    options.set_behavior(behavior);
    frame.scroll_to_with_scroll_to_options(&options);
    Some(heading)
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the template, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// Product docs: a home with a search over every page, pages with their contents, a sidebar that
/// a sheet holds on narrow screens, and an install section for each package manager.
#[component]
pub fn Marketing06() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let pressed = session.pressed;
    let act = session.act;
    let restart = session.restart;
    let take_over = session.take_over;
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_narrow = use_is_narrow(node_ref, SIDEBAR_FROM_REM);
    let base_id = use_id();
    let search_id = format!("{base_id}-search");
    let base_id = StoredValue::new(base_id);
    let search_id = StoredValue::new(search_id);
    let frame_ref = NodeRef::<Div>::new();
    let pending_frame = StoredValue::new(None::<AnimationFrameRequestHandle>);
    let active_id = RwSignal::new("");
    let command_timer = use_timeouts();
    let page_id = Memo::new(move |_| state.with(|state| page_id_of(state.route)));
    let is_home = Memo::new(move |_| page_id.with(Option::is_none));
    let is_nav_open = Memo::new(move |_| state.with(|state| state.is_nav_open));
    let is_sheet_shown = Signal::derive(move || {
        let has_sidebar = !is_home.get();
        let can_show_sheet = is_narrow.get() && has_sidebar;
        can_show_sheet && is_nav_open.get()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let message = Signal::derive(move || {
        let spoken = state.with(|state| state.spoken.clone());
        spoken_unless(is_autoplaying.get(), &spoken).to_string()
    });
    let query = Signal::derive(move || state.with(|state| state.query.clone()));
    let read_request = Memo::new(move |_| state.with(|state| state.read_request));
    let read_to = Memo::new(move |_| state.with(|state| state.read_to));
    let manager = Memo::new(move |_| state.with(|state| state.manager));
    let install_tab = Memo::new(move |_| state.with(|state| state.install_tab));
    let is_command_copied = Memo::new(move |_| state.with(|state| state.is_command_copied));
    // Effects run after mount, and never on the server. The scroll waits a frame, so the page it
    // goes to is drawn first.
    Effect::new(move |_| {
        let request = read_request.get();
        let heading = read_to.get();
        let should_reduce = should_reduce_motion.get();
        if request == 0 {
            return;
        }
        request_animation_frame(move || {
            let Some(frame) = frame_ref.get_untracked() else {
                return;
            };
            scroll_frame_to(&frame, heading, should_reduce);
        });
    });
    Effect::new(move |_| {
        let is_copied = is_command_copied.get();
        command_timer.clear_all();
        if !is_copied {
            return;
        }
        command_timer.schedule(move || act.run(DocsAction::CommandReset), COPIED_FOR_MS);
    });
    on_cleanup(move || {
        let handle = pending_frame.try_get_value().flatten();
        if let Some(handle) = handle {
            handle.cancel();
        }
    });
    // The page changes under the pointer of a person, so the keyboard starts reading from the top
    // of the new one.
    let start_reading = move || focus_later(node_ref, "[data-frame]");
    let open_page = Callback::new(move |page_id: PageId| {
        let route = Route::Page(page_id);
        act.run(DocsAction::Opened {
            route,
            heading: None,
        });
        start_reading();
    });
    let open_home = Callback::new(move |()| {
        act.run(DocsAction::Opened {
            route: Route::Home,
            heading: None,
        });
        start_reading();
    });
    let open_result = Callback::new(move |result: SearchResult| {
        let route = Route::Page(result.entry.page_id);
        let heading = result.entry.heading_id;
        act.run(DocsAction::Opened { route, heading });
        start_reading();
    });
    let open_first_result = Callback::new(move |()| {
        let typed = state.with_untracked(|state| state.query.clone());
        let results = search_of(&typed);
        let Some(first) = results.into_iter().next() else {
            return;
        };
        open_result.run(first);
    });
    let search = Callback::new(move |query: String| act.run(DocsAction::Searched { query }));
    let measure_reading = move || {
        pending_frame.set_value(None);
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let Some(shown_id) = page_id.get_untracked() else {
            return;
        };
        let page = page_of(shown_id);
        let read_id = read_heading_of(&frame, page);
        let is_new = active_id.get_untracked() != read_id;
        if is_new {
            active_id.set(read_id);
        }
    };
    // The rail follows the scroll at most once a frame.
    let follow_reading = move |_: ev::Event| {
        let is_waiting = pending_frame.with_value(Option::is_some);
        if is_waiting {
            return;
        }
        let handle = request_animation_frame_with_handle(measure_reading).ok();
        pending_frame.set_value(handle);
    };
    let yield_to_wheel = move |_: ev::WheelEvent| {
        if is_autoplaying.get_untracked() {
            take_over.run(());
        }
    };
    // A jump also hands the focus to the heading, so the keyboard reads on from there.
    let jump_to = Callback::new(move |heading_id: &'static str| {
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        let should_reduce = should_reduce_motion.get_untracked();
        let heading = scroll_frame_to(&frame, heading_id, should_reduce);
        if let Some(heading) = heading {
            focus_without_scrolling(&heading);
        }
    });
    let copy_command = Callback::new(move |()| {
        let command = init_command_of(manager.get_untracked());
        spawn_local(async move {
            let is_copied = write_text(&command).await;
            if !is_copied {
                return;
            }
            act.try_run(DocsAction::CommandCopied);
        });
    });
    let open_sheet = Callback::new(move |()| {
        act.run(DocsAction::Nav { is_open: true });
        focus_later(node_ref, "[data-sheet-nav] input");
    });
    let close_sheet = Callback::new(move |()| {
        act.run(DocsAction::Nav { is_open: false });
        focus_later(node_ref, "[data-sheet-trigger]");
    });
    let replay = Callback::new(move |()| {
        if let Some(frame) = frame_ref.get_untracked() {
            frame.set_scroll_top(0);
        }
        restart.run(());
    });
    let pick_manager =
        Callback::new(move |manager: Manager| act.run(DocsAction::ManagerPicked { manager }));
    let pick_tab = Callback::new(move |tab: InstallTab| act.run(DocsAction::TabPicked { tab }));
    let install = InstallControls {
        manager: manager.into(),
        tab: install_tab.into(),
        is_command_copied: is_command_copied.into(),
        pressed,
        on_pick_manager: pick_manager,
        on_pick_tab: pick_tab,
        on_copy_command: copy_command,
    };
    let nav = move || {
        view! {
            <DocsNav
                search_id=search_id.get_value()
                query=query
                page_id=page_id
                pressed=pressed
                on_search=search
                on_enter=open_first_result
                on_open_result=open_result
                on_open_page=open_page
            />
        }
    };
    let sidebar_nav = move || {
        let is_shown = !is_narrow.get();
        is_shown.then(nav)
    };
    let sheet_nav = move || {
        let has_page = !is_home.get();
        let is_shown = is_narrow.get() && has_page;
        is_shown.then(nav)
    };
    let sidebar = move || {
        let is_shown = !is_home.get();
        is_shown.then(|| {
            view! {
                <aside
                    aria-label="Sidebar"
                    class="hairline-r border-border hidden w-64 shrink-0 overflow-y-auto p-4 @3xl:block"
                >
                    {sidebar_nav}
                </aside>
            }
        })
    };
    let home = move || {
        let is_shown = is_home.get();
        is_shown.then(|| {
            view! {
                <HomePage
                    search_id=search_id.get_value()
                    query=query
                    pressed=pressed
                    on_search=search
                    on_enter=open_first_result
                    on_open_result=open_result
                    on_open_page=open_page
                />
            }
        })
    };
    // React keeps the page mounted from one page to the next, so the rail's marker travels between
    // them: its group lives as long as a page is on screen.
    let doc_page = move || {
        let is_shown = !is_home.get();
        is_shown.then(|| {
            let marker = use_travel_group();
            let shown_page = move || {
                let shown_id = page_id.get()?;
                let page = page_of(shown_id);
                let marked_id = Signal::derive(move || active_heading_of(page, active_id.get()));
                let view = view! {
                    <DocPage
                        page=page
                        active_id=marked_id
                        pressed=pressed
                        install=install
                        base_id=base_id.get_value()
                        marker=marker
                        on_jump=jump_to
                        on_open_page=open_page
                        on_open_home=open_home
                    />
                };
                Some(view)
            };
            shown_page.into_any()
        })
    };
    let body = view! {
        <div inert=move || is_sheet_shown.get() class="flex min-h-0 flex-1 flex-col">
            <DocsHeader
                is_home=is_home
                pressed=pressed
                can_replay=can_replay
                on_open_home=open_home
                on_open_menu=open_sheet
                on_replay=replay
            />
            <div class="flex min-h-0 flex-1">
                {sidebar}
                <div
                    node_ref=frame_ref
                    data-frame="true"
                    tabindex="-1"
                    on:scroll=follow_reading
                    on:wheel=yield_to_wheel
                    class="relative min-h-0 flex-1 overflow-y-auto overscroll-contain outline-none"
                >
                    {home}
                    {doc_page}
                </div>
            </div>
        </div>
    }
    .into_any();
    view! {
        <div
            node_ref=node_ref
            class="bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden"
        >
            {body}
            <InlineSheet
                side=InlineSheetSide::Start
                is_open=is_sheet_shown
                on_close=close_sheet
                label="Docs"
                close_label="Close the docs menu"
                class="z-40 @3xl:hidden"
                panel_class="gap-2 overflow-y-auto p-3"
            >
                <div data-sheet-nav="true" class="px-1 pb-2">
                    {sheet_nav}
                </div>
            </InlineSheet>
            <LiveRegion message=message />
        </div>
    }
}
