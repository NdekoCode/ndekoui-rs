pub mod data;
pub mod doc_parts;
pub mod session;

use leptos::html::{Article, Div};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::closure::Closure;
use leptos::web_sys::{DomRect, Element, HtmlElement, ResizeObserver};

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
    AGENT_ORDER, AgentId, CHANGE_ORDER, COMMENT, ChangeId, DOC_TITLE, PARAGRAPHS, ParagraphId,
    agent_of, change_of,
};
use self::doc_parts::{AgentPointer, AgentTile, ChangeHandlers, ParagraphRow, reach_of};
use self::session::{
    ChangeStatus, CommentStatus, Decision, DocAction, DocState, DocView, LOOP_AFTER_MS,
    change_status_of, initial, pending_count_of, pointer_of, reducer, resting, script,
};

/// How far below its paragraph's top a pointer rests.
const POINTER_DROP: f64 = 18.0;

const EMPTY_TABLE: &str =
    "No change yet. Suggestions and comments are listed here as the agents make them.";

/// Each agent with the paragraph it is on.
type Targets = [(AgentId, Option<ParagraphId>); 2];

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

fn row_of(rows: &[TableRow], key: &str, fallback: TableRow) -> TableRow {
    let found = rows.iter().find(|row| row.key == key);
    let Some(found) = found else {
        return fallback;
    };
    *found
}

/// A change or the comment in the table, with its author and state.
#[component]
fn ChangeRow(row: Signal<TableRow>) -> impl IntoView {
    let first = row.get_untracked();
    let agent = agent_of(first.author);
    let word = Signal::derive(move || row.with(|row| row.word.to_string()));
    let variant = Signal::derive(move || row.with(|row| row.variant));

    view! {
        <tr class="hairline-t border-border">
            <td class="py-2.5 pe-3">
                <span class="flex flex-col leading-snug">
                    {first.summary}
                    <span class="text-muted-foreground text-xs">{first.kind}</span>
                </span>
            </td>
            <td class="py-2.5 pe-3">
                <span class="flex items-center gap-2">
                    <AgentTile agent=agent />
                    <span class="hidden @md:inline">{agent.name}</span>
                    <span class="sr-only @md:hidden">{agent.name}</span>
                </span>
            </td>
            <td class="py-2.5 text-end">
                <Badge variant=variant>
                    <Swap swap_key=word>{move || word.get()}</Swap>
                </Badge>
            </td>
        </tr>
    }
}

/// The changes and the comment as a table, each with where it stands.
#[component]
fn ChangeTable(state: Signal<DocState>) -> impl IntoView {
    let rows = Memo::new(move |_| state.with(rows_of));
    let has_rows = move || rows.with(|rows| !rows.is_empty());
    let row = move |first: TableRow| {
        let key = first.key;
        let current = Signal::derive(move || rows.with(|rows| row_of(rows, key, first)));
        view! { <ChangeRow row=current /> }
    };
    let empty = || {
        view! { <p class="text-muted-foreground py-10 text-center text-[13px]">{EMPTY_TABLE}</p> }
    };

    view! {
        <Show when=has_rows fallback=empty>
            <table class="w-full text-start text-[13px]">
                <thead>
                    <tr class="text-muted-foreground text-xs">
                        <th class="pb-2 text-start font-normal">"Change"</th>
                        <th class="pb-2 text-start font-normal">"Author"</th>
                        <th class="pb-2 text-end font-normal">"State"</th>
                    </tr>
                </thead>
                <tbody>
                    <For each=move || rows.get() key=|row| row.key children=row />
                </tbody>
            </table>
        </Show>
    }
}

fn found_in(page: &Element, selector: &str) -> Option<Element> {
    let found = page.query_selector(selector);
    found.ok().flatten()
}

fn paragraph_in(page: &Element, target: Option<ParagraphId>) -> Option<Element> {
    let key = target?.key();
    let selector = format!("[data-paragraph='{key}']");
    found_in(page, &selector)
}

/// Puts the agent's pointer on its paragraph, at its reach along it. A
/// pointer whose agent is on no paragraph stays where it was.
fn place_pointer(page: &Element, bounds: &DomRect, agent: AgentId, target: Option<ParagraphId>) {
    let selector = format!("[data-pointer='{}']", agent.key());
    let pointer = found_in(page, &selector);
    let Some(pointer) = pointer else {
        return;
    };
    let paragraph = paragraph_in(page, target);
    let Some(paragraph) = paragraph else {
        return;
    };
    let pointer: HtmlElement = pointer.unchecked_into();
    let found = paragraph.get_bounding_client_rect();
    let reach = found.width() * reach_of(agent);
    let left = found.left() - bounds.left();
    let top = found.top() - bounds.top();
    let x = left + reach;
    let y = top + POINTER_DROP;
    let translate = format!("{x}px {y}px");
    let style = pointer.style();
    let _ = style.set_property("translate", &translate);
}

fn place_pointers(page: &Element, targets: &Targets) {
    let bounds = page.get_bounding_client_rect();
    for (agent, target) in targets {
        place_pointer(page, &bounds, *agent, *target);
    }
}

/// Places the pointers again each time the page changes size. Dropping it
/// stops watching.
struct PointersWatch {
    observer: ResizeObserver,
    _on_resize: Closure<dyn Fn()>,
}

impl PointersWatch {
    fn start(page: Element, targets: Targets) -> Option<Self> {
        place_pointers(&page, &targets);
        let observed = page.clone();
        let on_resize = Closure::<dyn Fn()>::new(move || {
            place_pointers(&page, &targets);
        });
        let callback = on_resize.as_ref().unchecked_ref();
        let observer = ResizeObserver::new(callback).ok()?;
        observer.observe(&observed);
        let watch = Self {
            observer,
            _on_resize: on_resize,
        };
        Some(watch)
    }
}

