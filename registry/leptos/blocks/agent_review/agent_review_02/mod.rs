pub mod data;
pub mod session;
pub mod thread;

use leptos::ev;
use leptos::html::{Div, Textarea};
use leptos::prelude::*;
use ndekoui_leptos::icons::{FileIcon, PlusIcon};
use ndekoui_leptos::motion::{
    PresenceItem, PresenceMode, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_leptos::{cn, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::{pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{
    LineKind, NumberedLine, PULL_REQUEST, count_of_kind, file_lines_of, is_guard_key, numbered,
};
use self::session::{
    APPLY_MS, LOOP_AFTER_MS, REPLY_MS, ReviewAction, ReviewState, Thread, has_guard_of, initial,
    reducer, resting, script, thread_of,
};
use self::thread::{ReviewThread, line_tint_of, sign_of};

const ROW: &str = "group/row flex items-start font-mono text-xs leading-6";

const PLUS: &str = "bg-primary text-primary-foreground flex size-5 cursor-pointer items-center justify-center rounded-md transition-[opacity,scale] duration-150 outline-none group-hover/row:opacity-100 focus-visible:opacity-100 active:scale-[0.97] [@media(hover:none)]:opacity-60";

/// The key of a line's comment field among its layers.
const FIELD_KEY: &str = "field";

fn line_word_of(kind: LineKind) -> Option<&'static str> {
    match kind {
        LineKind::Same => None,
        LineKind::Added => Some("Added: "),
        LineKind::Removed => Some("Removed: "),
    }
}

fn text_of(text: &'static str) -> Option<&'static str> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

fn is_open_thread(thread: &Thread) -> bool {
    !thread.is_resolved
}

fn open_count_of(state: &ReviewState) -> usize {
    state
        .threads
        .iter()
        .filter(|thread| is_open_thread(thread))
        .count()
}

fn conversations_of(count: usize) -> String {
    if count == 0 {
        return String::from("Every conversation is resolved");
    }
    if count == 1 {
        return String::from("1 open conversation");
    }
    format!("{count} open conversations")
}

fn plus_class_of(is_pressed: bool) -> &'static str {
    if is_pressed {
        return "scale-90 opacity-100";
    }
    "opacity-0"
}

/// The lines a suggestion just added light for a moment, then keep the
/// tint of an added line.
fn fresh_class_of(is_fresh: bool) -> &'static str {
    if is_fresh {
        return "transition-colors duration-1000 ease-out starting:bg-primary/30";
    }
    ""
}

fn line_number_of(line: &NumberedLine) -> u32 {
    let number = line.new_number.or(line.old_number);
    number.unwrap_or_default()
}

/// Whether the demonstration presses the plus of the line `key`.
fn is_plus_of(control: &str, key: &str) -> bool {
    control.strip_prefix("plus-") == Some(key)
}

fn line_of(lines: &[NumberedLine], key: &str, fallback: NumberedLine) -> NumberedLine {
    let found = lines.iter().find(|line| line.line.key == key);
    let Some(line) = found else {
        return fallback;
    };
    *line
}

fn latest_of<T>(rows: Vec<PresenceItem<&'static str, T>>, key: &str, fallback: T) -> T {
    let row = rows.into_iter().find(|row| row.key == key);
    let Some(row) = row else {
        return fallback;
    };
    row.item
}

fn field_items_of(state: &ReviewState, key: &str) -> Vec<String> {
    let is_open = state.open_line == Some(key);
    if !is_open {
        return Vec::new();
    }
    vec![state.draft.clone()]
}

fn thread_items_of(state: &ReviewState, key: &str) -> Vec<Thread> {
    let thread = thread_of(state, key);
    thread.into_iter().cloned().collect()
}

#[component]
fn DiffRow(
    line: Signal<NumberedLine>,
    can_comment: Signal<bool>,
    is_plus_pressed: Signal<bool>,
    on_open: Callback<()>,
) -> impl IntoView {
    let first = line.get_untracked();
    let kind = first.line.kind;
    let is_fresh = is_guard_key(first.line.key);
    let row_class = cn(&[ROW, line_tint_of(kind), fresh_class_of(is_fresh)]);
    let label = move || {
        let number = line.with(line_number_of);
        format!("Comment on line {number}")
    };
    let plus_class = move || cn(&[PLUS, plus_class_of(is_plus_pressed.get())]);
    let old_number = move || line.with(|line| line.old_number);
    let new_number = move || line.with(|line| line.new_number);

    view! {
        <div class=row_class>
            <span class="flex h-6 w-7 shrink-0 items-center justify-center">
                <Show when=move || can_comment.get()>
                    <button
                        type="button"
                        aria-label=label
                        on:click=move |_| on_open.run(())
                        class=plus_class
                    >
                        <PlusIcon class="size-3.5" />
                    </button>
                </Show>
            </span>
            <span class="text-muted-foreground/70 hidden w-8 shrink-0 text-end tabular-nums select-none @md:block">
                {old_number}
            </span>
            <span class="text-muted-foreground/70 w-8 shrink-0 text-end tabular-nums select-none">
                {new_number}
            </span>
            <span aria-hidden="true" class="text-muted-foreground w-6 shrink-0 text-center select-none">
                {sign_of(kind)}
            </span>
            <span class="sr-only">{line_word_of(kind)}</span>
            <code class="min-w-0 flex-1 pe-3 break-all whitespace-pre-wrap">
                {text_of(first.line.text)}
            </code>
        </div>
    }
}

#[component]
fn CommentField(
    draft: Signal<String>,
    should_focus: Signal<bool>,
    is_post_pressed: Signal<bool>,
    on_change: Callback<String>,
    on_post: Callback<()>,
    on_cancel: Callback<()>,
) -> impl IntoView {
    let can_post = Signal::derive(move || draft.with(|draft| !draft.trim().is_empty()));
    let cannot_post = Signal::derive(move || !can_post.get());
    let post_class = Signal::derive(move || pressed_solid_of(is_post_pressed.get()).to_string());
    let field = NodeRef::<Textarea>::new();
    // The field takes the focus as it opens, once a person took over.
    Effect::new(move |_| {
        let Some(element) = field.get() else {
            return;
        };
        if !should_focus.get_untracked() {
            return;
        }
        let _ = element.focus();
    });
    let handle_keys = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            on_cancel.run(());
            return;
        }
        let has_modifier = event.meta_key() || event.ctrl_key();
        let is_enter = key == "Enter";
        let is_post_key = is_enter && has_modifier;
        let should_post = is_post_key && can_post.get_untracked();
        if should_post {
            on_post.run(());
        }
    };

    view! {
        <div class="bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2 font-sans shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]">
            <textarea
                node_ref=field
                prop:value=move || draft.get()
                rows="2"
                aria-label="Comment on this line"
                placeholder="Leave a comment for Coder"
                on:input=move |event| on_change.run(event_target_value(&event))
                on:keydown=handle_keys
                class="placeholder:text-muted-foreground/75 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]"
            />
            <div class="flex items-center justify-end gap-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_| on_cancel.run(())
                >
                    "Cancel"
                </Button>
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    disabled=cannot_post
                    on_click=move |_| on_post.run(())
                    class=post_class
                >
                    "Post comment"
                </Button>
            </div>
        </div>
    }
}

