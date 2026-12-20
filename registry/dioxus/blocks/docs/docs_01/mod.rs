pub mod copy_page;
pub mod data;
pub mod docs_nav;
pub mod install;
pub mod matching;
pub mod on_this_page;
pub mod page_text;
pub mod session;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowRightIcon, MenuIcon, TriangleAlertIcon};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetSide};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::copy_page::CopyPage;
use self::data::{
    CHECK_CODE, CHECK_TEXT, DOCS, HEADINGS, KEY_CODE, KEYS_TEXT, KEYS_WARNING, Manager, NEXT,
    NEXT_STEPS, NavItem, PAGE, PREVIOUS, REQUIREMENTS,
};
use self::docs_nav::DocsNav;
use self::install::{CodeLine, Install, init_command_of};
use self::on_this_page::OnThisPage;
use self::page_text::{TextFormat, page_text_of};
use self::session::{
    DocsAction, InstallTab, LOOP_AFTER_MS, TOP, initial, reducer, resting, script,
};

const COPIED_FOR_MS: u64 = 1600;

const FIRST_HEADING: &str = HEADINGS[0].id;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const NEIGHBOUR: &str =
    "group hover:bg-foreground/[0.02] flex flex-col gap-1 p-4 transition-colors duration-100";

const NEXT_END: &str = "@lg:items-end @lg:text-end";

const NEXT_STEP: &str = "group text-primary-ink inline-flex items-center gap-1.5 rounded-sm py-1 text-[15px] font-medium underline-offset-4 hover:underline";

const HEADING: &str = "rounded-sm text-xl font-semibold text-balance";

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

