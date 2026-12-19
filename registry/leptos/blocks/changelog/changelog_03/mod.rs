pub mod data;
pub mod news_row;
pub mod session;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{HtmlElement, Node};
use ndekoui_leptos::icons::{ArrowRightIcon, BellIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Presence, PresenceMotion, Target, Transition, use_presence,
};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;

use self::data::{APP, NOTES, Note};
use self::news_row::NewsRow;
use self::session::{
    LOOP_AFTER_MS, NewsAction, NewsState, initial, reducer, resting, script, unread_count_of,
};

const PANEL: &str = "surface-raised absolute end-0 top-full z-10 mt-2 w-[min(22rem,calc(100cqw_-_2rem))] origin-top-right rounded-xl";

const PILL: &str = "bg-primary text-primary-foreground flex h-4 min-w-4 items-center justify-center rounded-full px-1 text-[11px] font-medium";

const CARD: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] relative mx-auto min-h-[30rem] max-w-3xl rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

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

/// The count the pill shows: the current one, or the last one while the pill leaves, as React
/// keeps a leaving child's last render.
fn kept_count_of(unread: usize, previous: Option<&usize>) -> usize {
    if unread > 0 {
        return unread;
    }
    let previous = previous.copied();
    previous.unwrap_or(unread)
}

fn is_note_pressed(pressed: Option<&str>, note_id: &str) -> bool {
    let pressed_id = pressed.and_then(|control| control.strip_prefix("note-"));
    pressed_id == Some(note_id)
}

fn is_inside_of(wrapper: NodeRef<Div>, event: &ev::PointerEvent) -> bool {
    let Some(wrapper) = wrapper.get_untracked() else {
        return false;
    };
    let target = event.target();
    let node = target.and_then(|target| target.dyn_into::<Node>().ok());
    let Some(node) = node else {
        return false;
    };
    wrapper.contains(Some(&node))
}

/// Gives the focus back to the trigger, the first element of the wrapper.
fn focus_trigger(wrapper: NodeRef<Div>) {
    let Some(wrapper) = wrapper.get_untracked() else {
        return;
    };
    let first = wrapper.first_element_child();
    let trigger = first.and_then(|first| first.dyn_into::<HtmlElement>().ok());
    if let Some(trigger) = trigger {
        let _ = trigger.focus();
    }
}

fn news_row_of(
    note: &'static Note,
    state: Signal<NewsState>,
    pressed: Signal<Option<&'static str>>,
    on_read: Callback<&'static str>,
) -> impl IntoView + use<> {
    let is_unread = Signal::derive(move || state.with(|state| !state.read_ids.contains(&note.id)));
    let is_pressed = Signal::derive(move || is_note_pressed(pressed.get(), note.id));
    view! { <NewsRow note=note is_unread=is_unread is_pressed=is_pressed on_read=on_read /> }
}

/// The open list of notes, scaling in from its corner: Mark all read, the notes, and the line
/// that says when all is read.
#[component]
fn NewsPanel(
    presence: Presence,
    panel_id: StoredValue<String>,
    state: Signal<NewsState>,
    has_unread: Memo<bool>,
    pressed: Signal<Option<&'static str>>,
    act: Callback<NewsAction>,
) -> impl IntoView {
    let has_none_unread = Signal::derive(move || !has_unread.get());
    let mark_all_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("mark-all");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&["text-primary-ink", pressed_look])
    });
    let on_read = Callback::new(move |id: &'static str| act.run(NewsAction::Read { id }));
    let rows = move || {
        let rows = NOTES
            .iter()
            .map(|note| news_row_of(note, state, pressed, on_read));
        rows.collect_view()
    };
    view! {
        <div
            id=panel_id.get_value()
            role="dialog"
            aria-label="What’s new"
            class=PANEL
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="flex items-center justify-between gap-2 px-3.5 pt-3 pb-1">
                <h3 class="text-sm font-medium">"What’s new"</h3>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    disabled=has_none_unread
                    on_click=move |_| act.run(NewsAction::AllRead)
                    class=mark_all_class
                >
                    "Mark all read"
                </Button>
            </div>
            <ul class="flex flex-col p-1.5">{rows}</ul>
            <div class="flex min-h-11 items-center justify-between gap-3 px-3.5 pb-3">
                <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                    <Show when=move || has_none_unread.get()>
                        <DrawnCheck
                            tone=DrawnCheckTone::Success
                            entrance=DrawnCheckEntrance::Draw
                        />
                        "You are up to date"
                    </Show>
                </p>
                <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm href=APP.all_notes_href>
                    "All release notes"
                    <ArrowRightIcon />
                </Button>
            </div>
        </div>
    }
}

