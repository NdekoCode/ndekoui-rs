pub mod composer;
pub mod data;
pub mod run_panel;
pub mod session;

use leptos::html::Div;
use leptos::prelude::*;
use ndekoui_leptos::icons::{FeatherIcon, ListChecksIcon, XIcon};
use ndekoui_leptos::motion::{PresenceMotion, use_presence};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::hooks::use_session::use_session;
use crate::components::lib::agent_run::{ApprovalDecision, RunSnapshot, pending_approvals_of};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::streamed_text::{StreamedWords, shown_count_of, use_revealed_count};

use self::composer::Composer;
use self::data::{
    ANSWER, CONVERSATION_TITLE, DENIED_LINE, FOLLOW_UP_REPLY, PERSON_NAME, PROMPT, SENT_LINE,
    SOURCES, Source,
};
use self::run_panel::{RunPanel, done_steps_of};
use self::session::{ChatAction, Phase, is_over, session};

const WORD_MS: u32 = 48;

const ASSISTANT_TILE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

const SOURCE_TILE: &str = "bg-foreground/[0.04] flex h-9 items-center gap-2 rounded-lg ps-1 pe-2.5 text-xs transition-[opacity,scale] duration-300 ease-(--ease-out-strong) starting:scale-90 starting:opacity-0";

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

const RUN_ASIDE: &str = "bg-card hairline-ring ring-border hidden w-80 shrink-0 overflow-y-auto rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:flex";

const SUGGESTION: &str = "h-auto max-w-full rounded-xl px-3 py-2 text-start whitespace-normal";

fn status_word_of(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Thinking => Some("Thinking"),
        Phase::Reading => Some("Reading your sources"),
        Phase::Sending => Some("Sending the email"),
        _ => None,
    }
}

fn closing_line_of(phase: Phase) -> Option<&'static str> {
    match phase {
        Phase::Done => Some(SENT_LINE),
        Phase::Stopped => Some(DENIED_LINE),
        _ => None,
    }
}

fn announcement_of(phase: Phase) -> &'static str {
    if phase == Phase::Waiting {
        return "The assistant asks to send an email. Allow or deny it.";
    }
    closing_line_of(phase).unwrap_or_default()
}

/// The text a line shows: its own, or while it leaves, the one it last
/// showed.
fn kept_of(current: Option<&'static str>, previous: Option<&String>) -> String {
    if let Some(text) = current {
        return text.to_string();
    }
    previous.cloned().unwrap_or_default()
}

/// The title of the approval the run waits on, if any.
fn approval_title_of(run: &RunSnapshot) -> Option<String> {
    let pending = pending_approvals_of(run);
    let first = pending.first()?;
    Some(first.title.clone())
}

/// The field sends before the first question and once the run is over.
fn can_send_in(has_asked: bool, phase: Phase) -> bool {
    let is_finished = is_over(phase);
    let is_running = has_asked && !is_finished;
    !is_running
}

fn shown_sources_of(shown: usize) -> Vec<&'static Source> {
    let sources = SOURCES.iter().take(shown);
    sources.collect()
}

fn numbered(texts: &[String]) -> Vec<(usize, String)> {
    let pairs = texts.iter().cloned().enumerate();
    pairs.collect()
}

fn assistant_tile() -> impl IntoView {
    view! {
        <span aria-hidden="true" class=ASSISTANT_TILE>
            <FeatherIcon class="size-4" />
        </span>
    }
}

/// Only this text draws again while the answer streams.
#[component]
fn StreamedAnswer(phase: Signal<Phase>, is_active: Signal<bool>) -> impl IntoView {
    let words = words_of(ANSWER);
    let total = words.len();
    let is_streaming = Signal::derive(move || phase.get() == Phase::Streaming);
    let is_running = Signal::derive(move || is_streaming.get() && is_active.get());
    let count = use_revealed_count(
        Signal::stored(total),
        is_running,
        Signal::stored(WORD_MS),
        1,
    );
    let shown = Signal::derive(move || shown_count_of(is_streaming.get(), count.get(), total));

    view! {
        <p class="text-sm leading-relaxed">
            <StreamedWords words=words shown=shown keeps_place=false />
        </p>
    }
}

#[component]
fn StatusLine(#[prop(into)] word: Signal<String>) -> impl IntoView {
    view! {
        <p class="text-muted-foreground flex h-7 items-center gap-2 text-[13px]">
            <span aria-hidden="true" class="bg-primary size-1.5 animate-pulse rounded-full"></span>
            <Swap swap_key=word>{word.get_untracked()}</Swap>
        </p>
    }
}

