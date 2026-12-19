pub mod data;
pub mod session;
pub mod thread;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{FileIcon, PlusIcon};
use ndekoui_dioxus::motion::{PresenceMode, PresenceRow, use_presence_list, use_row_presence};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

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

fn number_text_of(number: Option<u32>) -> Option<String> {
    let number = number?;
    Some(number.to_string())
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
    line: NumberedLine,
    can_comment: bool,
    is_plus_pressed: bool,
    on_open: EventHandler<()>,
) -> Element {
    let kind = line.line.kind;
    let is_fresh = is_guard_key(line.line.key);
    let row_class = cn(&[ROW, line_tint_of(kind), fresh_class_of(is_fresh)]);
    let number = line_number_of(&line);
    let plus_class = cn(&[PLUS, plus_class_of(is_plus_pressed)]);
    let old_number = number_text_of(line.old_number);
    let new_number = number_text_of(line.new_number);

    rsx! {
        div { class: row_class,
            span { class: "flex h-6 w-7 shrink-0 items-center justify-center",
                if can_comment {
                    button {
                        r#type: "button",
                        "aria-label": "Comment on line {number}",
                        onclick: move |_| on_open.call(()),
                        class: plus_class,
                        PlusIcon { class: "size-3.5" }
                    }
                }
            }
            span { class: "text-muted-foreground/70 hidden w-8 shrink-0 text-end tabular-nums select-none @md:block",
                {old_number}
            }
            span { class: "text-muted-foreground/70 w-8 shrink-0 text-end tabular-nums select-none",
                {new_number}
            }
            span {
                "aria-hidden": "true",
                class: "text-muted-foreground w-6 shrink-0 text-center select-none",
                {sign_of(kind)}
            }
            span { class: "sr-only", {line_word_of(kind)} }
            code { class: "min-w-0 flex-1 pe-3 break-all whitespace-pre-wrap",
                {text_of(line.line.text)}
            }
        }
    }
}

#[component]
fn CommentField(
    draft: String,
    should_focus: bool,
    is_post_pressed: bool,
    on_change: EventHandler<String>,
    on_post: EventHandler<()>,
    on_cancel: EventHandler<()>,
) -> Element {
    let can_post = !draft.trim().is_empty();
    let post_class = pressed_solid_of(is_post_pressed);
    // The field takes the focus as it opens, once a person took over.
    let focus_on_mount = move |event: MountedEvent| {
        if !should_focus {
            return;
        }
        spawn(async move {
            let _ = event.set_focus(true).await;
        });
    };
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if key == Key::Escape {
            on_cancel.call(());
            return;
        }
        let modifiers = event.modifiers();
        let has_modifier = modifiers.meta() || modifiers.ctrl();
        let is_enter = key == Key::Enter;
        let is_post_key = is_enter && has_modifier;
        let should_post = is_post_key && can_post;
        if should_post {
            on_post.call(());
        }
    };

    rsx! {
        div { class: "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] flex flex-col gap-2 rounded-lg p-2 font-sans shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]",
            textarea {
                value: "{draft}",
                rows: "2",
                "aria-label": "Comment on this line",
                placeholder: "Leave a comment for Coder",
                oninput: move |event| on_change.call(event.value()),
                onkeydown: handle_keys,
                onmounted: focus_on_mount,
                class: "placeholder:text-muted-foreground/75 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]",
            }
            div { class: "flex items-center justify-end gap-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    onclick: move |_| on_cancel.call(()),
                    "Cancel"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    disabled: !can_post,
                    onclick: move |_| on_post.call(()),
                    class: post_class,
                    "Post comment"
                }
            }
        }
    }
}

/// A layer under a line, folding in and out as a row of the list does.
#[component]
fn LineLayer(presence: PresenceRow, children: Element) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_presence_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);

    rsx! {
        div {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "p-2 @md:ps-9", {children} }
        }
    }
}

