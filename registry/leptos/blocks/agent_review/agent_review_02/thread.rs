use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronDownIcon, CircleCheckIcon};

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{
    CODER, DiffLine, LineKind, NOTE_REPLY, OLD_REPLY, OLD_THREAD_LINE, PULL_REQUEST, REVIEWER_NAME,
    SUGGESTION, SUGGESTION_REPLY,
};
use super::session::{ReplyStatus, Thread};

const CHEVRON: &str = "text-muted-foreground ms-auto size-4 transition-transform duration-200 ease-(--ease-out-strong)";

pub fn sign_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => " ",
        LineKind::Added => "+",
        LineKind::Removed => "-",
    }
}

pub fn line_tint_of(kind: LineKind) -> &'static str {
    match kind {
        LineKind::Same => "",
        LineKind::Added => "bg-success/10",
        LineKind::Removed => "bg-destructive/10",
    }
}

#[component]
fn CoderTile() -> impl IntoView {
    let color = series_color_of(CODER.series);

    view! { <MeshTile seed=CODER.name.to_string() color=color class="size-6 rounded-md" /> }
}

#[component]
fn TypingDots() -> impl IntoView {
    view! {
        <span class="flex h-6 items-center gap-1" role="status">
            <span class="sr-only">"Coder is writing a reply"</span>
            <span class="bg-muted-foreground size-1.5 animate-pulse rounded-full" />
            <span class="bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:160ms]" />
            <span class="bg-muted-foreground size-1.5 animate-pulse rounded-full [animation-delay:320ms]" />
        </span>
    }
}

/// The button shows idle until the work runs: once done, the line that
/// says where it landed takes its place.
fn morph_state_of(apply: MorphState) -> MorphState {
    if apply == MorphState::Busy {
        return MorphState::Busy;
    }
    MorphState::Idle
}

fn pressed_quiet_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-[0.94] bg-foreground/[0.07]";
    }
    ""
}

fn suggestion_line_view(line: DiffLine) -> impl IntoView {
    let classes = cn(&["flex gap-2 px-2", line_tint_of(line.kind)]);
    view! {
        <li class=classes>
            <span aria-hidden="true" class="text-muted-foreground w-3 shrink-0 select-none">
                {sign_of(line.kind)}
            </span>
            <code class="break-all whitespace-pre-wrap">{line.text}</code>
        </li>
    }
}

fn apply_control_of(
    is_applied: bool,
    apply: Signal<MorphState>,
    is_pressed: Signal<bool>,
    on_apply: Callback<()>,
) -> AnyView {
    if is_applied {
        return view! {
            <span class="text-success-foreground flex items-center gap-1.5 text-xs font-medium">
                <DrawnCheck tone=DrawnCheckTone::Success entrance=DrawnCheckEntrance::Draw />
                "Applied in"
                <code class="font-mono">{PULL_REQUEST.commit}</code>
            </span>
        }
        .into_any();
    }
    let state = Signal::derive(move || morph_state_of(apply.get()));
    let class = Signal::derive(move || pressed_solid_of(is_pressed.get()).to_string());
    view! {
        <MorphButton
            r#type="button"
            size=ButtonSize::Sm
            state=state
            labels=MorphLabels::new("Apply suggestion", "Applying", "Applied")
            on_click=move |_| on_apply.run(())
            class=class
        />
    }
    .into_any()
}

#[component]
fn SuggestionBlock(
    apply: Signal<MorphState>,
    is_pressed: Signal<bool>,
    on_apply: Callback<()>,
) -> impl IntoView {
    let is_applied = Signal::derive(move || apply.get() == MorphState::Done);
    let applied_key = Signal::derive(move || is_applied.get().to_string());
    let lines = SUGGESTION
        .into_iter()
        .map(suggestion_line_view)
        .collect_view();

    view! {
        <div class="bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2">
            <span class="text-muted-foreground px-1 text-xs">"Suggested change"</span>
            <ol class="bg-card dark:bg-foreground/[0.04] overflow-hidden rounded-md py-1 font-mono text-xs leading-5">
                {lines}
            </ol>
            <div class="flex min-h-7 items-center px-1">
                <Swap swap_key=applied_key>
                    {move || apply_control_of(is_applied.get(), apply, is_pressed, on_apply)}
                </Swap>
            </div>
        </div>
    }
}