/// The sources read so far, each tile scaling in as it lands.
#[component]
fn SourceTiles(#[prop(into)] shown: Signal<usize>) -> impl IntoView {
    let sources = move || shown_sources_of(shown.get());

    view! {
        <ul aria-label="Sources read" class="flex flex-wrap gap-1.5">
            <For each=sources key=|source| source.id let:source>
                <li class=SOURCE_TILE>
                    <BrandTile brand=source.brand size=BrandTileSize::Lg />
                    <span class="flex flex-col leading-tight">
                        <span class="font-medium">{source.title}</span>
                        <span class="text-muted-foreground">{source.product}</span>
                    </span>
                </li>
            </For>
        </ul>
    }
}

#[component]
fn PersonMessage(text: String) -> impl IntoView {
    view! {
        <div class="flex items-end justify-end gap-2">
            <p class=PERSON_BUBBLE>{text}</p>
            <Avatar
                class="hidden size-7 @md:inline-flex"
                seed=PERSON_NAME
                attr:role="img"
                attr:aria-label=PERSON_NAME
            />
        </div>
    }
}

/// The assistant's turn: what it is doing, the sources it read, the
/// answer, then how the run ended. Mounted with the question, so the
/// first status shows at rest.
#[component]
fn AssistantTurn(
    #[prop(into)] phase: Signal<Phase>,
    #[prop(into)] sources_shown: Signal<usize>,
    is_active: Signal<bool>,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let status_word = Memo::new(move |_| status_word_of(phase.get()));
    let has_status = Signal::derive(move || status_word.get().is_some());
    let kept_word =
        Memo::new(move |previous: Option<&String>| kept_of(status_word.get(), previous));
    let closing_line = Memo::new(move |_| closing_line_of(phase.get()));
    let has_closing = Signal::derive(move || closing_line.get().is_some());
    let kept_line =
        Memo::new(move |previous: Option<&String>| kept_of(closing_line.get(), previous));
    let status_presence = use_presence(has_status, motion);
    let closing_presence = use_presence(has_closing, motion);
    let shows_answer = move || phase.get() >= Phase::Streaming;

    view! {
        <div class="flex items-start gap-2.5">
            {assistant_tile()}
            <div class="flex min-w-0 flex-1 flex-col gap-3">
                <Show when=move || status_presence.is_mounted()>
                    <div
                        class="overflow-hidden"
                        style=move || status_presence.style()
                        node_ref=status_presence.node()
                    >
                        <StatusLine word=kept_word />
                    </div>
                </Show>
                <SourceTiles shown=sources_shown />
                <Show when=shows_answer>
                    <StreamedAnswer phase=phase is_active=is_active />
                </Show>
                <Show when=move || closing_presence.is_mounted()>
                    <p
                        class="overflow-hidden text-sm leading-relaxed"
                        style=move || closing_presence.style()
                        node_ref=closing_presence.node()
                    >
                        {move || kept_line.get()}
                    </p>
                </Show>
            </div>
        </div>
    }
}