/// A line of the diff with what opens under it: the comment field, then
/// its conversation.
#[component]
fn LineItem(
    line: NumberedLine,
    state: ReviewState,
    pressed: Option<&'static str>,
    should_focus: bool,
    on_act: EventHandler<ReviewAction>,
    on_post: EventHandler<()>,
    on_apply: EventHandler<&'static str>,
) -> Element {
    let key = line.line.key;
    let fields = field_items_of(&state, key);
    let threads = thread_items_of(&state, key);
    let can_comment = threads.is_empty();
    let is_plus_pressed = pressed.is_some_and(|control| is_plus_of(control, key));
    let is_post_pressed = pressed == Some("post");
    let field_list = use_presence_list(&fields, |_: &String| FIELD_KEY, PresenceMode::Sync);
    let field_rows = field_list.rows();
    let thread_list = use_presence_list(
        &threads,
        |thread: &Thread| thread.line_key,
        PresenceMode::Sync,
    );
    let thread_rows = thread_list.rows();

    rsx! {
        li {
            DiffRow {
                line,
                can_comment,
                is_plus_pressed,
                on_open: move |_| on_act.call(ReviewAction::Opened(key)),
            }
            for row in field_rows {
                LineLayer { key: "{row.key}", presence: row.presence,
                    CommentField {
                        draft: row.item,
                        should_focus,
                        is_post_pressed,
                        on_change: move |text| on_act.call(ReviewAction::Typed(text)),
                        on_post,
                        on_cancel: move |_| on_act.call(ReviewAction::Closed),
                    }
                }
            }
            for row in thread_rows {
                LineLayer { key: "{row.key}", presence: row.presence,
                    ReviewThread {
                        thread: row.item,
                        pressed,
                        on_apply,
                        on_resolve: move |line_key| on_act.call(ReviewAction::Resolved(line_key)),
                        on_toggle_fold: move |line_key| on_act.call(ReviewAction::Folded(line_key)),
                    }
                }
            }
        }
    }
}

/// A file diff where a comment on a line gets a reply with a suggested
/// change: Apply suggestion becomes Applied in a commit, the new lines light
/// up in the file and the thread folds once resolved.
#[component]
pub fn AgentReview02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let timeouts = use_timeouts();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let has_guard = has_guard_of(&state);
    let file_lines = file_lines_of(has_guard);
    let lines = numbered(&file_lines);
    let additions = count_of_kind(&file_lines, LineKind::Added) as f64;
    let deletions = count_of_kind(&file_lines, LineKind::Removed) as f64;
    let open_count = open_count_of(&state);
    let conversations = conversations_of(open_count);
    let message = spoken_unless(is_autoplaying, &conversations).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let should_focus = !is_autoplaying;
    let open_line = state.open_line;
    let post = move |_: ()| {
        session.act(ReviewAction::Posted);
        let Some(line_key) = open_line else {
            return;
        };
        let reply = move || session.act(ReviewAction::Replied(line_key));
        timeouts.schedule(reply, REPLY_MS);
    };
    let apply = move |line_key: &'static str| {
        session.act(ReviewAction::Applying(line_key));
        let finish = move || session.act(ReviewAction::Applied(line_key));
        timeouts.schedule(finish, APPLY_MS);
    };
    let section_label = format!("Changes in {}", PULL_REQUEST.file);

    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                onmounted: move |event| session.on_mounted(event),
                class: "bg-background text-foreground @container min-h-dvh w-full p-3 @3xl:p-8",
                div { class: "mx-auto flex max-w-3xl flex-col gap-4",
                    header { class: "flex flex-wrap items-center gap-x-3 gap-y-2",
                        BrandTile {
                            brand: BrandSlug::GitHub,
                            size: BrandTileSize::Lg,
                            title: "GitHub",
                        }
                        div { class: "flex min-w-40 flex-1 flex-col leading-tight",
                            h1 { class: "text-sm font-medium", {PULL_REQUEST.title} }
                            span { class: "text-muted-foreground text-xs", "{conversations}" }
                        }
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay the review",
                        }
                    }

                    section {
                        "aria-label": section_label,
                        class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] overflow-hidden rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                        div { class: "flex h-10 items-center gap-2 px-3",
                            FileIcon { class: "text-muted-foreground size-4 shrink-0" }
                            span { class: "min-w-0 flex-1 truncate font-mono text-xs",
                                {PULL_REQUEST.file}
                            }
                            span { class: "flex items-center gap-2 text-xs font-medium",
                                MotionNumber {
                                    value: additions,
                                    prefix: "+",
                                    class: "text-success-foreground",
                                }
                                MotionNumber {
                                    value: deletions,
                                    prefix: "-",
                                    class: "text-destructive-ink",
                                }
                            }
                        }
                        ol { class: "pb-2",
                            for line in lines {
                                LineItem {
                                    key: "{line.line.key}",
                                    line,
                                    state: state.clone(),
                                    pressed,
                                    should_focus,
                                    on_act: move |action| session.act(action),
                                    on_post: post,
                                    on_apply: apply,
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