fn reply_text_of(line_key: &str, reply: ReplyStatus) -> &'static str {
    if line_key == OLD_THREAD_LINE {
        return OLD_REPLY;
    }
    if reply == ReplyStatus::Suggestion {
        return SUGGESTION_REPLY;
    }
    NOTE_REPLY
}

fn chevron_of(is_folded: bool) -> &'static str {
    if is_folded {
        return "rotate-0";
    }
    "rotate-180"
}

/// A conversation on a line: the comment, the agent's reply with its
/// suggested change, and once resolved, a header that folds it.
#[component]
pub fn ReviewThread(
    thread: Signal<Thread>,
    pressed: Signal<Option<&'static str>>,
    on_apply: Callback<&'static str>,
    on_resolve: Callback<&'static str>,
    on_toggle_fold: Callback<&'static str>,
) -> impl IntoView {
    let line_key = thread.with_untracked(|thread| thread.line_key);
    let reply = Signal::derive(move || thread.with(|thread| thread.reply));
    let is_typing = Signal::derive(move || reply.get() == ReplyStatus::Typing);
    let has_suggestion = move || reply.get() == ReplyStatus::Suggestion;
    let is_folded = Signal::derive(move || thread.with(|thread| thread.is_folded));
    let is_open = Signal::derive(move || !is_folded.get());
    let is_resolved = move || thread.with(|thread| thread.is_resolved);
    let comment = move || thread.with(|thread| thread.comment.clone());
    let reply_text = move || reply_text_of(line_key, reply.get());
    let apply = Signal::derive(move || thread.with(|thread| thread.apply));
    let is_apply_pressed = Signal::derive(move || pressed.get() == Some("apply"));
    let resolve_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("resolve");
        pressed_quiet_of(is_pressed).to_string()
    });
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, chevron_of(is_folded.get())]));
    let apply_this = Callback::new(move |_: ()| on_apply.run(line_key));

    view! {
        <div class="bg-card hairline-ring ring-border dark:bg-foreground/[0.04] rounded-lg font-sans shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <Show when=is_resolved>
                <button
                    type="button"
                    aria-expanded=move || is_open.get().to_string()
                    on:click=move |_| on_toggle_fold.run(line_key)
                    class="hover:bg-foreground/[0.03] focus-visible:ring-ring/25 flex h-9 w-full cursor-pointer items-center gap-2 rounded-lg px-3 text-start text-xs outline-none focus-visible:ring-[3px]"
                >
                    <CircleCheckIcon class="text-success-foreground size-4 shrink-0" />
                    <span class="font-medium">"Resolved conversation"</span>
                    <span class="text-muted-foreground">"2 comments"</span>
                    <ChevronDownIcon class=chevron_class />
                </button>
            </Show>
            <Fold open=is_open>
                <div class="flex flex-col gap-3 p-3">
                    <div class="flex gap-2.5">
                        <Avatar class="size-6" seed=REVIEWER_NAME />
                        <div class="flex min-w-0 flex-col">
                            <span class="text-xs leading-6 font-medium">{REVIEWER_NAME}</span>
                            <p class="text-[13px] leading-relaxed">{comment}</p>
                        </div>
                    </div>
                    <div class="flex gap-2.5">
                        <CoderTile />
                        <div class="flex min-w-0 flex-1 flex-col gap-2">
                            <span class="text-xs leading-6 font-medium">{CODER.name}</span>
                            <Show
                                when=move || !is_typing.get()
                                fallback=|| view! { <TypingDots /> }
                            >
                                <p class="text-[13px] leading-relaxed transition-opacity duration-300 starting:opacity-0">
                                    {reply_text}
                                </p>
                            </Show>
                            <Show when=has_suggestion>
                                <SuggestionBlock
                                    apply=apply
                                    is_pressed=is_apply_pressed
                                    on_apply=apply_this
                                />
                            </Show>
                        </div>
                    </div>
                    <Show when=move || !is_resolved()>
                        <div class="flex justify-end">
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                size=ButtonSize::Sm
                                disabled=is_typing
                                on_click=move |_| on_resolve.run(line_key)
                                class=resolve_class
                            >
                                "Resolve conversation"
                            </Button>
                        </div>
                    </Show>
                </div>
            </Fold>
        </div>
    }
}