impl Drop for PointersWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn targets_of(state: &DocState) -> Targets {
    let writer = pointer_of(state, AgentId::Writer);
    let reviewer = pointer_of(state, AgentId::Reviewer);
    [
        (AgentId::Writer, writer.target),
        (AgentId::Reviewer, reviewer.target),
    ]
}

/// An agent in the document's header, with what it does now.
#[component]
fn AgentLabel(agent_id: AgentId, state: Signal<DocState>) -> impl IntoView {
    let agent = agent_of(agent_id);
    let action = Signal::derive(move || {
        let pointer = state.with(|state| pointer_of(state, agent_id));
        pointer.action.to_string()
    });

    view! {
        <li class="text-muted-foreground flex items-center gap-2 text-xs">
            <AgentTile agent=agent />
            {agent.name}
            <Swap swap_key=action>{move || action.get()}</Swap>
        </li>
    }
}

/// A brief two agents edit at once: each has a named pointer that glides
/// to the paragraph it works on, a suggestion types itself as a tracked
/// change, the reviewer comments in the margin, and the table lists it all.
#[component]
pub fn AgentReview05() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let page_ref = NodeRef::<Article>::new();
    let watch = StoredValue::new_local(None::<PointersWatch>);
    let pending_count = Memo::new(move |_| state.with(pending_count_of));
    let pending_phrase = Signal::derive(move || pending_phrase_of(pending_count.get()));
    let pending_value = Signal::derive(move || pending_count.get() as f64);
    let has_no_pending = Signal::derive(move || pending_count.get() == 0);
    let message = Signal::derive(move || {
        let phrase = pending_phrase.get();
        let message = spoken_unless(is_autoplaying.get(), &phrase);
        message.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let doc_view = Memo::new(move |_| state.with(|state| state.view));
    let view_value = Signal::derive(move || doc_view.get().value().to_string());
    let is_doc = move || doc_view.get() == DocView::Doc;
    let targets = Memo::new(move |_| state.with(targets_of));
    // Effects run after the page has the render, and never on the server.
    Effect::new(move |_| {
        let current = targets.get();
        doc_view.track();
        let Some(page) = page_ref.get() else {
            return;
        };
        let page: Element = page.unchecked_into();
        let started = PointersWatch::start(page, current);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    let accept_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("accept-all");
        pressed_solid_of(is_pressed).to_string()
    });
    let pointers_class = move || pointers_hidden_of(doc_view.get());
    let comment = Signal::derive(move || state.with(|state| state.comment));
    let change_view = Callback::new(move |value: String| {
        let next = view_of(&value);
        act.run(DocAction::View(next));
    });
    let decide = Callback::new(move |(id, decision): (ChangeId, Decision)| {
        act.run(DocAction::Decided(id, decision));
    });
    let resolve_comment = Callback::new(move |_: ()| {
        act.run(DocAction::Comment(CommentStatus::Resolved));
    });
    let handlers = ChangeHandlers {
        state,
        pressed,
        is_active: session.is_in_view,
        on_decide: decide,
    };
    let agent_labels = move || {
        let labels = AGENT_ORDER.into_iter();
        let labels = labels.map(|agent_id| view! { <AgentLabel agent_id=agent_id state=state /> });
        labels.collect_view()
    };
    let paragraphs = move || {
        let rows = PARAGRAPHS.iter();
        let rows = rows.map(|paragraph| {
            view! {
                <ParagraphRow
                    paragraph=paragraph
                    comment=comment
                    on_resolve_comment=resolve_comment
                    handlers=handlers
                />
            }
        });
        rows.collect_view()
    };
    let pointers = move || {
        let marks = AGENT_ORDER.into_iter();
        let marks = marks.map(|agent_id| {
            let pointer = Signal::derive(move || state.with(|state| pointer_of(state, agent_id)));
            view! { <AgentPointer agent=agent_of(agent_id) pointer=pointer /> }
        });
        marks.collect_view()
    };

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-8"
            >
                <div class="mx-auto flex max-w-4xl flex-col gap-3">
                    <div class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <Segments
                            label="View"
                            value=view_value
                            segments=view_segments()
                            on_value_change=change_view
                        />
                        <span class="text-muted-foreground min-w-40 flex-1 text-xs">
                            <WordRoll text=pending_phrase value=pending_value />
                        </span>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the edits"
                        />
                        <Button
                            r#type="button"
                            size=ButtonSize::Sm
                            disabled=has_no_pending
                            on_click=move |_| act.run(DocAction::AcceptAll)
                            class=accept_class
                        >
                            "Accept all"
                        </Button>
                    </div>

                    <article
                        node_ref=page_ref
                        aria-label=DOC_TITLE
                        class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative flex min-h-[26rem] flex-col gap-6 rounded-xl p-5 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:p-10"
                    >
                        <header class="flex flex-col gap-2">
                            <h1 class="text-2xl font-semibold text-balance">{DOC_TITLE}</h1>
                            <ul
                                aria-label="Agents in this document"
                                class="flex flex-wrap items-center gap-x-4 gap-y-1"
                            >
                                {agent_labels}
                                <li class="text-muted-foreground text-xs">"Illustrative spend"</li>
                            </ul>
                        </header>

                        <Show when=is_doc>{paragraphs}</Show>
                        <Show when=move || !is_doc()>
                            <ChangeTable state=state />
                        </Show>

                        <div class=pointers_class>{pointers}</div>
                    </article>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}
