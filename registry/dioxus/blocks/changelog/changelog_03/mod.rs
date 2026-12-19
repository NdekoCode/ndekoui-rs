pub mod data;
pub mod news_row;
pub mod session;

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowRightIcon, BellIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Presence, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{Session, SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{APP, NOTES};
use self::news_row::NewsRow;
use self::session::{
    LOOP_AFTER_MS, NewsAction, NewsState, initial, reducer, resting, script, unread_count_of,
};

const PANEL: &str = "surface-raised absolute end-0 top-full z-10 mt-2 w-[min(22rem,calc(100cqw_-_2rem))] origin-top-right rounded-xl";

const PILL: &str = "bg-primary text-primary-foreground flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[11px] font-medium";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative mx-auto min-h-[30rem] max-w-3xl rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Sends `true` at each press outside the wrapper of the trigger, until it receives anything
/// else. It takes the block's autoplay mark first, and listens with a script since Dioxus
/// desktop and mobile run Rust outside the webview.
const FOLLOW_OUTSIDE_PRESS: &str = r#"
const mark = await dioxus.recv();
const closeFromOutside = (event) => {
  const trigger = document.querySelector(`[data-ndekoui-autoplay="${mark}"] [aria-haspopup="dialog"]`);
  const wrapper = trigger?.parentElement;
  const target = event.target;
  const isInside = target instanceof Node && wrapper?.contains(target);
  if (!isInside) {
    dioxus.send(true);
  }
};
document.addEventListener("pointerdown", closeFromOutside);
await dioxus.recv();
document.removeEventListener("pointerdown", closeFromOutside);
"#;

/// Gives the focus back to the trigger of the block whose autoplay mark it receives.
const FOCUS_TRIGGER: &str = r#"
const mark = await dioxus.recv();
document.querySelector(`[data-ndekoui-autoplay="${mark}"] [aria-haspopup="dialog"]`)?.focus();
"#;

const PANEL_SHOWN: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    ..Target::NONE
};

const PANEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.95),
    ..Target::NONE
};

const PANEL_FADED: Target = Target {
    opacity: Some(0.0),
    scale: Some(1.0),
    ..Target::NONE
};

const PANEL_ARRIVE: Transition = Transition::tween(0.15, EASE_OUT_STRONG);

const PANEL_LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const PILL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    ..Target::NONE
};

const PILL_EASE: CubicBezier = CubicBezier::new(0.2, 0.0, 0.0, 1.0);

const PILL_TRANSITION: Transition = Transition::tween(0.15, PILL_EASE);

fn panel_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return PANEL_FADED;
    }
    PANEL_HIDDEN
}

fn pill_start_of(should_reduce_motion: bool) -> Target {
    if should_reduce_motion {
        return PANEL_FADED;
    }
    PILL_HIDDEN
}

/// The panel scales in from its corner and leaves faster than it came.
fn panel_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = panel_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: PANEL_SHOWN,
        exit: start,
        transition: PANEL_ARRIVE,
        delay: 0.0,
        exit_transition: PANEL_LEAVE,
        exit_delay: 0.0,
    }
}

fn pill_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let start = pill_start_of(should_reduce_motion);
    PresenceMotion {
        initial: start,
        animate: PANEL_SHOWN,
        exit: start,
        transition: PILL_TRANSITION,
        delay: 0.0,
        exit_transition: PILL_TRANSITION,
        exit_delay: 0.0,
    }
}

fn spoken_line_of(unread: usize) -> String {
    if unread == 0 {
        return "You are up to date".to_string();
    }
    if unread == 1 {
        return "1 note unread".to_string();
    }
    format!("{unread} notes unread")
}

fn is_note_pressed(pressed: Option<&str>, note_id: &str) -> bool {
    let pressed_id = pressed.and_then(|control| control.strip_prefix("note-"));
    pressed_id == Some(note_id)
}

/// The count the pill shows: the current one, or the last one while the pill leaves, as React
/// keeps a leaving child's last render.
fn use_kept_count(unread: usize) -> usize {
    let mut kept = use_hook(|| CopyValue::new(unread));
    if unread > 0 {
        kept.set(unread);
    }
    kept.cloned()
}

type NewsSession = Session<NewsState, NewsAction>;

/// Starts listening for presses outside the wrapper of the trigger.
fn follow_outside_press(mark: String, session: NewsSession) -> Eval {
    let running = document::eval(FOLLOW_OUTSIDE_PRESS);
    let _ = running.send(mark);
    spawn(close_on_outside_press(running, session));
    running
}

/// Closes the panel at each press outside the script sends.
async fn close_on_outside_press(mut script: Eval, session: NewsSession) {
    loop {
        let received = script.recv::<bool>().await;
        if received.is_err() {
            return;
        }
        session.act(NewsAction::Closed);
    }
}

/// Tells the script to stop listening.
fn stop_listening(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut current) = script.try_write() else {
        return;
    };
    let Some(running) = current.take() else {
        return;
    };
    let _ = running.send(true);
}

