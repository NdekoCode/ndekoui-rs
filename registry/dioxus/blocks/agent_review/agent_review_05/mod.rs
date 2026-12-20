pub mod data;
pub mod doc_parts;
pub mod session;

use dioxus::document::Eval;
use dioxus::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::segments::{Segment, Segments};

use self::data::{
    AGENT_ORDER, AgentId, CHANGE_ORDER, COMMENT, ChangeId, DOC_TITLE, DocAgent, PARAGRAPHS,
    ParagraphId, agent_of, change_of,
};
use self::doc_parts::{AgentPointer, AgentTile, ChangeHandlers, ParagraphRow, reach_of};
use self::session::{
    ChangeStatus, CommentStatus, Decision, DocAction, DocState, DocView, LOOP_AFTER_MS,
    change_status_of, initial, pending_count_of, pointer_of, reducer, resting, script,
};

const EMPTY_TABLE: &str =
    "No change yet. Suggestions and comments are listed here as the agents make them.";

/// Puts each agent's pointer on its paragraph, 18px below the paragraph's
/// top and at its reach along it, each time the page changes size. A
/// pointer whose agent is on no paragraph stays where it was. It takes the
/// block's autoplay mark and, per agent, its key, its paragraph's key and
/// its reach, and stops at its next message. A script measures them, since
/// Dioxus desktop and mobile run Rust outside the page.
const PLACE_POINTERS: &str = r#"
const [mark, places] = await dioxus.recv();
const root = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
const page = root?.querySelector('article');
if (!page) {
  await dioxus.recv();
  return;
}
const place = () => {
  const bounds = page.getBoundingClientRect();
  for (const [agent, target, reach] of places) {
    const pointer = page.querySelector(`[data-pointer='${agent}']`);
    const paragraph = page.querySelector(`[data-paragraph='${target}']`);
    if (pointer && paragraph) {
      const box = paragraph.getBoundingClientRect();
      const x = box.left - bounds.left + box.width * reach;
      const y = box.top - bounds.top + 18;
      pointer.style.translate = `${x}px ${y}px`;
    }
  }
};
place();
const observer = new ResizeObserver(place);
observer.observe(page);
await dioxus.recv();
observer.disconnect();
"#;

/// An agent's key, its paragraph's key, and its reach along the paragraph.
type Place = (&'static str, &'static str, f64);

fn view_segments() -> Vec<Segment> {
    vec![Segment::new("doc", "Doc"), Segment::new("table", "Table")]
}

fn view_of(value: &str) -> DocView {
    if value == "table" {
        return DocView::Table;
    }
    DocView::Doc
}

fn change_word_of(status: ChangeStatus) -> &'static str {
    match status {
        ChangeStatus::Hidden => "Not started",
        ChangeStatus::Typing => "Being written",
        ChangeStatus::Pending => "Suggested",
        ChangeStatus::Accepted => "Accepted",
        ChangeStatus::Rejected => "Rejected",
    }
}

fn change_variant_of(status: ChangeStatus) -> BadgeVariant {
    match status {
        ChangeStatus::Pending => BadgeVariant::Warning,
        ChangeStatus::Accepted => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn comment_word_of(status: CommentStatus) -> &'static str {
    match status {
        CommentStatus::Hidden => "Not started",
        CommentStatus::Typing => "Being written",
        CommentStatus::Posted => "Open",
        CommentStatus::Resolved => "Resolved",
    }
}

fn comment_variant_of(status: CommentStatus) -> BadgeVariant {
    match status {
        CommentStatus::Posted => BadgeVariant::Warning,
        CommentStatus::Resolved => BadgeVariant::Success,
        _ => BadgeVariant::Secondary,
    }
}

fn pending_phrase_of(count: usize) -> String {
    if count == 0 {
        return String::from("No suggestion to decide");
    }
    if count == 1 {
        return String::from("1 suggestion to decide");
    }
    format!("{count} suggestions to decide")
}

fn pointers_hidden_of(view: DocView) -> &'static str {
    if view == DocView::Table {
        return "hidden";
    }
    ""
}