/// A layer under a line, folding in and out as a row of the list does.
#[component]
fn LineLayer(presence: PresenceRow, children: Children) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_presence_of(should_reduce_motion.get()));
    let presence = use_row_presence(presence, motion);

    view! {
        <div class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="p-2 @md:ps-9">{children()}</div>
        </div>
    }
}

/// A line of the diff with what opens under it: the comment field, then
/// its conversation.
#[component]
fn LineItem(
    line: Signal<NumberedLine>,
    state: Signal<ReviewState>,
    pressed: Signal<Option<&'static str>>,
    should_focus: Signal<bool>,
    act: Callback<ReviewAction>,
    on_post: Callback<()>,
    on_apply: Callback<&'static str>,
) -> impl IntoView {
    let key = line.with_untracked(|line| line.line.key);
    let fields = Memo::new(move |_| state.with(|state| field_items_of(state, key)));
    let threads = Memo::new(move |_| state.with(|state| thread_items_of(state, key)));
    let can_comment = Signal::derive(move || threads.with(Vec::is_empty));
    let is_plus_pressed = Signal::derive(move || {
        let control = pressed.get();
        control.is_some_and(|control| is_plus_of(control, key))
    });
    let is_post_pressed = Signal::derive(move || pressed.get() == Some("post"));
    let field_list = use_presence_list(fields, |_: &String| FIELD_KEY, PresenceMode::Sync);
    let thread_list = use_presence_list(
        threads,
        |thread: &Thread| thread.line_key,
        PresenceMode::Sync,
    );
    let open = Callback::new(move |_: ()| act.run(ReviewAction::Opened(key)));
    let change = Callback::new(move |text: String| act.run(ReviewAction::Typed(text)));
    let cancel = Callback::new(move |_: ()| act.run(ReviewAction::Closed));
    let resolve =
        Callback::new(move |line_key: &'static str| act.run(ReviewAction::Resolved(line_key)));
    let toggle_fold =
        Callback::new(move |line_key: &'static str| act.run(ReviewAction::Folded(line_key)));
    let field_row = move |row: PresenceItem<&'static str, String>| {
        let first = row.item;
        let draft = Signal::derive(move || latest_of(field_list.rows(), FIELD_KEY, first.clone()));
        view! {
            <LineLayer presence=row.presence>
                <CommentField
                    draft=draft
                    should_focus=should_focus
                    is_post_pressed=is_post_pressed
                    on_change=change
                    on_post=on_post
                    on_cancel=cancel
                />
            </LineLayer>
        }
    };
    let thread_row = move |row: PresenceItem<&'static str, Thread>| {
        let row_key = row.key;
        let first = row.item;
        let thread = Signal::derive(move || latest_of(thread_list.rows(), row_key, first.clone()));
        view! {
            <LineLayer presence=row.presence>
                <ReviewThread
                    thread=thread
                    pressed=pressed
                    on_apply=on_apply
                    on_resolve=resolve
                    on_toggle_fold=toggle_fold
                />
            </LineLayer>
        }
    };

    view! {
        <li>
            <DiffRow
                line=line
                can_comment=can_comment
                is_plus_pressed=is_plus_pressed
                on_open=open
            />
            <For each=move || field_list.rows() key=|row| row.key children=field_row />
            <For each=move || thread_list.rows() key=|row| row.key children=thread_row />
        </li>
    }
}

