pub mod condensed_bar;
pub mod data;
pub mod header_actions;
pub mod panels;
pub mod session;
pub mod title_editor;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{CalendarIcon, ListChecksIcon};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use self::condensed_bar::CondensedBar;
use self::data::{MEMBERS, PROJECT, TABS, Tab, WORKSPACE};
use self::header_actions::HeaderActions;
use self::panels::{ActivityPanel, FilesPanel, OverviewPanel, TasksPanel};
use self::session::{HeaderAction, LOOP_AFTER_MS, initial, reducer, resting, script};
use self::title_editor::TitleEditor;

const COPIED_FOR_MS: u64 = 1600;

const PROJECT_LINK: &str = "https://morrow.example/projects/harbour-street";

const SHOWN_MEMBERS: usize = 4;

const ARCHIVED: &str = "Archived";

/// Where the focus goes back once the title editor closes.
const EDIT_OR_MORE: &str = "[data-action=\"edit\"], [data-action=\"more\"]";

/// Follows the title row through the block's frame and sends whether it has passed above the bar:
/// the bar is 48px high, so the title counts as gone once it has passed under it. It takes the
/// block's autoplay mark, finds the row as the second child of the header, and stops at its next
/// message.
const FOLLOW_TITLE: &str = r#"
const mark = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > div`);
const row = frame?.querySelector("header > div:nth-child(2)");
if (!frame || !row) {
  await dioxus.recv();
  return;
}
const observer = new IntersectionObserver(
  (entries) => {
    const entry = entries.at(-1);
    if (!entry) {
      return;
    }
    const rootTop = entry.rootBounds?.top ?? 0;
    const isAbove = entry.boundingClientRect.top < rootTop;
    dioxus.send(!entry.isIntersecting && isAbove);
  },
  { root: frame, rootMargin: "-48px 0px 0px 0px", threshold: 0 },
);
observer.observe(row);
await dioxus.recv();
observer.disconnect();
"#;

/// Scrolls the block's frame. It takes the block's autoplay mark, the top and the scroll
/// behaviour.
const SCROLL_FRAME: &str = r#"
const [mark, top, behavior] = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > div`);
frame?.scrollTo({ top, behavior });
"#;

/// Focuses what the selector finds in the block whose autoplay mark it receives, once the page
/// has drawn the change.
const FOCUS_LATER: &str = r#"
const [mark, selector] = await dioxus.recv();
requestAnimationFrame(() => {
  const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
  root?.querySelector(selector)?.focus();
});
"#;

fn tab_of(value: &str) -> Option<&'static str> {
    let tab = TABS.iter().find(|candidate| candidate.id == value)?;
    Some(tab.id)
}

fn status_label_of(is_archived: bool) -> &'static str {
    if is_archived {
        return ARCHIVED;
    }
    PROJECT.status
}

fn status_color_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "var(--muted-foreground)";
    }
    "var(--success)"
}

fn watch_line_of(is_watching: bool) -> &'static str {
    if is_watching {
        return "You are watching this project";
    }
    "You stopped watching this project"
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn archive_line_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "Project archived";
    }
    "Project restored"
}

fn status_labels() -> Vec<String> {
    let current = PROJECT.status.to_string();
    let archived = ARCHIVED.to_string();
    vec![current, archived]
}