/// A change or the comment, as the table lists it.
#[derive(Clone, Copy, PartialEq)]
struct TableRow {
    key: &'static str,
    summary: &'static str,
    author: AgentId,
    kind: &'static str,
    word: &'static str,
    variant: BadgeVariant,
}

fn rows_of(state: &DocState) -> Vec<TableRow> {
    let mut rows = Vec::new();
    for id in CHANGE_ORDER {
        let status = change_status_of(state, id);
        if status == ChangeStatus::Hidden {
            continue;
        }
        let change = change_of(id);
        rows.push(TableRow {
            key: id.key(),
            summary: change.summary,
            author: change.author,
            kind: "Edit",
            word: change_word_of(status),
            variant: change_variant_of(status),
        });
    }
    if state.comment != CommentStatus::Hidden {
        rows.push(TableRow {
            key: "comment",
            summary: COMMENT.summary,
            author: COMMENT.author,
            kind: "Comment",
            word: comment_word_of(state.comment),
            variant: comment_variant_of(state.comment),
        });
    }
    rows
}

/// A change or the comment in the table, with its author and state.
#[component]
fn ChangeRow(row: TableRow) -> Element {
    let agent = agent_of(row.author);

    rsx! {
        tr { class: "hairline-t border-border",
            td { class: "py-2.5 pe-3",
                span { class: "flex flex-col leading-snug",
                    "{row.summary}"
                    span { class: "text-muted-foreground text-xs", "{row.kind}" }
                }
            }
            td { class: "py-2.5 pe-3",
                span { class: "flex items-center gap-2",
                    AgentTile { agent }
                    span { class: "hidden @md:inline", "{agent.name}" }
                    span { class: "sr-only @md:hidden", "{agent.name}" }
                }
            }
            td { class: "py-2.5 text-end",
                Badge { variant: row.variant,
                    Swap { swap_key: row.word, "{row.word}" }
                }
            }
        }
    }
}

/// The changes and the comment as a table, each with where it stands.
#[component]
fn ChangeTable(rows: Vec<TableRow>) -> Element {
    if rows.is_empty() {
        return rsx! {
            p { class: "text-muted-foreground py-10 text-center text-[13px]", "{EMPTY_TABLE}" }
        };
    }

    rsx! {
        table { class: "w-full text-start text-[13px]",
            thead {
                tr { class: "text-muted-foreground text-xs",
                    th { class: "pb-2 text-start font-normal", "Change" }
                    th { class: "pb-2 text-start font-normal", "Author" }
                    th { class: "pb-2 text-end font-normal", "State" }
                }
            }
            tbody {
                for row in rows {
                    ChangeRow { key: "{row.key}", row }
                }
            }
        }
    }
}

/// An agent in the document's header, with what it does now.
#[component]
fn AgentLabel(agent: &'static DocAgent, action: &'static str) -> Element {
    rsx! {
        li { class: "text-muted-foreground flex items-center gap-2 text-xs",
            AgentTile { agent }
            "{agent.name}"
            Swap { swap_key: action, "{action}" }
        }
    }
}

/// The key the paragraph carries, or one nothing carries.
fn target_key_of(target: Option<ParagraphId>) -> &'static str {
    let Some(target) = target else {
        return "";
    };
    target.key()
}

fn places_of(state: &DocState) -> Vec<Place> {
    let mut places = Vec::new();
    for agent in AGENT_ORDER {
        let pointer = pointer_of(state, agent);
        let target = target_key_of(pointer.target);
        let reach = reach_of(agent);
        places.push((agent.key(), target, reach));
    }
    places
}

fn place_pointers(mark: String, places: Vec<Place>) -> Eval {
    let running = document::eval(PLACE_POINTERS);
    let _ = running.send((mark, places));
    running
}

