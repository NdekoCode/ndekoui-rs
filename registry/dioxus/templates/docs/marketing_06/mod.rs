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

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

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

/// The width of the `@3xl` container step, where the sidebar takes the place of the sheet.
const SIDEBAR_FROM_REM: f64 = 48.0;

/// Follows the scroll of the template's frame at most once a frame, and sends the id of the
/// heading being read when it changes: the first heading of the page, or the last one that rose
/// above 96px from the top of the frame. It takes the template's autoplay mark, and stops at its
/// next message.
const FOLLOW_READING: &str = r#"
const mark = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] [data-frame]`);
if (!frame) {
  await dioxus.recv();
  return;
}
const readId = () => {
  const frameTop = frame.getBoundingClientRect().top;
  const headings = Array.from(frame.querySelectorAll("[data-heading]"));
  let active = headings[0]?.dataset.heading ?? null;
  for (const heading of headings) {
    const top = heading.getBoundingClientRect().top - frameTop;
    if (top <= 96) {
      active = heading.dataset.heading;
    }
  }
  return active;
};
let pending = 0;
let sent = null;
const measure = () => {
  pending = 0;
  const id = readId();
  if (id !== null && id !== sent) {
    sent = id;
    dioxus.send(id);
  }
};
const follow = () => {
  if (pending !== 0) {
    return;
  }
  pending = requestAnimationFrame(measure);
};
frame.addEventListener("scroll", follow, { passive: true });
await dioxus.recv();
cancelAnimationFrame(pending);
frame.removeEventListener("scroll", follow);
"#;

/// Scrolls the template's frame to a heading, landing it 64px under the top of the frame, just
/// under the read line, or at once to the top when no heading is named, then focuses the heading
/// when asked. It takes the template's autoplay mark, the heading's id or null, the scroll
/// behaviour and whether to focus.
const SCROLL_FRAME: &str = r#"
const [mark, headingId, behavior, shouldFocus] = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] [data-frame]`);
if (!frame) {
  return;
}
if (headingId === null) {
  frame.scrollTo({ top: 0, behavior: "auto" });
  return;
}
const heading = frame.querySelector(`[data-heading="${headingId}"]`);
if (!heading) {
  return;
}
const headingTop = heading.getBoundingClientRect().top;
const frameTop = frame.getBoundingClientRect().top;
const top = headingTop - frameTop + frame.scrollTop - 64;
frame.scrollTo({ top, behavior });
if (shouldFocus) {
  heading.focus({ preventScroll: true });
}
"#;

/// Focuses what a selector finds in the template, once the page has drawn the change. It takes
/// the template's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// The id a heading carries in the page, unique for each copy of the template.
fn heading_id_of(base_id: &str, heading_id: &str) -> String {
    format!("{base_id}-{heading_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// The heading a scroll goes to, none for the top of the page.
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

/// The heading the rail marks, once the page it belongs to is the one on screen.
fn active_heading_of(page: &'static DocPageContent, active_id: &'static str) -> &'static str {
    let is_on_page = page.sections.iter().any(|section| section.id == active_id);
    if is_on_page {
        return active_id;
    }
    page.sections[0].id
}

/// Scrolls the frame of the template `mark` names to the heading of `heading_id`, or to the top.
fn scroll_frame_to(
    mark: Option<String>,
    heading_id: Option<&'static str>,
    behavior: &'static str,
    should_focus: bool,
) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(SCROLL_FRAME);
    let _ = script.send((mark, heading_id, behavior, should_focus));
}

/// Focuses the element `selector` finds in the template, once the page has drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// Marks each heading the script reads, when it belongs to the page on screen.
async fn name_read_heading(
    mut script: Eval,
    session: Session<DocsState, DocsAction>,
    mut active_id: Signal<&'static str>,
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
    mark: String,
    session: Session<DocsState, DocsAction>,
    active_id: Signal<&'static str>,
) -> Eval {
    let running = document::eval(FOLLOW_READING);
    let _ = running.send(mark);
    spawn(name_read_heading(running, session, active_id));
    running
}