/// A What’s new button in an app header: its pill counts the unread notes and rolls down as
/// they are read; its panel lists the notes, marks them all read and closes on Escape or a
/// press outside.
#[component]
pub fn Changelog03() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let should_reduce_motion = use_prefers_reduced_motion();
    let panel_id = StoredValue::new(use_id());
    let wrapper = NodeRef::<Div>::new();
    let is_open = Memo::new(move |_| state.with(|state| state.is_open));
    let unread = Memo::new(move |_| state.with(|state| unread_count_of(&state.read_ids)));
    let has_unread = Memo::new(move |_| unread.get() > 0);
    let shown_count = Memo::new(move |previous: Option<&usize>| {
        let current = unread.get();
        kept_count_of(current, previous)
    });
    let pill_value = Signal::derive(move || shown_count.get() as f64);
    let message = Signal::derive(move || {
        let line = spoken_line_of(unread.get());
        spoken_unless(is_autoplaying.get(), &line).to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        has_finished && !is_autoplaying.get()
    });
    let listens_outside = Memo::new(move |_| {
        let open = is_open.get();
        open && !is_autoplaying.get()
    });
    let panel_motion = Signal::derive(move || panel_motion_of(should_reduce_motion.get()));
    let panel = use_presence(is_open, panel_motion);
    let pill_motion = Signal::derive(move || pill_motion_of(should_reduce_motion.get()));
    let pill = use_presence(has_unread, pill_motion);

    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        if !listens_outside.get() {
            return;
        }
        let outside = window_event_listener(ev::pointerdown, move |event| {
            let is_inside = is_inside_of(wrapper, &event);
            if !is_inside {
                act.run(NewsAction::Closed);
            }
        });
        on_cleanup(move || outside.remove());
    });

    let toggle = move |_: ev::MouseEvent| {
        if is_open.get_untracked() {
            act.run(NewsAction::Closed);
            return;
        }
        act.run(NewsAction::Opened);
    };
    let close_on_escape = move |event: ev::KeyboardEvent| {
        let is_escape = event.key() == "Escape";
        let is_shown = is_open.get_untracked();
        let closes = is_escape && is_shown;
        if !closes {
            return;
        }
        event.prevent_default();
        act.run(NewsAction::Closed);
        focus_trigger(wrapper);
    };
    let is_expanded = move || is_open.get().to_string();
    let trigger_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("trigger");
        let pressed_look = pressed_quiet_of(is_pressed);
        cn(&[pressed_look])
    });

    view! {
        <div node_ref=session.node_ref class="@container px-4 py-10 @2xl:px-6 @2xl:py-16">
            <div class=CARD>
                <header class="flex h-14 items-center gap-2 px-4">
                    <CompanyMark seed=APP.name.to_string() size=CompanyMarkSize::Lg />
                    <span class="text-sm font-semibold">{APP.name}</span>
                    <div class="ms-auto flex items-center gap-2">
                        <ReplayButton
                            is_shown=can_replay
                            on_replay=session.restart
                            label="Replay"
                        />
                        <div node_ref=wrapper on:keydown=close_on_escape class="relative">
                            <Button
                                r#type="button"
                                variant=ButtonVariant::Outline
                                attr:aria-expanded=is_expanded
                                attr:aria-haspopup="dialog"
                                attr:aria-controls=panel_id.get_value()
                                on_click=toggle
                                class=trigger_class
                            >
                                <BellIcon />
                                "What’s new"
                                <Show when=move || pill.is_mounted()>
                                    <span
                                        class=PILL
                                        style=move || pill.style()
                                        node_ref=pill.node()
                                    >
                                        <MotionNumber value=pill_value />
                                        <span class="sr-only">" unread"</span>
                                    </span>
                                </Show>
                            </Button>
                            <Show when=move || panel.is_mounted()>
                                <NewsPanel
                                    presence=panel
                                    panel_id=panel_id
                                    state=state
                                    has_unread=has_unread
                                    pressed=pressed
                                    act=act
                                />
                            </Show>
                        </div>
                    </div>
                </header>
                <div class="px-4 pt-2">
                    <Badge variant=BadgeVariant::Secondary>{APP.badge}</Badge>
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