/// Tells the script to stop placing the pointers.
fn stop_placing(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// A brief two agents edit at once: each has a named pointer that glides
/// to the paragraph it works on, a suggestion types itself as a tracked
/// change, the reviewer comments in the margin, and the table lists it all.
#[component]
pub fn AgentReview05() -> Element {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session(config);
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let is_in_view = session.is_in_view();
    let pending_count = pending_count_of(&state);
    let pending_phrase = pending_phrase_of(pending_count);
    let pending_value = pending_count as f64;
    let has_no_pending = pending_count == 0;
    let message = spoken_unless(is_autoplaying, &pending_phrase).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let is_doc = state.view == DocView::Doc;
    let view_value = state.view.value().to_string();
    let mark = session.mark();
    let places = places_of(&state);
    let mut placing = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    let place = use_reactive((&mark, &places, &is_doc), move |(mark, places, _)| {
        stop_placing(placing);
        let Some(mark) = mark else {
            return;
        };
        let running = place_pointers(mark, places);
        placing.set(Some(running));
    });
    use_effect(place);
    use_drop(move || stop_placing(placing));
    let decide = use_callback(move |(id, decision): (ChangeId, Decision)| {
        session.act(DocAction::Decided(id, decision));
    });
    let resolve_comment = use_callback(move |_: ()| {
        session.act(DocAction::Comment(CommentStatus::Resolved));
    });
    let change_view = move |value: String| {
        let next = view_of(&value);
        session.act(DocAction::View(next));
    };
    let is_accept_pressed = pressed == Some("accept-all");
    let accept_class = pressed_solid_of(is_accept_pressed);
    let pointers_class = pointers_hidden_of(state.view);
    let agents = AGENT_ORDER.map(agent_of);
    let handlers = ChangeHandlers {
        state: state.clone(),
        pressed,
        is_active: is_in_view,
        on_decide: decide,
    };

    rsx! {
        ClockGate { is_active: is_in_view,
            div {
                "data-ndekoui-autoplay": mark,
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-8",
                div { class: "mx-auto flex max-w-4xl flex-col gap-3",
                    div { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        Segments {
                            label: "View",
                            value: view_value,
                            segments: view_segments(),
                            on_value_change: change_view,
                        }
                        span { class: "text-muted-foreground min-w-40 flex-1 text-xs",
                            WordRoll { text: pending_phrase, value: pending_value }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the edits",
                        }
                        Button {
                            r#type: "button",
                            size: ButtonSize::Sm,
                            disabled: has_no_pending,
                            onclick: move |_| session.act(DocAction::AcceptAll),
                            class: accept_class,
                            "Accept all"
                        }
                    }

                    article {
                        "aria-label": DOC_TITLE,
                        class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative flex min-h-[26rem] flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:p-10",
                        header { class: "flex flex-col gap-2",
                            h1 { class: "text-2xl font-semibold text-balance", "{DOC_TITLE}" }
                            ul {
                                "aria-label": "Agents in this document",
                                class: "flex flex-wrap items-center gap-x-4 gap-y-1",
                                for agent in agents {
                                    AgentLabel {
                                        key: "{agent.name}",
                                        agent,
                                        action: pointer_of(&state, agent.id).action,
                                    }
                                }
                                li { class: "text-muted-foreground text-xs", "Illustrative spend" }
                            }
                        }

                        if is_doc {
                            for paragraph in PARAGRAPHS.iter() {
                                ParagraphRow {
                                    key: "{paragraph.heading}",
                                    paragraph,
                                    comment: state.comment,
                                    on_resolve_comment: resolve_comment,
                                    handlers: handlers.clone(),
                                }
                            }
                        }
                        if !is_doc {
                            ChangeTable { rows: rows_of(&state) }
                        }

                        div { class: pointers_class,
                            for agent in agents {
                                AgentPointer {
                                    key: "{agent.name}",
                                    agent,
                                    pointer: pointer_of(&state, agent.id),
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