/// A conversation beside its run: the assistant reads three sources,
/// streams its answer and asks before it sends an email, in the place of
/// the field, while the plan, each tool call and the cost tick in the run
/// panel, a sheet in a narrow container. Clicking in the block lets the
/// person answer; Replay plays it again.
#[component]
pub fn AgentChat01() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_in_view = session.is_in_view;
    let should_reduce_motion = use_prefers_reduced_motion();
    let row_motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let is_sheet_open = RwSignal::new(false);
    let list_ref = NodeRef::<Div>::new();
    let phase = Memo::new(move |_| state.with(|state| state.phase));
    let run = Memo::new(move |_| state.with(|state| state.run.clone()));
    let question = Memo::new(move |_| state.with(|state| state.question.clone()));
    let sources_shown = Memo::new(move |_| state.with(|state| state.sources_shown));
    let follow_ups = Memo::new(move |_| state.with(|state| state.follow_ups.clone()));
    let draft = Memo::new(move |_| state.with(|state| state.draft.clone()));
    let approval = Memo::new(move |_| run.with(approval_title_of));
    let has_asked = Memo::new(move |_| question.with(Option::is_some));
    let can_send = Signal::derive(move || can_send_in(has_asked.get(), phase.get()));
    let follow_count = Memo::new(move |_| follow_ups.with(Vec::len));
    let done_steps = move || run.with(done_steps_of);
    let total_steps = move || run.with(|run| run.plan.len());
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let message = Signal::derive(move || {
        let announcement = announcement_of(phase.get());
        spoken_unless(is_autoplaying.get(), announcement).to_string()
    });
    let sheet_expanded = move || is_sheet_open.get().to_string();
    let close_sheet = Callback::new(move |()| is_sheet_open.set(false));
    let change_draft = Callback::new(move |text: String| act.run(ChatAction::Typed(text)));
    let send = Callback::new(move |()| act.run(ChatAction::Sent));
    let decide =
        Callback::new(move |decision: ApprovalDecision| act.run(ChatAction::Decided(decision)));
    let fill_suggestion = move |_: leptos::ev::MouseEvent| {
        let text = PROMPT.to_string();
        act.run(ChatAction::Typed(text));
    };
    let is_empty = move || !has_asked.get();
    let question_text = move || question.get_untracked().unwrap_or_default();
    let numbered_follow_ups = move || follow_ups.with(|texts| numbered(texts));
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        phase.track();
        sources_shown.track();
        follow_count.track();
        let Some(list) = list_ref.get() else {
            return;
        };
        let height = list.scroll_height();
        list.set_scroll_top(height);
    });

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container relative h-dvh min-h-[36rem] w-full overflow-hidden"
            >
                <div class="mx-auto flex h-full max-w-6xl gap-3 p-3 @3xl:p-4">
                    <section aria-label="Conversation" class="flex min-w-0 flex-1 flex-col gap-3">
                        <header class="flex h-9 shrink-0 items-center gap-2.5">
                            {assistant_tile()}
                            <div class="flex min-w-0 flex-1 flex-col leading-tight">
                                <h2 class="truncate text-sm font-medium">{CONVERSATION_TITLE}</h2>
                                <span class="text-muted-foreground text-xs">"Assistant"</span>
                            </div>
                            <ReplayButton is_shown=can_replay on_replay=session.restart />
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                attr:aria-expanded=sheet_expanded
                                on_click=move |_| is_sheet_open.set(true)
                                class="@3xl:hidden"
                            >
                                <ListChecksIcon />
                                "Run"
                                <span class="text-muted-foreground tabular-nums">
                                    {done_steps}
                                    "/"
                                    {total_steps}
                                </span>
                            </Button>
                        </header>

                        <div
                            node_ref=list_ref
                            class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto py-2"
                        >
                            <Show when=is_empty>
                                <div class="m-auto flex max-w-sm flex-col items-center gap-3 text-center">
                                    <p class="text-muted-foreground text-[13px]">
                                        "Ask about your accounts. The assistant reads your tools and asks before it sends anything."
                                    </p>
                                    <Button
                                        r#type="button"
                                        variant=ButtonVariant::Outline
                                        on_click=fill_suggestion
                                        class=SUGGESTION
                                    >
                                        {PROMPT}
                                    </Button>
                                </div>
                            </Show>

                            <Show when=move || has_asked.get()>
                                <PersonMessage text=question_text() />
                                <AssistantTurn
                                    phase=phase
                                    sources_shown=sources_shown
                                    is_active=is_in_view
                                    motion=row_motion
                                />
                            </Show>

                            <For each=numbered_follow_ups key=|(index, _)| *index let:entry>
                                <div class="flex flex-col gap-4">
                                    <PersonMessage text=entry.1 />
                                    <div class="flex items-start gap-2.5">
                                        {assistant_tile()}
                                        <p class="pt-1 text-sm leading-relaxed">{FOLLOW_UP_REPLY}</p>
                                    </div>
                                </div>
                            </For>
                        </div>

                        <Composer
                            approval=approval
                            draft=draft
                            can_send=can_send
                            pressed=pressed
                            on_draft_change=change_draft
                            on_send=send
                            on_decide=decide
                        />
                    </section>

                    <aside aria-label="Run" class=RUN_ASIDE>
                        <RunPanel run=run class="w-full" />
                    </aside>

                    <InlineSheet
                        label="Run"
                        close_label="Close the run"
                        side=InlineSheetSide::Bottom
                        closer=InlineSheetCloser::None
                        is_modal=false
                        is_open=is_sheet_open
                        on_close=close_sheet
                        class="z-10 @3xl:hidden"
                        panel_class="max-h-[80%] gap-3 overflow-y-auto p-4"
                    >
                        <div class="flex items-center justify-between">
                            <h2 class="text-sm font-medium">"Run"</h2>
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                attr:aria-label="Close the run"
                                on_click=move |_| is_sheet_open.set(false)
                                class="text-muted-foreground"
                            >
                                <XIcon />
                            </Button>
                        </div>
                        <RunPanel run=run />
                    </InlineSheet>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
