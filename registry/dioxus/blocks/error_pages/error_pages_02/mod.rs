pub mod data;
pub mod server_stack;
pub mod session;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_dioxus::icons::{ArrowRightIcon, ArrowUpRightIcon, CheckIcon, CopyIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{cn, use_prefers_reduced_motion};

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of, spoken_unless};
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::lib::recipes::FOCUS_RING;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_duration::ClockGate;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};
use crate::components::ui::replay_button::ReplayButton;

use self::data::{ERROR_ID, INCIDENT, SITE};
use self::server_stack::ServerStack;
use self::session::{
    LOOP_AFTER_MS, LoadStatus, RETRY_MS, ServerAction, ServerState, initial, reducer, resting,
    script,
};

const COPIED_FOR_MS: u64 = 1600;

const HOME_LINK: &str = "flex items-center gap-2 rounded-md text-sm font-semibold";

const LEAD: &str = "text-muted-foreground text-sm text-pretty";

const STATUS_LINK: &str = "text-primary-ink inline-flex shrink-0 items-center gap-1 rounded-sm text-xs font-medium underline-offset-4 hover:underline";

const SUPPORT_LINK: &str =
    "text-primary-ink rounded-sm font-medium underline-offset-4 hover:underline";

const PANEL: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-1 rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Where the scripts below take the block's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Answers whether the retry button of the block holds the focus. A script reads the focus,
/// since Dioxus desktop and mobile run Rust outside the webview.
const RETRY_HAS_FOCUS: &str = r#"
const retryButton = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] [data-retry]`);
dioxus.send(retryButton != null && retryButton === document.activeElement);
"#;

/// Moves the focus to Continue on the next frame, once it has replaced the retry button.
const FOCUS_CONTINUE: &str = r#"
requestAnimationFrame(() => {
  document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] [data-continue]`)?.focus();
});
"#;

/// `NUDGE`: shakes the row of the retry button once, as motion's `x` keyframes over 0.32
/// seconds.
const NUDGE: &str = r#"
const retryButton = document.querySelector(`[data-ndekoui-autoplay="${__MARK__}"] [data-retry]`);
const row = retryButton?.parentElement?.parentElement;
const frames = [
  { transform: "translateX(0px)", easing: "ease-in-out" },
  { transform: "translateX(-4px)", easing: "ease-in-out" },
  { transform: "translateX(4px)", easing: "ease-in-out" },
  { transform: "translateX(-2px)", easing: "ease-in-out" },
  { transform: "translateX(0px)" },
];
row?.animate(frames, { duration: 320 });
"#;

/// The buttons of the page, each in its own place of the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Retry,
    Dashboard,
    Continue,
}

const fn retry_state_of(status: LoadStatus) -> MorphState {
    match status {
        LoadStatus::Error => MorphState::Idle,
        LoadStatus::Retrying => MorphState::Busy,
        LoadStatus::Recovered => MorphState::Done,
    }
}

fn retry_labels() -> MorphLabels {
    MorphLabels::new("Try again", "Retrying", "Loaded")
}

fn title_of(state: &ServerState) -> &'static str {
    if state.status == LoadStatus::Recovered {
        return "Back on track";
    }
    if state.failures > 0 {
        return "Still not working";
    }
    "Something went wrong"
}

fn lead_of(state: &ServerState) -> &'static str {
    if state.status == LoadStatus::Recovered {
        return "The page loaded this time. Nothing you entered was lost.";
    }
    if state.failures > 0 {
        return "We tried again and got the same error. Our team has the details, and the ID below helps support find them.";
    }
    "Your invoices are safe. We could not load this page, and our team has been told."
}

fn code_line_of(state: &ServerState) -> String {
    if state.status == LoadStatus::Recovered {
        return "Loaded".to_string();
    }
    let tries = state.attempts + 1;
    if tries == 1 {
        return "Error 500".to_string();
    }
    format!("Error 500 · tried {tries} times")
}

/// `@starting-style` also plays when the page loads, so the lead fades in only once it replaced another.
fn lead_entrance_of(has_changed: bool) -> &'static str {
    if has_changed {
        return "transition-opacity duration-200 starting:opacity-0";
    }
    ""
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy the error ID"
}

fn actions_of(is_recovered: bool) -> Vec<Action> {
    if is_recovered {
        return vec![Action::Continue];
    }
    vec![Action::Retry, Action::Dashboard]
}

/// Whether the value has changed once since the first render.
fn use_has_changed(value: &'static str) -> bool {
    let first_value = use_hook(|| value);
    let mut has_changed = use_hook(|| CopyValue::new(false));
    let is_other = value != first_value;
    if is_other {
        has_changed.set(true);
    }
    has_changed.cloned()
}

