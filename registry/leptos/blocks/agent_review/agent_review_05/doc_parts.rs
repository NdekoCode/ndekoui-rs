use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, MousePointerIcon, XIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::lib::agent_run::{format_cost, series_color_of};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{AgentId, COMMENT, ChangeId, DocAgent, Paragraph, Segment, agent_of, change_of};
use super::session::{
    ChangeStatus, CommentStatus, Decision, DocState, Pointer, TYPE_TICK_MS, change_status_of,
};

const INSERT_CLASS: &str = "rounded-[3px] underline decoration-2 underline-offset-[3px]";

const ACCEPTED: &str =
    "bg-success/0 starting:bg-success/25 rounded-[3px] transition-colors duration-1000 ease-out";

const DECISION_TRAY: &str = "bg-card hairline-ring ring-foreground/15 dark:bg-foreground/[0.08] ms-1.5 inline-flex items-center gap-0.5 rounded-lg p-0.5 align-middle shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-opacity duration-300 starting:opacity-0";

const DECISION_BUTTON: &str = "focus-visible:ring-ring/40 inline-flex size-5 cursor-pointer items-center justify-center rounded-md outline-none transition-[background-color,scale] duration-150 focus-visible:ring-[3px] active:scale-[0.97]";

const POINTER: &str = "pointer-events-none absolute top-0 left-0 z-10 flex items-start transition-[translate,opacity] duration-700 ease-(--ease-in-out-strong) motion-reduce:transition-none";

/// The key of the comment among the margin's layers.
const COMMENT_KEY: &str = "comment";

fn gem_style_of(agent: &DocAgent) -> String {
    let color = series_color_of(agent.series);
    format!("--gem:{color}")
}

/// The inserted words carry the author's colour as a line and a tint; the
/// text itself stays the text colour.
fn insert_style_of(agent: &DocAgent) -> String {
    let color = series_color_of(agent.series);
    format!(
        "text-decoration-color:{color};background-color:color-mix(in oklab, {color} 14%, transparent)"
    )
}

/// An agent's tile, in its series colour.
#[component]
pub fn AgentTile(agent: &'static DocAgent) -> impl IntoView {
    let color = series_color_of(agent.series);

    view! { <MeshTile seed=agent.name color=color class="size-6 rounded-md" /> }
}

fn typed_of(text: &str, count: usize) -> String {
    let typed = text.chars().take(count);
    typed.collect()
}

/// Only these words re-render while a suggestion types itself.
#[component]
fn TypedInsert(
    text: &'static str,
    agent: &'static DocAgent,
    is_active: Signal<bool>,
) -> impl IntoView {
    let total = Signal::stored(text.len());
    let step = Signal::stored(TYPE_TICK_MS);
    let count = use_revealed_count(total, is_active, step, 1);
    let typed = move || typed_of(text, count.get());

    view! {
        <ins style=insert_style_of(agent) class=INSERT_CLASS>
            {typed}
            <span
                aria-hidden="true"
                class="bg-foreground/60 ms-px inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]"
            ></span>
        </ins>
    }
}

fn pressed_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-90 bg-success/25";
    }
    ""
}

/// Whether the demonstration presses the accept of the change `id`.
fn is_accept_of(pressed: Option<&'static str>, id: ChangeId) -> bool {
    let Some(control) = pressed else {
        return false;
    };
    control.strip_prefix("accept-") == Some(id.key())
}

/// What every tracked change shares: where each one stands, the pressed
/// control, whether the block plays, and the person's decisions.
#[derive(Clone, Copy)]
pub struct ChangeHandlers {
    pub state: Signal<DocState>,
    pub pressed: Signal<Option<&'static str>>,
    pub is_active: Signal<bool>,
    pub on_decide: Callback<(ChangeId, Decision)>,
}

