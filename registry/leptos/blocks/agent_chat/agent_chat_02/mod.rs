pub mod artifact_panel;
pub mod data;
pub mod session;
pub mod split;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowUpIcon, CodeIcon, FeatherIcon};

use crate::components::hooks::use_session::use_session;
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::inline_sheet::{InlineSheet, InlineSheetCloser, InlineSheetSide};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::artifact_panel::ArtifactPanel;
use self::data::{FILE_NAME, FIRST_REPLY, SECOND_REPLY};
use self::session::{APPLY_MS, ArtifactAction, Stage, can_send_at, session};
use self::split::{DEFAULT_SPLIT, ResizeHandle, split_value_of};

const ASSISTANT_TILE: &str = "gem-plate inline-flex size-7 shrink-0 items-center justify-center rounded-lg [--gem:var(--primary)]";

const VERSION_CARD: &str = "bg-card hairline-ring hover:bg-foreground/[0.03] focus-visible:ring-ring dark:bg-foreground/[0.04] flex h-11 w-fit max-w-full cursor-pointer items-center gap-2.5 rounded-xl ps-2 pe-3 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[background-color,box-shadow] duration-150 outline-none focus-visible:ring-2 active:scale-[0.97]";

const COMPOSER: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 flex items-end gap-2 rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

const ARTIFACT_ASIDE: &str = "bg-card hairline-ring ring-border hidden min-w-0 flex-1 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @3xl:flex";

fn placeholder_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Idle => "Ask for a section of your page",
        Stage::Written => "Ask for a change",
        Stage::Revised => "Replay to run the demonstration again",
        _ => "The assistant is writing",
    }
}

fn announcement_of(stage: Stage) -> &'static str {
    match stage {
        Stage::Written => "The first version is ready in the artifact.",
        Stage::Revised => "The second version is ready. Changes shows what moved.",
        _ => "",
    }
}

fn is_send_key(event: &leptos::ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn current_card_of(is_current: bool) -> &'static str {
    if is_current {
        return "ring-primary/50";
    }
    "ring-foreground/12"
}

fn assistant_tile() -> impl IntoView {
    view! {
        <span aria-hidden="true" class=ASSISTANT_TILE>
            <FeatherIcon class="size-4" />
        </span>
    }
}

/// A message the person sent.
#[component]
fn PersonMessage(#[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <p class="bg-foreground/[0.06] max-w-[85%] self-end rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed">
            {text}
        </p>
    }
}

/// What the assistant is doing while it writes.
#[component]
fn WorkingLine(word: String) -> impl IntoView {
    view! {
        <p class="text-muted-foreground flex h-7 items-center gap-2 text-[13px]">
            <span aria-hidden="true" class="bg-primary size-1.5 animate-pulse rounded-full"></span>
            {word}
        </p>
    }
}

/// The version a reply wrote, which opens it in the artifact.
#[component]
fn VersionCard(
    version: u8,
    #[prop(into)] is_current: Signal<bool>,
    on_open: Callback<u8>,
) -> impl IntoView {
    let classes = move || cn(&[VERSION_CARD, current_card_of(is_current.get())]);
    let pressed = move || is_current.get().to_string();

    view! {
        <button
            type="button"
            aria-pressed=pressed
            on:click=move |_| on_open.run(version)
            class=classes
        >
            <span
                aria-hidden="true"
                class="keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md"
            >
                <CodeIcon class="size-3.5" />
            </span>
            <span class="flex min-w-0 flex-col leading-tight">
                <span class="truncate font-mono text-xs font-medium">{FILE_NAME}</span>
                <span class="text-muted-foreground text-xs">{format!("Version {version}")}</span>
            </span>
        </button>
    }
}

/// The assistant's turn: what it is doing, then its reply and the version
/// it wrote.
#[component]
fn Reply(
    #[prop(into)] is_working: Signal<bool>,
    #[prop(into)] working_word: String,
    text: &'static str,
    version: u8,
    #[prop(into)] current_version: Signal<u8>,
    on_open: Callback<u8>,
) -> impl IntoView {
    let is_current = Signal::derive(move || current_version.get() == version);

    view! {
        <div class="flex items-start gap-2.5">
            {assistant_tile()}
            <Show when=move || is_working.get()>
                <WorkingLine word=working_word.clone() />
            </Show>
            <Show when=move || !is_working.get()>
                <div class="flex min-w-0 flex-1 flex-col gap-2.5 pt-1">
                    <p class="text-sm leading-relaxed transition-opacity duration-300 starting:opacity-0">
                        {text}
                    </p>
                    <VersionCard version=version is_current=is_current on_open=on_open />
                </div>
            </Show>
        </div>
    }
    .into_any()
}