/// Runs `script` with the block's autoplay mark in it.
fn run_in_block(script: &str, mark: &str) -> Eval {
    let mark = format!("{mark:?}");
    let source = script.replace(MARK_SLOT, &mark);
    document::eval(&source)
}

/// The row of the button a person pressed shakes its head once when a retry fails.
fn use_nudge_on_failure(failures: i32, mark: Option<String>) {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut seen_failures = use_hook(|| CopyValue::new(failures));
    // Effects run once the page has the render, and never on the server.
    let nudge = use_reactive((&failures, &mark), move |(count, mark)| {
        let is_still = should_reduce_motion();
        let seen = seen_failures.cloned();
        seen_failures.set(count);
        let is_new_failure = count > seen;
        if !is_new_failure || is_still {
            return;
        }
        let Some(mark) = mark else {
            return;
        };
        let _ = run_in_block(NUDGE, &mark);
    });
    use_effect(nudge);
}

async fn has_retry_focus(mark: Option<String>) -> bool {
    let Some(mark) = mark else {
        return false;
    };
    let mut script = run_in_block(RETRY_HAS_FOCUS, &mark);
    let answer = script.recv::<bool>().await;
    answer.unwrap_or_default()
}

/// The server's answer to retry `attempt`: when the page comes back, the button that held the
/// focus leaves, so the focus goes to Continue.
async fn answer_retry(session: Session<ServerState, ServerAction>, attempt: i32) {
    let had_focus = has_retry_focus(session.mark()).await;
    session.act(ServerAction::Answered { attempt });
    if !had_focus {
        return;
    }
    let Some(mark) = session.mark() else {
        return;
    };
    let _ = run_in_block(FOCUS_CONTINUE, &mark);
}

#[component]
fn CopyIdButton(is_copied: bool, is_pressed: bool, on_copy: EventHandler<()>) -> Element {
    let glyph_key = is_copied.to_string();
    let pressed_look = pressed_quiet_of(is_pressed);
    let class = cn(&["text-muted-foreground", pressed_look]);
    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: copy_label_of(is_copied),
            onclick: move |_| on_copy.call(()),
            class,
            Swap { swap_key: glyph_key,
                if is_copied {
                    CheckIcon { class: "size-3.5" }
                }
                if !is_copied {
                    CopyIcon { class: "size-3.5" }
                }
            }
        }
    }
}

fn action_view_of(
    action: Action,
    status: LoadStatus,
    is_retry_pressed: bool,
    on_retry: EventHandler<()>,
) -> Element {
    match action {
        Action::Retry => rsx! {
            MorphButton {
                r#type: "button",
                size: ButtonSize::Lg,
                "data-retry": "true",
                state: retry_state_of(status),
                labels: retry_labels(),
                onclick: move |_| on_retry.call(()),
                class: pressed_solid_of(is_retry_pressed),
            }
        },
        Action::Dashboard => rsx! {
            Button {
                size: ButtonSize::Lg,
                variant: ButtonVariant::Outline,
                href: SITE.home_href,
                "Go to dashboard"
            }
        },
        Action::Continue => rsx! {
            Button {
                size: ButtonSize::Lg,
                href: SITE.continue_href,
                "data-continue": "true",
                "Continue to invoices"
                ArrowRightIcon {}
            }
        },
    }
}

/// One button of the row, rising in and out of its place.
#[component]
fn ActionSlot(
    action: Action,
    presence: PresenceRow,
    motion: PresenceMotion,
    status: LoadStatus,
    is_retry_pressed: bool,
    on_retry: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let content = action_view_of(action, status, is_retry_pressed, on_retry);
    rsx! {
        span {
            class: "inline-flex",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            {content}
        }
    }
}