/// The suggested words, with the buttons that accept or reject them.
#[component]
fn PendingInsert(id: ChangeId, handlers: ChangeHandlers) -> impl IntoView {
    let change = change_of(id);
    let agent = agent_of(change.author);
    let accept_label = format!(
        "Accept the suggestion by {}: {}",
        agent.name, change.summary
    );
    let reject_label = format!(
        "Reject the suggestion by {}: {}",
        agent.name, change.summary
    );
    let accept_class = move || {
        let is_pressed = is_accept_of(handlers.pressed.get(), id);
        cn(&[
            DECISION_BUTTON,
            "text-success-foreground hover:bg-success/15",
            pressed_of(is_pressed),
        ])
    };
    let reject_class = cn(&[
        DECISION_BUTTON,
        "text-destructive-ink hover:bg-destructive/10",
    ]);
    let on_decide = handlers.on_decide;

    view! {
        <ins style=insert_style_of(agent) class=INSERT_CLASS>
            {change.inserted}
        </ins>
        <span class=DECISION_TRAY>
            <button
                type="button"
                aria-label=accept_label
                on:click=move |_| on_decide.run((id, Decision::Accepted))
                class=accept_class
            >
                <CheckIcon class="size-3.5" />
            </button>
            <button
                type="button"
                aria-label=reject_label
                on:click=move |_| on_decide.run((id, Decision::Rejected))
                class=reject_class
            >
                <XIcon class="size-3.5" />
            </button>
        </span>
    }
}

fn is_original_of(status: ChangeStatus) -> bool {
    let is_hidden = status == ChangeStatus::Hidden;
    let is_rejected = status == ChangeStatus::Rejected;
    is_hidden || is_rejected
}

fn change_view_of(id: ChangeId, status: ChangeStatus, handlers: ChangeHandlers) -> AnyView {
    let change = change_of(id);
    let has_removal = !change.removed.is_empty();
    if is_original_of(status) {
        // React draws nothing for an empty text, Leptos a space.
        let original = has_removal.then_some(change.removed);
        return view! { <span>{original}</span> }.into_any();
    }
    if status == ChangeStatus::Accepted {
        return view! { <span class=ACCEPTED>{change.inserted}</span> }.into_any();
    }
    let agent = agent_of(change.author);
    let is_typing = status == ChangeStatus::Typing;
    let is_pending = status == ChangeStatus::Pending;
    let gap = has_removal.then_some(" ");
    let removal = has_removal.then(|| {
        view! { <del class="text-muted-foreground decoration-foreground/40">{change.removed}</del> }
    });
    let typing = is_typing.then(|| {
        view! { <TypedInsert text=change.inserted agent=agent is_active=handlers.is_active /> }
    });
    let pending = is_pending.then(|| view! { <PendingInsert id=id handlers=handlers /> });

    view! {
        <span>
            {removal}
            {gap}
            {typing}
            {pending}
        </span>
    }
    .into_any()
}

/// A suggestion in the text: what it strikes out, what it types, and its
/// decision once made.
#[component]
fn TrackedChangeView(id: ChangeId, handlers: ChangeHandlers) -> impl IntoView {
    let status = Memo::new(move |_| handlers.state.with(|state| change_status_of(state, id)));

    move || change_view_of(id, status.get(), handlers)
}

fn segment_view(segment: Segment, handlers: ChangeHandlers) -> AnyView {
    match segment {
        Segment::Text(text) => view! { <span>{text}</span> }.into_any(),
        Segment::Change(id) => view! { <TrackedChangeView id=id handlers=handlers /> }.into_any(),
    }
}

/// Three dots while the reviewer writes its comment.
#[component]
fn TypingDots(name: &'static str) -> impl IntoView {
    view! {
        <span class="flex h-5 items-center gap-1" role="status">
            <span class="sr-only">{name} " is writing a comment"</span>
            <span class="bg-muted-foreground size-1.5 animate-pulse rounded-full"></span>
            <span class="bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:160ms]"></span>
            <span class="bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:320ms]"></span>
        </span>
    }
}

/// The reviewer's comment in the margin, folding in as it is written and
/// out once resolved.
#[component]
fn CommentCard(
    status: Signal<CommentStatus>,
    presence: PresenceRow,
    on_resolve: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);
    let agent = agent_of(COMMENT.author);
    let label = format!("Comment by {}", agent.name);
    let is_typing = move || status.get() == CommentStatus::Typing;
    let is_posted = move || status.get() == CommentStatus::Posted;

    view! {
        <aside
            aria-label=label
            class="overflow-hidden"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="bg-foreground/[0.04] mt-2 flex flex-col gap-1.5 rounded-lg p-2.5 @3xl:mt-0">
                <div class="flex items-center gap-2">
                    <AgentTile agent=agent />
                    <span class="text-xs font-medium">{agent.name}</span>
                </div>
                <Show when=is_typing>
                    <TypingDots name=agent.name />
                </Show>
                <Show when=is_posted>
                    <p class="text-[13px] leading-snug transition-opacity duration-300 starting:opacity-0">
                        {COMMENT.text}
                    </p>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| on_resolve.run(())
                        class="text-muted-foreground -ms-1.5 w-fit"
                    >
                        "Resolve"
                    </Button>
                </Show>
            </div>
        </aside>
    }
}