/// A chat beside the artifact it writes: a first version streams into the
/// panel, a revision follows, its changes show and a version is applied.
/// On a narrow piece the artifact opens in a sheet under the chat.
#[component]
pub fn AgentChat02() -> impl IntoView {
    let session = use_session::<Div, _, _>(session());
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let is_in_view = session.is_in_view;
    let split = RwSignal::new(DEFAULT_SPLIT);
    let layout_ref = NodeRef::<Div>::new();
    let timeouts = use_timeouts();
    let stage = Memo::new(move |_| state.with(|state| state.stage));
    let version = Memo::new(move |_| state.with(|state| state.version));
    let draft = Memo::new(move |_| state.with(|state| state.draft.clone()));
    let is_sheet_open = Memo::new(move |_| state.with(|state| state.is_sheet_open));
    let first_ask = Memo::new(move |_| state.with(|state| state.asks.first().cloned()));
    let second_ask = Memo::new(move |_| state.with(|state| state.asks.get(1).cloned()));
    let is_send_disabled = Signal::derive(move || !can_send_at(stage.get()));
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let message = Signal::derive(move || {
        let announcement = announcement_of(stage.get());
        spoken_unless(is_autoplaying.get(), announcement).to_string()
    });
    let split_style = move || format!("--split:{}", split_value_of(split.get()));
    let change_split = Callback::new(move |next: f64| {
        if let Some(layout) = layout_ref.get_untracked() {
            let value = split_value_of(next);
            let style = HtmlElement::style(&layout);
            let _ = style.set_property("--split", &value);
        }
        split.set(next);
    });
    let send = move || act.run(ArtifactAction::Sent);
    let handle_keys = move |event: leptos::ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        send();
    };
    let change_draft = move |event: leptos::ev::Event| {
        let text = event_target_value(&event);
        act.run(ArtifactAction::Typed(text));
    };
    let open_version = Callback::new(move |version: u8| {
        act.run(ArtifactAction::Version(version));
        act.run(ArtifactAction::Sheet(true));
    });
    let apply = Callback::new(move |()| {
        act.run(ArtifactAction::Applying);
        let applied = move || act.run(ArtifactAction::Applied);
        timeouts.schedule(applied, u64::from(APPLY_MS));
    });
    let close_sheet = Callback::new(move |()| act.run(ArtifactAction::Sheet(false)));
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        pressed_solid_of(is_pressed).to_string()
    });
    let first_text = move || first_ask.get().unwrap_or_default();
    let second_text = move || second_ask.get().unwrap_or_default();
    let has_first_ask = move || first_ask.with(Option::is_some);
    let has_second_ask = move || second_ask.with(Option::is_some);
    let has_first_reply = move || stage.get() >= Stage::Writing;
    let has_second_reply = move || stage.get() >= Stage::Revising;
    let is_writing = Signal::derive(move || stage.get() == Stage::Writing);
    let is_revising = Signal::derive(move || stage.get() == Stage::Revising);

    let conversation = move || {
        view! {
            <section
                aria-label="Conversation"
                class="flex w-full min-w-0 shrink-0 flex-col gap-3 @3xl:w-(--split)"
            >
                <header class="flex h-9 shrink-0 items-center gap-2.5">
                    {assistant_tile()}
                    <div class="flex min-w-0 flex-1 flex-col leading-tight">
                        <h2 class="truncate text-sm font-medium">"Tallis landing page"</h2>
                        <span class="text-muted-foreground text-xs">"Assistant"</span>
                    </div>
                    <ReplayButton is_shown=can_replay on_replay=session.restart />
                </header>

                <div class="flex min-h-0 flex-1 flex-col gap-4 overflow-y-auto py-2">
                    <Show when=move || stage.get() == Stage::Idle>
                        <p class="text-muted-foreground m-auto max-w-xs text-center text-[13px]">
                            "Ask for a section. The code is written in the artifact, where you can compare versions and apply one."
                        </p>
                    </Show>
                    <Show when=has_first_ask>
                        <PersonMessage text=Signal::derive(first_text) />
                    </Show>
                    <Show when=has_first_reply>
                        <Reply
                            is_working=is_writing
                            working_word=format!("Writing {FILE_NAME}")
                            text=FIRST_REPLY
                            version=1
                            current_version=version
                            on_open=open_version
                        />
                    </Show>
                    <Show when=has_second_ask>
                        <PersonMessage text=Signal::derive(second_text) />
                    </Show>
                    <Show when=has_second_reply>
                        <Reply
                            is_working=is_revising
                            working_word="Revising two places"
                            text=SECOND_REPLY
                            version=2
                            current_version=version
                            on_open=open_version
                        />
                    </Show>
                </div>

                <div class=COMPOSER>
                    <textarea
                        prop:value=move || draft.get()
                        rows="2"
                        aria-label="Message to the assistant"
                        placeholder=move || placeholder_of(stage.get())
                        on:input=change_draft
                        on:keydown=handle_keys
                        class=TEXTAREA
                    ></textarea>
                    <Button
                        r#type="button"
                        size=ButtonSize::Icon
                        attr:aria-label="Send the message"
                        disabled=is_send_disabled
                        on_click=move |_| send()
                        class=send_class
                    >
                        <ArrowUpIcon />
                    </Button>
                </div>
            </section>
        }
        .into_any()
    };
    let artifact = move || {
        view! {
            <aside aria-label="Artifact" class=ARTIFACT_ASIDE>
                <ArtifactPanel
                    state=state
                    pressed=pressed
                    is_active=is_in_view
                    on_action=act
                    on_apply=apply
                    class="w-full"
                />
            </aside>
        }
        .into_any()
    };
    let sheet = move || {
        view! {
            <InlineSheet
                label="Artifact"
                close_label="Close the artifact"
                side=InlineSheetSide::Bottom
                closer=InlineSheetCloser::Grip
                is_modal=false
                is_open=is_sheet_open
                on_close=close_sheet
                class="z-10 @3xl:hidden"
                panel_class="h-[78%] px-4 pb-4"
            >
                <ArtifactPanel
                    state=state
                    pressed=pressed
                    is_active=is_in_view
                    on_action=act
                    on_apply=apply
                    class="flex-1"
                />
            </InlineSheet>
        }
        .into_any()
    };

    view! {
        <ClockGate is_active=is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container relative h-dvh min-h-[36rem] w-full overflow-hidden"
            >
                <div
                    node_ref=layout_ref
                    style=split_style
                    class="mx-auto flex h-full max-w-6xl p-3 @3xl:p-4"
                >
                    {conversation()}

                    <ResizeHandle split=split container=layout_ref on_split_change=change_split />

                    {artifact()}
                </div>

                {sheet()}
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
}
