pub mod article_body;
pub mod contents;
pub mod data;
pub mod post_actions;
pub mod session;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowRightIcon};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbSeparator,
};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::article_body::ArticleBody;
use self::contents::{OnThisPage, TableOfContents};
use self::data::{BLOG, NEXT, POST, PREVIOUS, RELATED, Related, SECTIONS};
use self::post_actions::PostActions;
use self::session::{LOOP_AFTER_MS, PostAction, TOP, initial, reducer, resting, script};

const COPIED_FOR_MS: u64 = 1600;

const NO_PROGRESS: &str = "transform:scaleX(0)";

const FIRST_SECTION: &str = SECTIONS[0].id;

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const NEIGHBOUR: &str =
    "group hover:bg-foreground/[0.02] flex flex-col gap-1 p-4 transition-colors duration-100";

const NEXT_END: &str = "@lg:items-end @lg:text-end";

const RELATED_LINK: &str = "group hover:bg-foreground/[0.03] -mx-2 flex items-center gap-3 rounded-lg px-2 py-2.5 transition-colors duration-100";

/// Follows the scroll of the block's frame at most once a frame: fills the line at the top as
/// `scaleX` of the share read, without a render, and sends the index of the heading being read
/// when it changes. A heading counts as read once it rises above 96px from the top of the frame;
/// the post ends before its last heading can rise there, so the end of the frame (1px of slack)
/// marks the last one. It takes the block's autoplay mark, and stops at its next message.
const FOLLOW_READING: &str = r#"
const mark = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const bar = root?.querySelector(":scope > span");
const frame = root?.querySelector(":scope > div");
if (!bar || !frame) {
  await dioxus.recv();
  return;
}
const isAtEnd = () => {
  const bottom = frame.scrollTop + frame.clientHeight;
  return bottom >= frame.scrollHeight - 1;
};
const readIndex = () => {
  const headings = Array.from(frame.querySelectorAll("[data-heading]"));
  if (isAtEnd()) {
    return headings.length - 1;
  }
  const frameTop = frame.getBoundingClientRect().top;
  let active = 0;
  headings.forEach((heading, index) => {
    const top = heading.getBoundingClientRect().top - frameTop;
    if (top <= 96) {
      active = index;
    }
  });
  return active;
};
const shareRead = () => {
  const range = frame.scrollHeight - frame.clientHeight;
  if (range <= 0) {
    return 0;
  }
  return frame.scrollTop / range;
};
let pending = 0;
let sent = 0;
const measure = () => {
  pending = 0;
  bar.style.transform = `scaleX(${shareRead()})`;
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

/// Scrolls the block's frame to a heading, landing it 64px under the top of the frame, clear of
/// the bar on phones, or to the top when no heading is named, then focuses the heading when asked.
/// It takes the block's autoplay mark, the heading's section id or null, the scroll behaviour and
/// whether to focus.
const SCROLL_FRAME: &str = r#"
const [mark, sectionId, behavior, shouldFocus] = await dioxus.recv();
const frame = document.querySelector(`[data-ndekoui-autoplay="${mark}"] > div`);
if (!frame) {
  return;
}
if (sectionId === null) {
  frame.scrollTo({ top: 0, behavior });
  return;
}
const heading = frame.querySelector(`[data-heading="${sectionId}"]`);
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

/// The id a heading carries in the page, unique for each copy of the block.
fn heading_id_of(base_id: &str, section_id: &str) -> String {
    format!("{base_id}-{section_id}")
}

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

/// The heading a demonstration scroll goes to, none for the top of the post.
fn target_of(section_id: &'static str) -> Option<&'static str> {
    if section_id == TOP {
        return None;
    }
    Some(section_id)
}

/// Scrolls the frame of the block `mark` names to the heading of `section_id`, or to the top.
fn scroll_frame_to(
    mark: Option<String>,
    section_id: Option<&'static str>,
    behavior: &'static str,
    should_focus: bool,
) {
    let Some(mark) = mark else {
        return;
    };
    let script = document::eval(SCROLL_FRAME);
    let _ = script.send((mark, section_id, behavior, should_focus));
}

/// Names the section at each index the script sends.
async fn name_read_heading(mut script: Eval, mut active_id: Signal<&'static str>) {
    loop {
        let received = script.recv::<usize>().await;
        let Ok(index) = received else {
            return;
        };
        let Some(section) = SECTIONS.get(index) else {
            continue;
        };
        active_id.set(section.id);
    }
}

fn follow_reading(mark: String, active_id: Signal<&'static str>) -> Eval {
    let running = document::eval(FOLLOW_READING);
    let _ = running.send(mark);
    spawn(name_read_heading(running, active_id));
    running
}

/// Tells the script to stop following the scroll.
fn stop_following(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

fn related_row_of(post: &'static Related) -> Element {
    let class = cn(&[RELATED_LINK, FOCUS_RING]);
    rsx! {
        li { key: "{post.href}",
            a { href: post.href, class,
                span { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                    span { class: "truncate text-[13px] font-medium", "{post.title}" }
                    span { class: "text-muted-foreground text-xs tabular-nums",
                        "{post.topic} · {post.date} · {post.minutes} min read"
                    }
                }
                ArrowRightIcon { class: "text-muted-foreground size-4 shrink-0 transition-transform duration-100 group-hover:translate-x-0.5" }
            }
        }
    }
}

/// A blog post in a reading frame: a line that fills as the reader goes down, contents that follow
/// the section being read and jump to any other, a link to copy and share, and the posts around it.
#[component]
pub fn Blog02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let should_reduce_motion = use_prefers_reduced_motion();
    let base_id = use_id();
    let active_id = use_signal(|| FIRST_SECTION);
    let mut reading = use_hook(|| CopyValue::new(None::<Eval>));
    let copy_timer = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
    let should_reduce = should_reduce_motion();
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_copy_pressed = pressed == Some("copy-link");
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&mark,), move |(mark,)| {
        stop_following(reading);
        let Some(mark) = mark else {
            return;
        };
        let running = follow_reading(mark, active_id);
        reading.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_following(reading));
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
    let reset_copy = use_reactive((&state.is_link_copied,), move |(is_copied,)| {
        copy_timer.clear_all();
        if !is_copied {
            return;
        }
        copy_timer.schedule(move || session.act(PostAction::CopyReset), COPIED_FOR_MS);
    });
    use_effect(reset_copy);
    // A jump also hands the focus to the heading, so the keyboard reads on from there.
    let jump_to = move |section_id: &'static str| {
        let behavior = scroll_behavior_of(should_reduce_motion());
        scroll_frame_to(session.mark(), Some(section_id), behavior, true);
    };
    let copy_link = move |()| {
        spawn(async move {
            let link = POST.link.to_string();
            let is_copied = write_text(link).await;
            if !is_copied {
                return;
            }
            session.act(PostAction::LinkCopied);
        });
    };
    let replay = move |()| {
        scroll_frame_to(session.mark(), None, "auto", false);
        session.restart();
    };
    let yield_to_wheel = move |_: WheelEvent| {
        if session.is_autoplaying() {
            session.take_over();
        }
    };
    let related_id = format!("{base_id}-related");
    let previous_class = cn(&[CARD, NEIGHBOUR, FOCUS_RING]);
    let next_class = cn(&[CARD, NEIGHBOUR, NEXT_END, FOCUS_RING]);
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": mark,
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden",
                span {
                    aria_hidden: "true",
                    style: NO_PROGRESS,
                    class: "bg-primary pointer-events-none absolute inset-x-0 top-0 z-30 h-0.5 origin-left",
                }
                div {
                    onwheel: yield_to_wheel,
                    class: "relative min-h-0 flex-1 overflow-y-auto overscroll-contain",
                    div { class: "mx-auto max-w-5xl px-4 pb-16 @2xl:px-8",
                        div { class: "flex min-h-16 items-center gap-3",
                            Breadcrumb { class: "min-w-0 flex-1",
                                BreadcrumbList {
                                    BreadcrumbItem {
                                        BreadcrumbLink {
                                            href: BLOG.blog_href,
                                            class: "flex items-center gap-1.5",
                                            CompanyMark {
                                                seed: BLOG.company,
                                                size: CompanyMarkSize::Sm,
                                            }
                                            "Field notes"
                                        }
                                    }
                                    BreadcrumbSeparator {}
                                    BreadcrumbItem {
                                        BreadcrumbLink { href: BLOG.topic_href, "{POST.topic}" }
                                    }
                                }
                            }
                            ReplayButton {
                                is_shown: can_replay,
                                on_replay: replay,
                                label: "Replay",
                            }
                        }
                        div { class: "grid gap-10 @3xl:grid-cols-[minmax(0,1fr)_13rem] @3xl:gap-14",
                            article { class: "flex min-w-0 flex-col gap-8",
                                header { class: "flex flex-col gap-5 pt-2",
                                    h1 { class: "text-2xl font-semibold text-balance @sm:text-3xl",
                                        "{POST.title}"
                                    }
                                    p { class: "text-muted-foreground text-lg leading-8 text-pretty",
                                        "{POST.lead}"
                                    }
                                    div { class: "flex flex-wrap items-center gap-x-4 gap-y-3",
                                        div { class: "flex min-w-0 flex-1 items-center gap-3",
                                            Avatar {
                                                seed: POST.author,
                                                class: "size-9",
                                            }
                                            div { class: "flex min-w-0 flex-col",
                                                p { class: "truncate text-[13px] font-medium",
                                                    "{POST.author}"
                                                }
                                                p { class: "text-muted-foreground truncate text-xs tabular-nums",
                                                    time { datetime: POST.iso_date, "{POST.date}" }
                                                    " · {POST.minutes} min read"
                                                }
                                            }
                                        }
                                        PostActions {
                                            is_link_copied: state.is_link_copied,
                                            is_copy_pressed,
                                            on_copy: copy_link,
                                        }
                                    }
                                }
                                OnThisPage {
                                    active_id: active_id(),
                                    base_id: base_id.clone(),
                                    on_jump: jump_to,
                                }
                                ArticleBody { base_id: base_id.clone() }
                                nav {
                                    aria_label: "More posts",
                                    class: "grid gap-3 pt-4 @lg:grid-cols-2",
                                    a {
                                        href: PREVIOUS.href,
                                        class: previous_class,
                                        span { class: "text-muted-foreground flex items-center gap-1 text-xs",
                                            ArrowLeftIcon { class: "size-3.5 transition-transform duration-100 group-hover:-translate-x-0.5" }
                                            "Previous"
                                        }
                                        span { class: "text-sm font-medium text-pretty",
                                            "{PREVIOUS.title}"
                                        }
                                    }
                                    a { href: NEXT.href, class: next_class,
                                        span { class: "text-muted-foreground flex items-center gap-1 text-xs",
                                            "Next"
                                            ArrowRightIcon { class: "size-3.5 transition-transform duration-100 group-hover:translate-x-0.5" }
                                        }
                                        span { class: "text-sm font-medium text-pretty",
                                            "{NEXT.title}"
                                        }
                                    }
                                }
                                section {
                                    aria_labelledby: related_id.clone(),
                                    class: "flex flex-col gap-3",
                                    h2 {
                                        id: related_id.clone(),
                                        class: "text-[13px] font-medium",
                                        "Related posts"
                                    }
                                    ul { class: "flex flex-col",
                                        for post in RELATED.iter() {
                                            {related_row_of(post)}
                                        }
                                    }
                                }
                            }
                            aside { class: "hidden @3xl:block",
                                div { class: "sticky top-8 pt-2",
                                    TableOfContents {
                                        active_id: active_id(),
                                        base_id: base_id.clone(),
                                        on_jump: jump_to,
                                        pressed,
                                    }
                                }
                            }
                        }
                    }
                }
                LiveRegion { message }
            }
        }
    }
}