/// The open list of notes, scaling in from its corner: Mark all read, the notes, and the line
/// that says when all is read.
fn news_panel_of(
    presence: Presence,
    panel_id: String,
    read_ids: Vec<&'static str>,
    has_unread: bool,
    pressed: Option<&'static str>,
    session: NewsSession,
) -> Element {
    let is_mark_all_pressed = pressed == Some("mark-all");
    let pressed_look = pressed_quiet_of(is_mark_all_pressed);
    let mark_all_class = cn(&["text-primary-ink", pressed_look]);
    rsx! {
        div {
            id: "{panel_id}",
            role: "dialog",
            aria_label: "What’s new",
            class: PANEL,
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center justify-between gap-2 px-3.5 pt-3 pb-1",
                h3 { class: "text-sm font-medium", "What’s new" }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    disabled: !has_unread,
                    onclick: move |_| session.act(NewsAction::AllRead),
                    class: mark_all_class,
                    "Mark all read"
                }
            }
            ul { class: "flex flex-col p-1.5",
                for note in NOTES.iter() {
                    NewsRow {
                        key: "{note.id}",
                        note: *note,
                        is_unread: !read_ids.contains(&note.id),
                        is_pressed: is_note_pressed(pressed, note.id),
                        on_read: move |id: &'static str| session.act(NewsAction::Read { id }),
                    }
                }
            }
            div { class: "flex min-h-11 items-center justify-between gap-3 px-3.5 pb-3",
                p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                    if !has_unread {
                        DrawnCheck {
                            tone: DrawnCheckTone::Success,
                            entrance: DrawnCheckEntrance::Draw,
                        }
                        "You are up to date"
                    }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    href: APP.all_notes_href,
                    "All release notes"
                    ArrowRightIcon {}
                }
            }
        }
    }
}

/// A What’s new button in an app header: its pill counts the unread notes and rolls down as
/// they are read; its panel lists the notes, marks them all read and closes on Escape or a
/// press outside.
#[component]
pub fn Changelog03() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_id = use_id();
    let state = session.state();
    let is_autoplaying = session.is_autoplaying();
    let pressed = session.pressed();
    let mark = session.mark();
    let is_open = state.is_open;
    let unread = unread_count_of(&state.read_ids);
    let has_unread = unread > 0;
    let shown_count = use_kept_count(unread);
    let line = spoken_line_of(unread);
    let message = spoken_unless(is_autoplaying, &line).to_string();
    let can_replay = session.is_finished() && !is_autoplaying;
    let listens_outside = is_open && !is_autoplaying;
    let panel = use_presence(is_open, panel_motion_of(should_reduce_motion()));
    let pill = use_presence(has_unread, pill_motion_of(should_reduce_motion()));
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive((&listens_outside, &mark), move |(listens_outside, mark)| {
        stop_listening(script);
        if !listens_outside {
            return;
        }
        let Some(mark) = mark else {
            return;
        };
        let running = follow_outside_press(mark, session);
        script.set(Some(running));
    });
    use_effect(follow);
    use_drop(move || stop_listening(script));

    let toggle = move |_: MouseEvent| {
        if is_open {
            session.act(NewsAction::Closed);
            return;
        }
        session.act(NewsAction::Opened);
    };
    let focus_mark = mark.clone();
    let close_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        let closes = is_escape && is_open;
        if !closes {
            return;
        }
        event.prevent_default();
        session.act(NewsAction::Closed);
        let Some(mark) = focus_mark.clone() else {
            return;
        };
        let focus = document::eval(FOCUS_TRIGGER);
        let _ = focus.send(mark);
    };
    let is_trigger_pressed = pressed == Some("trigger");
    let pressed_look = pressed_quiet_of(is_trigger_pressed);
    let trigger_class = cn(&[pressed_look]);
    let pill_value = shown_count as f64;
    let read_ids = state.read_ids.clone();

    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            onmounted: move |event| session.on_mounted(event),
            class: "@container px-4 py-10 @2xl:px-6 @2xl:py-16",
            div { class: CARD,
                header { class: "flex h-14 items-center gap-2 px-4",
                    CompanyMark { seed: APP.name, size: CompanyMarkSize::Lg }
                    span { class: "text-sm font-semibold", "{APP.name}" }
                    div { class: "ms-auto flex items-center gap-2",
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                        div { onkeydown: close_on_escape, class: "relative",
                            Button {
                                r#type: "button",
                                variant: ButtonVariant::Outline,
                                aria_expanded: "{is_open}",
                                aria_haspopup: "dialog",
                                aria_controls: "{panel_id}",
                                onclick: toggle,
                                class: trigger_class,
                                BellIcon {}
                                "What’s new"
                                if pill.is_mounted() {
                                    span {
                                        class: PILL,
                                        style: pill.style(),
                                        "data-ndekoui-presence": pill.mark(),
                                        onmounted: move |event| pill.on_mounted(event),
                                        MotionNumber { value: pill_value }
                                        span { class: "sr-only", " unread" }
                                    }
                                }
                            }
                            if panel.is_mounted() {
                                {news_panel_of(panel, panel_id.clone(), read_ids, has_unread, pressed, session)}
                            }
                        }
                    }
                }
                div { class: "px-4 pt-2",
                    Badge { variant: BadgeVariant::Secondary, "{APP.badge}" }
                }
            }
            LiveRegion { message }
        }
    }
}