/// Scrolls the frame of the block `mark` names to `top`.
fn scroll_frame(mark: Option<String>, top: f64, behavior: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(SCROLL_FRAME);
    let _ = script.send((mark, top, behavior));
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(mark: Option<String>, selector: &'static str) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(FOCUS_LATER);
    let _ = script.send((mark, selector));
}

/// Takes each answer the script sends: whether the bar takes the header's place.
async fn take_condensed(mut script: Eval, mut is_condensed: Signal<bool>) {
    loop {
        let received = script.recv::<bool>().await;
        let Ok(next) = received else {
            return;
        };
        is_condensed.set(next);
    }
}

fn follow_title(mark: String, is_condensed: Signal<bool>) -> Eval {
    let running = document::eval(FOLLOW_TITLE);
    let _ = running.send(mark);
    spawn(take_condensed(running, is_condensed));
    running
}

/// Tells the script to stop following the title.
fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

fn count_of(tab: &Tab) -> Element {
    let Some(count) = tab.count else {
        return rsx! {};
    };
    rsx! {
        span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
    }
}

fn tab_button_of(tab: &'static Tab, pressed: Option<&'static str>) -> Element {
    let control = format!("tab-{}", tab.id);
    let is_pressed = pressed == Some(control.as_str());
    let class = pressed_quiet_of(is_pressed);
    rsx! {
        TabsTab { key: "{tab.id}", value: tab.id, class,
            "{tab.label}"
            {count_of(tab)}
        }
    }
}

/// A project page header that folds into a bar as the page scrolls: a breadcrumb, a title to
/// rename in place, the status, the people and the progress, actions that fold into More when the
/// row runs out of room, and tabs over the project's overview, tasks, files and activity.
#[component]
pub fn PageHeaders01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let copy_timer = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_condensed = use_signal(|| false);
    let mut title = use_signal(|| PROJECT.title.to_string());
    let mut is_editing = use_signal(|| false);
    let mut is_watching = use_signal(|| false);
    let mut is_link_copied = use_signal(|| false);
    let mut is_archived = use_signal(|| false);
    let mut spoken = use_signal(String::new);
    let mut following = use_hook(|| CopyValue::new(None::<Eval>));
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
    let actions_mark = mark.clone();
    let done = f64::from(PROJECT.tasks_done);
    let total = f64::from(PROJECT.tasks_total);
    let progress = done / total;
    let share_done = progress * 100.0;
    let percent = share_done.round();
    let progress_style = format!("transform:scaleX({progress})");
    let status_label = status_label_of(is_archived());
    let status_color = status_color_of(is_archived());
    let member_count = MEMBERS.len();
    let other_members = member_count - SHOWN_MEMBERS;
    let shown_members = &MEMBERS[..SHOWN_MEMBERS];
    let spoken_text = spoken();
    let message = spoken_unless(is_autoplaying, &spoken_text).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&mark,), move |(mark,)| {
        stop_following(following);
        let Some(mark) = mark else {
            return;
        };
        let running = follow_title(mark, is_condensed);
        following.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_following(following));
    let read = use_reactive(
        (&state.scroll_request, &state.scroll_top),
        move |(request, top)| {
            if request == 0 {
                return;
            }
            scroll_frame(session.mark(), top, "smooth");
        },
    );
    use_effect(read);
    // A wheel or a trackpad scrolling the frame is a person reading: the demonstration stops for
    // good.
    let yield_to_wheel = move |_: WheelEvent| {
        if session.is_autoplaying() {
            session.take_over();
        }
    };
    let pick_tab = move |value: String| {
        let Some(tab) = tab_of(&value) else {
            return;
        };
        session.act(HeaderAction::TabPicked { tab });
    };
    let start_editing = use_callback(move |()| {
        let behavior = scroll_behavior_of(should_reduce_motion());
        scroll_frame(session.mark(), 0.0, behavior);
        is_editing.set(true);
    });
    let leave_editing = use_callback(move |()| {
        is_editing.set(false);
        focus_later(session.mark(), EDIT_OR_MORE);
    });
    let save_title = move |next: String| {
        let line = format!("Project renamed to {next}");
        title.set(next);
        spoken.set(line);
        leave_editing.call(());
    };
    let share = move |()| {
        spawn(async move {
            let link = PROJECT_LINK.to_string();
            let is_copied = write_text(link).await;
            if !is_copied {
                spoken.set("The link could not be copied".to_string());
                return;
            }
            is_link_copied.set(true);
            spoken.set("Link to the project copied".to_string());
            copy_timer.schedule(move || is_link_copied.set(false), COPIED_FOR_MS);
        });
    };
    let toggle_watching = move |()| {
        let next = !is_watching();
        is_watching.set(next);
        let line = watch_line_of(next);
        spoken.set(line.to_string());
    };
    let toggle_archived = move |()| {
        let next = !is_archived();
        is_archived.set(next);
        let line = archive_line_of(next);
        spoken.set(line.to_string());
    };
    let replay = move |()| {
        scroll_frame(session.mark(), 0.0, "auto");
        session.restart();
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            onmounted: move |event| session.on_mounted(event),
            class: "bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden",
            div {
                onwheel: yield_to_wheel,
                class: "relative min-h-0 flex-1 overflow-y-auto overscroll-contain",
                div { class: "sticky top-0 z-20 h-0",
                    CondensedBar {
                        is_shown: is_condensed(),
                        title: title(),
                        status_label,
                        status_color,
                        progress,
                        on_edit: start_editing,
                    }
                }
                div { class: "mx-auto flex max-w-5xl flex-col gap-6 px-4 pt-5 pb-16 @2xl:px-8 @2xl:pt-8",
                    header { class: "flex flex-col gap-4",
                        div { class: "flex min-h-7 items-center gap-3",
                            Breadcrumb { class: "min-w-0 flex-1",
                                BreadcrumbList {
                                    BreadcrumbItem {
                                        BreadcrumbLink {
                                            href: WORKSPACE.href,
                                            class: "flex items-center gap-1.5",
                                            CompanyMark {
                                                seed: WORKSPACE.name,
                                                size: CompanyMarkSize::Sm,
                                            }
                                            "{WORKSPACE.name}"
                                        }
                                    }
                                    BreadcrumbSeparator {}
                                    BreadcrumbItem {
                                        BreadcrumbLink { href: WORKSPACE.projects_href, "Projects" }
                                    }
                                    BreadcrumbSeparator {}
                                    BreadcrumbItem { class: "min-w-0",
                                        BreadcrumbPage { class: "truncate", "{title}" }
                                    }
                                }
                            }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: replay,
                                label: "Replay",
                            }
                        }
                        div { class: "relative flex items-start gap-3",
                            if is_editing() {
                                TitleEditor {
                                    title: title(),
                                    on_save: save_title,
                                    on_cancel: leave_editing,
                                }
                            } else {
                                div { class: "flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-2",
                                    h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                        "{title}"
                                    }
                                    Chip { color: status_color,
                                        WordRoll {
                                            text: status_label,
                                            labels: status_labels(),
                                        }
                                    }
                                }
                                HeaderActions {
                                    mark: actions_mark,
                                    is_watching: is_watching(),
                                    is_link_copied: is_link_copied(),
                                    is_archived: is_archived(),
                                    on_edit: start_editing,
                                    on_share: share,
                                    on_watch: toggle_watching,
                                    on_archive: toggle_archived,
                                }
                            }
                        }
                        ul { class: "text-muted-foreground flex flex-wrap items-center gap-x-5 gap-y-2 text-[13px]",
                            li { class: "flex items-center gap-2",
                                Avatar { seed: PROJECT.lead, class: "size-5" }
                                span {
                                    span { class: "text-foreground", "{PROJECT.lead}" }
                                    " leads"
                                }
                            }
                            li { class: "flex items-center gap-1.5",
                                CalendarIcon { class: "size-4" }
                                "{PROJECT.due}"
                            }
                            li { class: "flex items-center gap-1.5 tabular-nums",
                                ListChecksIcon { class: "size-4" }
                                "{PROJECT.tasks_done} of {PROJECT.tasks_total} tasks done"
                            }
                            li { class: "flex items-center gap-2",
                                span {
                                    class: "flex -space-x-1.5",
                                    aria_hidden: "true",
                                    for name in shown_members.iter() {
                                        Avatar {
                                            key: "{name}",
                                            seed: *name,
                                            class: "ring-background size-5 ring-2",
                                        }
                                    }
                                }
                                span { class: "tabular-nums",
                                    "{member_count} members"
                                    span { class: "sr-only", ", {other_members} not shown" }
                                }
                            }
                        }
                        div { class: "flex items-center gap-3",
                            div {
                                role: "progressbar",
                                aria_label: "Tasks done",
                                aria_valuemin: "0",
                                aria_valuemax: "{PROJECT.tasks_total}",
                                aria_valuenow: "{PROJECT.tasks_done}",
                                class: "bg-foreground/10 h-1.5 flex-1 overflow-hidden rounded-full",
                                div {
                                    style: progress_style,
                                    class: "bg-primary h-full w-full origin-left rounded-full",
                                }
                            }
                            span { class: "text-muted-foreground w-9 text-end text-xs tabular-nums",
                                "{percent}%"
                            }
                        }
                    }
                    Tabs {
                        value: state.tab,
                        on_value_change: pick_tab,
                        class: "gap-6",
                        div { class: "relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0",
                            TabsList {
                                for tab in TABS.iter() {
                                    {tab_button_of(tab, pressed)}
                                }
                            }
                        }
                        TabsPanel { value: "overview", OverviewPanel {} }
                        TabsPanel { value: "tasks", TasksPanel {} }
                        TabsPanel { value: "files", FilesPanel {} }
                        TabsPanel { value: "activity", ActivityPanel {} }
                    }
                }
            }
            LiveRegion { message }
        }
    }
}
