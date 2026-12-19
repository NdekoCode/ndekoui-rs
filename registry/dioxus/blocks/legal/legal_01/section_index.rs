use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use super::data::LegalSection;
use super::legal_model::{document_of, section_dom_id_of};

const ROW_HEIGHT_PX: f64 = 28.0;

const LINK: &str = "focus-visible:ring-ring/25 flex h-7 items-center truncate rounded-sm ps-3.5 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

/// Follows the window scroll once per frame and sends the index of the section being read: the
/// last heading above the reading line, 120px from the top of the window, or the last section
/// once the page cannot scroll further (4px of slack). It takes the ids of the headings, and
/// stops at its next message.
const FOLLOW_SECTIONS: &str = r#"
const domIds = await dioxus.recv();
const isScrolledToBottom = () => {
  const scrolled = window.innerHeight + window.scrollY;
  const pageHeight = document.documentElement.scrollHeight;
  return scrolled >= pageHeight - 4;
};
const currentIndex = () => {
  if (isScrolledToBottom()) {
    return domIds.length - 1;
  }
  let current = 0;
  domIds.forEach((domId, index) => {
    const heading = document.getElementById(domId);
    if (heading && heading.getBoundingClientRect().top <= 120) {
      current = index;
    }
  });
  return current;
};
let frame = 0;
const measure = () => {
  frame = 0;
  dioxus.send(currentIndex());
};
const schedule = () => {
  if (frame !== 0) {
    return;
  }
  frame = requestAnimationFrame(measure);
};
schedule();
window.addEventListener("scroll", schedule, { passive: true });
window.addEventListener("resize", schedule);
await dioxus.recv();
cancelAnimationFrame(frame);
window.removeEventListener("scroll", schedule);
window.removeEventListener("resize", schedule);
"#;

/// Scrolls to the heading whose id and scroll behaviour it receives, then focuses it.
const JUMP: &str = r#"
const [domId, behavior] = await dioxus.recv();
const heading = document.getElementById(domId);
heading?.scrollIntoView({ behavior, block: "start" });
heading?.focus({ preventScroll: true });
"#;

fn scroll_behavior_of(should_reduce_motion: bool) -> &'static str {
    if should_reduce_motion {
        return "auto";
    }
    "smooth"
}

fn link_tone_of(is_current: bool) -> &'static str {
    if is_current {
        return "text-foreground";
    }
    "text-muted-foreground hover:text-foreground"
}

fn aria_current_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("location");
    }
    None
}

/// Names the section at each index the script sends.
async fn name_current_section(
    mut script: Eval,
    sections: &'static [LegalSection],
    mut current_id: Signal<&'static str>,
) {
    loop {
        let received = script.recv::<usize>().await;
        let Ok(index) = received else {
            return;
        };
        let Some(section) = sections.get(index) else {
            continue;
        };
        current_id.set(section.id);
    }
}

fn follow_sections(document_id: &'static str, current_id: Signal<&'static str>) -> Eval {
    let sections = document_of(document_id).sections;
    let dom_ids = sections
        .iter()
        .map(|section| section_dom_id_of(document_id, section.id))
        .collect::<Vec<String>>();
    let running = document::eval(FOLLOW_SECTIONS);
    let _ = running.send(dom_ids);
    spawn(name_current_section(running, sections, current_id));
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

/// Follows the window scroll once per frame and names the section being read.
pub fn use_current_section(document_id: &'static str) -> &'static str {
    let current_id = use_signal(|| document_of(document_id).sections[0].id);
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&document_id,), move |(document_id,)| {
        stop_following(script);
        let running = follow_sections(document_id, current_id);
        script.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_following(script));
    current_id()
}

#[component]
fn SectionLink(
    document_id: &'static str,
    section_id: &'static str,
    title: &'static str,
    is_current: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let dom_id = section_dom_id_of(document_id, section_id);
    let href = format!("#{dom_id}");
    let tone = link_tone_of(is_current);
    let class = cn(&[LINK, tone]);
    let jump = move |event: MouseEvent| {
        event.prevent_default();
        let behavior = scroll_behavior_of(should_reduce_motion());
        let script = document::eval(JUMP);
        let _ = script.send((dom_id.clone(), behavior));
    };
    rsx! {
        li {
            a {
                href,
                aria_current: aria_current_of(is_current),
                onclick: jump,
                class,
                "{title}"
            }
        }
    }
}

/// The sections of the open document, with a marker that travels to the one being read.
#[component]
pub fn SectionIndex(document_id: &'static str, current_id: &'static str) -> Element {
    let sections = document_of(document_id).sections;
    let current_index = sections.iter().position(|section| section.id == current_id);
    let marker_index = current_index.unwrap_or_default();
    let marker_index = marker_index as f64;
    let marker_offset = marker_index * ROW_HEIGHT_PX;
    let marker_style = format!("height:{ROW_HEIGHT_PX}px;transform:translateY({marker_offset}px)");
    rsx! {
        nav { aria_label: "On this page", class: "flex flex-col gap-2",
            p { class: "text-muted-foreground text-xs", "On this page" }
            div { class: "relative",
                span {
                    aria_hidden: "true",
                    class: "hairline-l border-border absolute inset-y-0 start-0",
                }
                span {
                    aria_hidden: "true",
                    style: marker_style,
                    class: "absolute start-0 top-0 flex w-0.5 py-1.5 transition-transform duration-300 ease-(--ease-out-strong)",
                    span { class: "bg-primary w-full rounded-full" }
                }
                ul { class: "flex flex-col",
                    for section in sections.iter() {
                        SectionLink {
                            key: "{section.id}",
                            document_id,
                            section_id: section.id,
                            title: section.title,
                            is_current: section.id == current_id,
                        }
                    }
                }
            }
        }
    }
}