fn comment_items_of(status: CommentStatus) -> Vec<CommentStatus> {
    let is_typing = status == CommentStatus::Typing;
    let is_posted = status == CommentStatus::Posted;
    let is_shown = is_typing || is_posted;
    if !is_shown {
        return Vec::new();
    }
    vec![status]
}

fn latest_of(
    rows: Vec<PresenceItem<&'static str, CommentStatus>>,
    fallback: CommentStatus,
) -> CommentStatus {
    let row = rows.into_iter().find(|row| row.key == COMMENT_KEY);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

/// The comment in the margin while it is written or open.
#[component]
fn MarginComment(status: Signal<CommentStatus>, on_resolve: Callback<()>) -> impl IntoView {
    let items = Memo::new(move |_| comment_items_of(status.get()));
    let list = use_presence_list(items, |_: &CommentStatus| COMMENT_KEY, PresenceMode::Sync);
    let card = move |row: PresenceItem<&'static str, CommentStatus>| {
        let first = row.item;
        let shown = Signal::derive(move || latest_of(list.rows(), first));
        view! { <CommentCard status=shown presence=row.presence on_resolve=on_resolve /> }
    };

    view! { <For each=move || list.rows() key=|row| row.key children=card /> }
}

/// A paragraph of the brief, with the reviewer's comment beside the one it
/// is about.
#[component]
pub fn ParagraphRow(
    paragraph: &'static Paragraph,
    comment: Signal<CommentStatus>,
    on_resolve_comment: Callback<()>,
    handlers: ChangeHandlers,
) -> impl IntoView {
    let has_comment = COMMENT.paragraph == paragraph.id;
    let segments = move || {
        let views = paragraph.segments.iter();
        let views = views.map(|segment| segment_view(*segment, handlers));
        views.collect_view()
    };
    let margin = move || {
        has_comment.then(|| {
            view! { <MarginComment status=comment on_resolve=on_resolve_comment /> }
        })
    };

    view! {
        <div class="grid gap-x-6 @3xl:grid-cols-[minmax(0,1fr)_14rem]">
            <div class="flex flex-col gap-1">
                <h3 class="text-sm font-semibold">{paragraph.heading}</h3>
                <p data-paragraph=paragraph.id.key() class="text-sm leading-7">
                    {segments}
                </p>
            </div>
            <div>{margin}</div>
        </div>
    }
}

fn idle_tone_of(is_idle: bool) -> &'static str {
    if is_idle {
        return "opacity-0";
    }
    "opacity-100"
}

/// The pointer glides with a transition on its position and fades once
/// its agent has nothing to do.
#[component]
pub fn AgentPointer(agent: &'static DocAgent, pointer: Signal<Pointer>) -> impl IntoView {
    let color = series_color_of(agent.series);
    let icon_style = format!("color:{color}");
    let classes = move || {
        let is_idle = pointer.with(|pointer| pointer.target.is_none());
        cn(&[POINTER, idle_tone_of(is_idle)])
    };
    let action = move || pointer.with(|pointer| pointer.action);
    let cost = move || {
        let spend = pointer.with(|pointer| pointer.spend_usd);
        format_cost(spend)
    };

    view! {
        <span data-pointer=agent.id.key() aria-hidden="true" class=classes>
            <MousePointerIcon class="size-4 fill-current" attr:style=icon_style />
            <span
                style=gem_style_of(agent)
                class="gem-plate mt-3 flex items-center gap-1.5 rounded-full px-2 py-0.5 text-[11px] font-medium whitespace-nowrap"
            >
                {agent.name}
                <span class="opacity-80">{action}</span>
                <span class="tabular-nums">{cost}</span>
            </span>
        </span>
    }
}

/// Where along its paragraph each agent rests, so two pointers on one
/// paragraph do not cover each other.
pub fn reach_of(agent: AgentId) -> f64 {
    match agent {
        AgentId::Writer => 0.42,
        AgentId::Reviewer => 0.12,
    }
}