/// A file diff where a comment on a line gets a reply with a suggested
/// change: Apply suggestion becomes Applied in a commit, the new lines light
/// up in the file and the thread folds once resolved.
#[component]
pub fn AgentReview02() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let timeouts = use_timeouts();
    let file_lines = Memo::new(move |_| {
        let has_guard = state.with(has_guard_of);
        file_lines_of(has_guard)
    });
    let lines = Memo::new(move |_| file_lines.with(|lines| numbered(lines)));
    let additions = Signal::derive(move || {
        let count = file_lines.with(|lines| count_of_kind(lines, LineKind::Added));
        count as f64
    });
    let deletions = Signal::derive(move || {
        let count = file_lines.with(|lines| count_of_kind(lines, LineKind::Removed));
        count as f64
    });
    let conversations = Signal::derive(move || {
        let count = state.with(open_count_of);
        conversations_of(count)
    });
    let message = Signal::derive(move || {
        let text = conversations.get();
        let message = spoken_unless(is_autoplaying.get(), &text);
        message.to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let should_focus = Signal::derive(move || !is_autoplaying.get());
    let post = Callback::new(move |_: ()| {
        let line_key = state.with_untracked(|state| state.open_line);
        act.run(ReviewAction::Posted);
        let Some(line_key) = line_key else {
            return;
        };
        let reply = move || act.run(ReviewAction::Replied(line_key));
        timeouts.schedule(reply, REPLY_MS);
    });
    let apply = Callback::new(move |line_key: &'static str| {
        act.run(ReviewAction::Applying(line_key));
        let finish = move || act.run(ReviewAction::Applied(line_key));
        timeouts.schedule(finish, APPLY_MS);
    });
    let line_item = move |first: NumberedLine| {
        let key = first.line.key;
        let line = Signal::derive(move || lines.with(|lines| line_of(lines, key, first)));
        view! {
            <LineItem
                line=line
                state=state
                pressed=pressed
                should_focus=should_focus
                act=act
                on_post=post
                on_apply=apply
            />
        }
    };
    let section_label = format!("Changes in {}", PULL_REQUEST.file);

    view! {
        <ClockGate is_active=session.is_in_view>
            <div
                node_ref=session.node_ref
                class="bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-8"
            >
                <div class="mx-auto flex max-w-3xl flex-col gap-4">
                    <header class="flex flex-wrap items-center gap-x-3 gap-y-2">
                        <BrandTile brand=BrandSlug::GitHub size=BrandTileSize::Lg title="GitHub" />
                        <div class="flex min-w-40 flex-1 flex-col leading-tight">
                            <h1 class="text-sm font-medium">{PULL_REQUEST.title}</h1>
                            <span class="text-muted-foreground text-xs">
                                {move || conversations.get()}
                            </span>
                        </div>
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay the review"
                        />
                    </header>

                    <section
                        aria-label=section_label
                        class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
                    >
                        <div class="flex h-10 items-center gap-2 px-3">
                            <FileIcon class="text-muted-foreground size-4 shrink-0" />
                            <span class="min-w-0 flex-1 truncate font-mono text-xs">
                                {PULL_REQUEST.file}
                            </span>
                            <span class="flex items-center gap-2 text-xs font-medium">
                                <MotionNumber
                                    value=additions
                                    prefix="+"
                                    class="text-success-foreground"
                                />
                                <MotionNumber
                                    value=deletions
                                    prefix="-"
                                    class="text-destructive-ink"
                                />
                            </span>
                        </div>
                        <ol class="pb-2">
                            <For
                                each=move || lines.get()
                                key=|line| line.line.key
                                children=line_item
                            />
                        </ol>
                    </section>
                </div>
                <LiveRegion message=message />
            </div>
        </ClockGate>
    }
    .into_any()
}