/// A 500 with Try again, the status of the service and an error ID that copies with a check:
/// Try again morphs into Retrying while the lights of the failing server run, falls back with a
/// nudge the first time and turns them green on the second.
#[component]
pub fn ErrorPages02() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let should_reduce_motion = use_prefers_reduced_motion();
    let kept = use_kept_height();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let is_retrying = use_memo(move || session.state().status == LoadStatus::Retrying);
    let attempts = use_memo(move || session.state().attempts);
    let is_copied = use_memo(move || session.state().is_copied);
    use_nudge_on_failure(state.failures, session.mark());
    let title = title_of(&state);
    let lead = lead_of(&state);
    let has_title_changed = use_has_changed(title);
    let is_recovered = state.status == LoadStatus::Recovered;
    let message = spoken_unless(is_autoplaying, &state.spoken).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let presence = rise_presence_of(should_reduce_motion());
    // The server answers a retry on its own, whoever pressed.
    use_cleanup_effect(move || {
        if !is_retrying() {
            return;
        }
        let attempt = attempts();
        let answer = move || {
            spawn(answer_retry(session, attempt));
        };
        let timer = start_timeout(answer, RETRY_MS);
        on_cleanup(move || timer.clear());
    });
    use_cleanup_effect(move || {
        if !is_copied() {
            return;
        }
        let timer = start_timeout(move || session.act(ServerAction::CopyReset), COPIED_FOR_MS);
        on_cleanup(move || timer.clear());
    });
    let copy_id = move |_| {
        spawn(async move {
            let has_written = write_text(ERROR_ID.to_string()).await;
            if !has_written {
                return;
            }
            session.act(ServerAction::Copied);
        });
    };
    let actions = actions_of(is_recovered);
    let slots = use_presence_list(&actions, |action: &Action| *action, PresenceMode::PopLayout);
    let rows = slots.rows();
    let code_line = code_line_of(&state);
    let lead_entrance = lead_entrance_of(has_title_changed);
    let lead_class = cn(&[LEAD, lead_entrance]);
    let is_retry_pressed = pressed == Some("retry");
    let is_copy_pressed = pressed == Some("copy");
    let home_class = cn(&[HOME_LINK, FOCUS_RING]);
    let status_class = cn(&[STATUS_LINK, FOCUS_RING]);
    let support_class = cn(&[SUPPORT_LINK, FOCUS_RING]);
    rsx! {
        ClockGate { is_active: session.is_in_view(),
            div {
                "data-ndekoui-autoplay": session.mark(),
                "data-ndekoui-kept-height": kept.mark(),
                onmounted: move |event| {
                    session.on_mounted(event.clone());
                    kept.on_mounted(event);
                },
                class: "bg-background text-foreground @container flex min-h-dvh w-full flex-col",
                header { class: "flex min-h-16 items-center gap-3 px-4 @2xl:px-8",
                    a { href: SITE.home_href, class: home_class,
                        CompanyMark { seed: SITE.name, size: CompanyMarkSize::Lg }
                        "{SITE.name}"
                    }
                    span { class: "flex-1" }
                    ReplayButton {
                        is_shown: can_replay,
                        on_replay: move |_| session.restart(),
                        label: "Replay",
                    }
                }
                main { class: "flex flex-1 flex-col items-center px-4 pt-6 pb-16 @2xl:pt-12",
                    div { class: "flex w-full max-w-md flex-col items-center gap-7",
                        ServerStack { status: state.status }
                        div { class: "flex flex-col items-center gap-3 text-center",
                            p { class: "text-muted-foreground text-xs tabular-nums",
                                "{code_line}"
                            }
                            h1 { class: "text-2xl font-semibold @sm:text-3xl",
                                WordRoll { text: "{title}" }
                            }
                            for shown_title in [title] {
                                p {
                                    key: "{shown_title}",
                                    class: lead_class.clone(),
                                    "{lead}"
                                }
                            }
                        }
                        div { class: "flex flex-wrap items-center justify-center gap-2",
                            for row in rows {
                                ActionSlot {
                                    key: "{row.key:?}",
                                    action: row.item,
                                    presence: row.presence,
                                    motion: presence,
                                    status: state.status,
                                    is_retry_pressed,
                                    on_retry: move |_| session.act(ServerAction::Retried),
                                }
                            }
                        }
                        Fold { open: !is_recovered, class: "w-full",
                            div { class: PANEL,
                                div { class: "flex items-center gap-3 rounded-lg px-2.5 py-2",
                                    span {
                                        aria_hidden: "true",
                                        class: "bg-warning size-2 shrink-0 rounded-full",
                                    }
                                    div { class: "flex min-w-0 flex-1 flex-col",
                                        p { class: "text-[13px] font-medium", "{INCIDENT.service}" }
                                        p { class: "text-muted-foreground truncate text-xs",
                                            "{INCIDENT.note}"
                                        }
                                    }
                                    a {
                                        href: SITE.status_href,
                                        target: "_blank",
                                        rel: "noreferrer",
                                        class: status_class,
                                        "Status page"
                                        ArrowUpRightIcon { class: "size-3.5" }
                                    }
                                }
                                div { class: "bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-2.5 py-2",
                                    div { class: "flex min-w-0 flex-1 flex-col",
                                        p { class: "text-muted-foreground text-xs",
                                            "Error ID"
                                        }
                                        p { class: "truncate font-mono text-[13px]",
                                            "{ERROR_ID}"
                                        }
                                    }
                                    CopyIdButton {
                                        is_copied: state.is_copied,
                                        is_pressed: is_copy_pressed,
                                        on_copy: copy_id,
                                    }
                                }
                                p { class: "text-muted-foreground px-2.5 pt-1.5 pb-1 text-xs text-pretty",
                                    "If it keeps happening, send this ID to "
                                    a {
                                        href: SITE.support_href,
                                        class: support_class,
                                        "{SITE.support_address}"
                                    }
                                    "."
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