/// Follows the scroll of the block's frame at most once a frame, and sends the index of the
/// heading being read when it changes. A heading counts as read once it rises above 96px from the
/// top of the frame. The frame is the first `div` in the block's body, the sidebar being an
/// `aside`. It takes the block's autoplay mark, and stops at its next message.
const FOLLOW_READING: &str = r#"
const mark = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const frame = root?.querySelector(":scope > div > div");
if (!frame) {
  await dioxus.recv();
  return;
}
const readIndex = () => {
  const frameTop = frame.getBoundingClientRect().top;
  const headings = Array.from(frame.querySelectorAll("[data-heading]"));
  let active = 0;
  headings.forEach((heading, index) => {
    const top = heading.getBoundingClientRect().top - frameTop;
    if (top <= 96) {
      active = index;
    }
  });
  return active;
};
let pending = 0;
let sent = 0;
const measure = () => {
  pending = 0;
  const index = readIndex();
  if (index !== sent) {
    sent = index;
    dioxus.send(index);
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

/// Scrolls the block's frame to a heading, landing it 64px under the top of the frame, just under
/// the read line, or to the top when no heading is named, then focuses the heading when asked. It
/// takes the block's autoplay mark, the heading's id or null, the scroll behaviour and whether to
/// focus.
const SCROLL_FRAME: &str = r#"
const [mark, headingId, behavior, shouldFocus] = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > div > div`);
if (!frame) {
  return;
}
if (headingId === null) {
  frame.scrollTo({ top: 0, behavior });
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

/// Focuses what a selector finds in the block, once the page has drawn the change. It takes the
/// block's autoplay mark and the selector.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

/// Tells, while the sheet is open, each time the block grows to 768px, the width of the `@3xl`
/// container step where the sidebar takes the place of the sheet. It takes the block's autoplay
/// mark, and stops at its next message.
const WATCH_WIDTH: &str = r#"
const mark = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
if (!root) {
  await dioxus.recv();
  return;
}
const observer = new ResizeObserver(() => {
  if (root.clientWidth >= 768) {
    dioxus.send(true);
  }
});
observer.observe(root);
await dioxus.recv();
observer.disconnect();
"#;

/// Opens an address, relative to the page, in a new tab. It takes the address.
const OPEN_IN_NEW_TAB: &str = r#"
const href = await dioxus.recv();
const address = new URL(href, window.location.href);
window.open(address.href, "_blank", "noopener,noreferrer");
"#;

/// The id a heading carries in the page, unique for each copy of the block.
fn heading_id_of(base_id: &str, heading_id: &str) -> String {
    format!("{base_id}-{heading_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// The heading a demonstration scroll goes to, none for the top of the page.
fn target_of(heading_id: &'static str) -> Option<&'static str> {
    if heading_id == TOP {
        return None;
    }
    Some(heading_id)
}

fn title_of_heading(heading_id: &str) -> &'static str {
    let heading = HEADINGS.iter().find(|candidate| candidate.id == heading_id);
    let Some(heading) = heading else {
        return "";
    };
    heading.title
}

/// Scrolls the frame of the block `mark` names to the heading of `heading_id`, or to the top.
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

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

fn open_in_new_tab() {
    let script = document::eval(OPEN_IN_NEW_TAB);
    let _ = script.send(PAGE.href);
}

/// Names the heading at each index the script sends.
async fn name_read_heading(mut script: Eval, mut active_id: Signal<&'static str>) {
    loop {
        let received = script.recv::<usize>().await;
        let Ok(index) = received else {
            return;
        };
        let Some(heading) = HEADINGS.get(index) else {
            continue;
        };
        active_id.set(heading.id);
    }
}

fn follow_reading(mark: String, active_id: Signal<&'static str>) -> Eval {
    let running = document::eval(FOLLOW_READING);
    let _ = running.send(mark);
    spawn(name_read_heading(running, active_id));
    running
}

/// Closes the sheet each time the script says the block is wide enough for the sidebar.
async fn close_when_wide(mut script: Eval, mut is_sheet_open: Signal<bool>) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        is_sheet_open.set(false);
    }
}

fn watch_width(mark: String, is_sheet_open: Signal<bool>) -> Eval {
    let running = document::eval(WATCH_WIDTH);
    let _ = running.send(mark);
    spawn(close_when_wide(running, is_sheet_open));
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

/// A section of the page under its heading, which the contents and the demonstration scroll to.
#[component]
fn Section(heading_id: &'static str, base_id: String, children: Element) -> Element {
    let id = heading_id_of(&base_id, heading_id);
    let title = title_of_heading(heading_id);
    let class = cn(&[HEADING, FOCUS_RING]);
    rsx! {
        section { class: "flex flex-col gap-4",
            h2 {
                id,
                "data-heading": heading_id,
                tabindex: "-1",
                class,
                "{title}"
            }
            {children}
        }
    }
}

fn requirement_of(line: &'static str) -> Element {
    rsx! {
        li { key: "{line}", class: "flex items-baseline gap-3",
            span {
                aria_hidden: "true",
                class: "bg-foreground/30 size-1.5 shrink-0 translate-y-[-0.15em] rounded-full",
            }
            "{line}"
        }
    }
}

fn next_step_of(step: &'static NavItem) -> Element {
    let class = cn(&[NEXT_STEP, FOCUS_RING]);
    rsx! {
        li { key: "{step.id}",
            a { href: step.href, class,
                "{step.title}"
                ArrowRightIcon { class: "size-4 transition-transform duration-100 group-hover:translate-x-0.5" }
            }
        }
    }
}

/// An installation page of product docs: a sidebar to search the pages, a sheet that holds it on
/// narrow screens, commands for each package manager, a page to copy as text or Markdown, and
/// contents that follow the heading being read.
#[component]
pub fn Docs01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let should_reduce_motion = use_prefers_reduced_motion();
    let base_id = use_id();
    let active_id = use_signal(|| FIRST_HEADING);
    let mut is_sheet_open = use_signal(|| false);
    let mut reading = use_hook(|| CopyValue::new(None::<Eval>));
    let mut width_watch = use_hook(|| CopyValue::new(None::<Eval>));
    let command_timer = use_timeouts();
    let page_timer = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
    let should_reduce = should_reduce_motion();
    let is_open = is_sheet_open();
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&mark,), move |(mark,)| {
        stop_script(reading);
        let Some(mark) = mark else {
            return;
        };
        let running = follow_reading(mark, active_id);
        reading.set(Some(running));
    });
    use_effect(follow);
    // Once the docs are wide enough for the sidebar, the sheet has nothing left to hold.
    let watch = use_reactive((&mark, &is_open), move |(mark, is_open)| {
        stop_script(width_watch);
        if !is_open {
            return;
        }
        let Some(mark) = mark else {
            return;
        };
        let running = watch_width(mark, is_sheet_open);
        width_watch.set(Some(running));
    });
    use_effect(watch);
    use_drop(move || {
        stop_script(reading);
        stop_script(width_watch);
    });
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
    let reset_page = use_reactive((&state.is_page_copied,), move |(is_copied,)| {
        page_timer.clear_all();
        if !is_copied {
            return;
        }
        page_timer.schedule(move || session.act(DocsAction::PageReset), COPIED_FOR_MS);
    });
    use_effect(reset_page);
    let yield_to_wheel = move |_: WheelEvent| {
        if session.is_autoplaying() {
            session.take_over();
        }
    };
    // The sheet leaves the focus to whoever opened it: a person who did lands on its search.
    let open_sheet = move |_: MouseEvent| {
        is_sheet_open.set(true);
        focus_later(session.mark(), "[data-sheet-nav] input");
    };
    let close_sheet = use_callback(move |()| {
        is_sheet_open.set(false);
        focus_later(session.mark(), "[data-sheet-trigger]");
    });
    // A jump also hands the focus to the heading, so the keyboard reads on from there.
    let jump_to = move |heading_id: &'static str| {
        let behavior = scroll_behavior_of(should_reduce_motion());
        scroll_frame_to(session.mark(), Some(heading_id), behavior, true);
    };
    let copy_command = move |()| {
        let manager = session.state().manager;
        let command = init_command_of(manager);
        spawn(async move {
            let is_copied = write_text(command).await;
            if !is_copied {
                return;
            }
            session.act(DocsAction::CommandCopied);
        });
    };
    let copy_page = move |format: TextFormat| {
        let manager = session.state().manager;
        let text = page_text_of(manager, format);
        spawn(async move {
            let is_copied = write_text(text).await;
            if !is_copied {
                return;
            }
            session.act(DocsAction::PageCopied { format });
        });
    };
    let open_page = move |()| open_in_new_tab();
    let replay = move |()| {
        scroll_frame_to(session.mark(), None, "auto", false);
        session.restart();
    };
    let search = move |query: String| session.act(DocsAction::NavSearched { query });
    let pick_manager = move |manager: Manager| session.act(DocsAction::ManagerPicked { manager });
    let pick_tab = move |tab: InstallTab| session.act(DocsAction::TabPicked { tab });
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let previous_class = cn(&[CARD, NEIGHBOUR, FOCUS_RING]);
    let next_class = cn(&[CARD, NEIGHBOUR, NEXT_END, FOCUS_RING]);
    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            onmounted: move |event| session.on_mounted(event),
            class: "bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden",
            header {
                inert: is_open,
                class: "hairline-b border-border flex h-14 shrink-0 items-center gap-3 px-4 @2xl:px-6",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    aria_label: "Open the docs menu",
                    "data-sheet-trigger": "true",
                    onclick: open_sheet,
                    class: "text-muted-foreground -ms-1.5 @3xl:hidden",
                    MenuIcon {}
                }
                a { href: DOCS.home_href, class: home_class,
                    CompanyMark { seed: DOCS.product, size: CompanyMarkSize::Lg }
                    "{DOCS.product}"
                    span { class: "text-muted-foreground font-normal", "Docs" }
                }
                Badge { variant: BadgeVariant::Secondary, class: "tabular-nums", "{DOCS.version}" }
                span { class: "flex-1" }
                ReplayButton {
                    is_shown: can_replay,
                    on_replay: replay,
                    label: "Replay",
                }
            }
            div { inert: is_open, class: "flex min-h-0 flex-1",
                aside { class: "hairline-r border-border hidden w-64 shrink-0 overflow-y-auto p-4 @3xl:block",
                    DocsNav {
                        query: state.nav_query.clone(),
                        pressed,
                        on_search: search,
                    }
                }
                div {
                    onwheel: yield_to_wheel,
                    class: "relative min-h-0 flex-1 overflow-y-auto overscroll-contain",
                    div { class: "mx-auto grid max-w-5xl gap-10 px-4 py-8 @2xl:px-8 @5xl:grid-cols-[minmax(0,1fr)_11rem]",
                        article { class: "flex min-w-0 flex-col gap-10",
                            header { class: "flex flex-col gap-4",
                                Breadcrumb {
                                    BreadcrumbList {
                                        BreadcrumbItem {
                                            BreadcrumbLink { href: DOCS.home_href, "Docs" }
                                        }
                                        BreadcrumbSeparator {}
                                        BreadcrumbItem {
                                            BreadcrumbLink { href: DOCS.section_href, "{PAGE.section}" }
                                        }
                                        BreadcrumbSeparator {}
                                        BreadcrumbItem {
                                            BreadcrumbPage { "{PAGE.title}" }
                                        }
                                    }
                                }
                                div { class: "flex flex-wrap items-center justify-between gap-3",
                                    h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                        "{PAGE.title}"
                                    }
                                    CopyPage {
                                        is_copied: state.is_page_copied,
                                        on_copy: copy_page,
                                        on_open_in_new_tab: open_page,
                                    }
                                }
                                p { class: "text-muted-foreground text-base leading-7 text-pretty",
                                    "{PAGE.lead}"
                                }
                            }
                            Section {
                                heading_id: "requirements",
                                base_id: base_id.clone(),
                                ul { class: "flex flex-col gap-2 text-[15px] leading-6",
                                    for line in REQUIREMENTS.iter() {
                                        {requirement_of(line)}
                                    }
                                }
                            }
                            Section {
                                heading_id: "install",
                                base_id: base_id.clone(),
                                Install {
                                    manager: state.manager,
                                    tab: state.install_tab,
                                    is_command_copied: state.is_command_copied,
                                    pressed,
                                    on_pick_manager: pick_manager,
                                    on_pick_tab: pick_tab,
                                    on_copy_command: copy_command,
                                }
                            }
                            Section { heading_id: "keys", base_id: base_id.clone(),
                                p { class: "text-[15px] leading-7 text-pretty", "{KEYS_TEXT}" }
                                CodeLine { code: KEY_CODE }
                                p { class: "bg-warning/10 flex items-start gap-3 rounded-xl px-4 py-3 text-[13px] leading-5",
                                    TriangleAlertIcon { class: "text-warning-foreground mt-px size-4 shrink-0" }
                                    span { "{KEYS_WARNING}" }
                                }
                            }
                            Section { heading_id: "check", base_id: base_id.clone(),
                                p { class: "text-[15px] leading-7 text-pretty", "{CHECK_TEXT}" }
                                CodeLine { code: CHECK_CODE }
                            }
                            Section { heading_id: "next", base_id: base_id.clone(),
                                ul { class: "flex flex-col",
                                    for step in NEXT_STEPS.iter() {
                                        {next_step_of(step)}
                                    }
                                }
                            }
                            nav {
                                aria_label: "Previous and next pages",
                                class: "grid gap-3 @lg:grid-cols-2",
                                a {
                                    href: PREVIOUS.href,
                                    class: previous_class,
                                    span { class: "text-muted-foreground flex items-center gap-1 text-xs",
                                        ArrowLeftIcon { class: "size-3.5 transition-transform duration-100 group-hover:-translate-x-0.5" }
                                        "Previous"
                                    }
                                    span { class: "text-sm font-medium", "{PREVIOUS.title}" }
                                }
                                a { href: NEXT.href, class: next_class,
                                    span { class: "text-muted-foreground flex items-center gap-1 text-xs",
                                        "Next"
                                        ArrowRightIcon { class: "size-3.5 transition-transform duration-100 group-hover:translate-x-0.5" }
                                    }
                                    span { class: "text-sm font-medium", "{NEXT.title}" }
                                }
                            }
                        }
                        aside { class: "hidden @5xl:block",
                            div { class: "sticky top-6",
                                OnThisPage {
                                    active_id: active_id(),
                                    base_id: base_id.clone(),
                                    on_jump: jump_to,
                                }
                            }
                        }
                    }
                }
            }
            InlineSheet {
                side: InlineSheetSide::Start,
                is_open,
                on_close: close_sheet,
                label: "Docs",
                close_label: "Close the docs menu",
                class: "z-40 @3xl:hidden",
                panel_class: "gap-2 overflow-y-auto p-3",
                div { "data-sheet-nav": "true", class: "px-1 pb-2",
                    DocsNav {
                        query: state.nav_query.clone(),
                        pressed,
                        on_search: search,
                        on_pick: close_sheet,
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