/// Tells a running script to stop.
fn stop_script(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// Product docs: a home with a search over every page, pages with their contents, a sidebar that
/// a sheet holds on narrow screens, and an install section for each package manager.
#[component]
pub fn Marketing06() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let should_reduce_motion = use_prefers_reduced_motion();
    let narrow = use_is_narrow(SIDEBAR_FROM_REM);
    let base_id = use_id();
    let active_id = use_signal(|| "");
    let mut reading = use_hook(|| CopyValue::new(None::<Eval>));
    let command_timer = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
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
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&mark,), move |(mark,)| {
        stop_script(reading);
        let Some(mark) = mark else {
            return;
        };
        let running = follow_reading(mark, session, active_id);
        reading.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_script(reading));
    let read = use_reactive(
        (&state.read_request, &state.read_to, &should_reduce),
        move |(request, heading, should_reduce)| {
            if request == 0 {
                return;
            }
            let target = target_of(heading);
            let behavior = scroll_behavior_of(should_reduce);
            scroll_frame_to(session.mark(), target, behavior, false);
        },
    );
    use_effect(read);
    let reset_command = use_reactive((&state.is_command_copied,), move |(is_copied,)| {
        command_timer.clear_all();
        if !is_copied {
            return;
        }
        command_timer.schedule(move || session.act(DocsAction::CommandReset), COPIED_FOR_MS);
    });
    use_effect(reset_command);
    // The page changes under the pointer of a person, so the keyboard starts reading from the top
    // of the new one.
    let start_reading = move || focus_later(session.mark(), "[data-frame]");
    let open_page = move |page_id: PageId| {
        let route = Route::Page(page_id);
        session.act(DocsAction::Opened {
            route,
            heading: None,
        });
        start_reading();
    };
    let open_home = move |()| {
        session.act(DocsAction::Opened {
            route: Route::Home,
            heading: None,
        });
        start_reading();
    };
    let open_result = move |result: SearchResult| {
        let route = Route::Page(result.entry.page_id);
        let heading = result.entry.heading_id;
        session.act(DocsAction::Opened { route, heading });
        start_reading();
    };
    let open_first_result = move |()| {
        let typed = session.state().query;
        let results = search_of(&typed);
        let Some(first) = results.into_iter().next() else {
            return;
        };
        open_result(first);
    };
    let search = move |query: String| session.act(DocsAction::Searched { query });
    let yield_to_wheel = move |_: WheelEvent| {
        if session.is_autoplaying() {
            session.take_over();
        }
    };
    // A jump also hands the focus to the heading, so the keyboard reads on from there.
    let jump_to = move |heading_id: &'static str| {
        let behavior = scroll_behavior_of(should_reduce_motion());
        scroll_frame_to(session.mark(), Some(heading_id), behavior, true);
    };
    let copy_command = use_callback(move |()| {
        let manager = session.state().manager;
        let command = init_command_of(manager);
        spawn(async move {
            let is_copied = write_text(command).await;
            if !is_copied {
                return;
            }
            session.act(DocsAction::CommandCopied);
        });
    });
    let pick_manager =
        use_callback(move |manager: Manager| session.act(DocsAction::ManagerPicked { manager }));
    let pick_tab = use_callback(move |tab: InstallTab| session.act(DocsAction::TabPicked { tab }));
    let open_sheet = move |()| {
        session.act(DocsAction::Nav { is_open: true });
        focus_later(session.mark(), "[data-sheet-nav] input");
    };
    let close_sheet = move |()| {
        session.act(DocsAction::Nav { is_open: false });
        focus_later(session.mark(), "[data-sheet-trigger]");
    };
    let replay = move |()| {
        scroll_frame_to(session.mark(), None, "auto", false);
        session.restart();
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
        rsx! {
            DocsNav {
                search_id: search_id.clone(),
                query: state.query.clone(),
                page_id,
                pressed,
                on_search: search,
                on_enter: open_first_result,
                on_open_result: open_result,
                on_open_page: open_page,
            }
        }
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            "data-ndekoui-narrow": narrow.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                narrow.on_mounted(event);
            },
            class: "bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden",
            div { inert: is_sheet_shown, class: "flex min-h-0 flex-1 flex-col",
                DocsHeader {
                    is_home,
                    pressed,
                    can_replay,
                    on_open_home: open_home,
                    on_open_menu: open_sheet,
                    on_replay: replay,
                }
                div { class: "flex min-h-0 flex-1",
                    if let Some(page) = page {
                        aside {
                            aria_label: "Sidebar",
                            class: "hairline-r border-border hidden w-64 shrink-0 overflow-y-auto p-4 @3xl:block",
                            if !is_narrow {
                                {nav_of(page.id)}
                            }
                        }
                    }
                    div {
                        "data-frame": "true",
                        tabindex: "-1",
                        onwheel: yield_to_wheel,
                        class: "relative min-h-0 flex-1 overflow-y-auto overscroll-contain outline-none",
                        if is_home {
                            HomePage {
                                search_id: search_id.clone(),
                                query: state.query.clone(),
                                pressed,
                                on_search: search,
                                on_enter: open_first_result,
                                on_open_result: open_result,
                                on_open_page: open_page,
                            }
                        }
                        if let Some(page) = page {
                            DocPage {
                                page,
                                active_id: active_heading_of(page, active_id()),
                                pressed,
                                install,
                                base_id: base_id.clone(),
                                on_jump: jump_to,
                                on_open_page: open_page,
                                on_open_home: open_home,
                            }
                        }
                    }
                }
            }
            InlineSheet {
                side: InlineSheetSide::Start,
                is_open: is_sheet_shown,
                on_close: close_sheet,
                label: "Docs",
                close_label: "Close the docs menu",
                class: "z-40 @3xl:hidden",
                panel_class: "gap-2 overflow-y-auto p-3",
                div { "data-sheet-nav": "true", class: "px-1 pb-2",
                    if let Some(page) = page {
                        if is_narrow {
                            {nav_of(page.id)}
                        }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
