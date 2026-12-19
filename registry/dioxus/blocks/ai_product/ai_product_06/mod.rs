pub mod app_tile;
pub mod data;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::PlugIcon;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;

use self::app_tile::{Anchor, AppTile};
use self::data::{APPS, AppId, DEMO_CONNECT, RESTING_ID, SECTION, app_of};

const LOOP_AFTER_MS: f64 = 2800.0;

/// Where the scripts take the piece's autoplay mark.
const MARK_SLOT: &str = "__MARK__";

/// Where the focus script takes the id of the tile to focus.
const TILE_SLOT: &str = "__TILE__";

/// Whether the focus that just left the row went to an element outside it,
/// read once the next element has it. A Dioxus focus event carries no
/// related target. A click on a button that takes no focus (Safari) leaves
/// the focus on the page itself: the card stays for it.
const READ_FOCUS_LEFT: &str = r#"
await new Promise((resolve) => setTimeout(resolve));
const next = document.activeElement;
if (!next || next === document.body) {
  return false;
}
const row = document.querySelector(`[data-ndekoui-autoplay="__MARK__"] ul`);
const isStillInside = Boolean(row?.contains(next));
return !isStillInside;
"#;

/// Moves the focus to a tile of the row.
const FOCUS_TILE: &str = r#"
const tile = document.querySelector(`[data-ndekoui-autoplay="__MARK__"] [data-app-tile="__TILE__"]`);
tile?.focus();
"#;

/// What the demonstration, the pointer and the keys change.
#[derive(Clone, Copy)]
struct ShelfState {
    active_id: Signal<Option<AppId>>,
    connected: Signal<Vec<AppId>>,
    message: Signal<String>,
}

fn anchor_of(index: usize) -> Anchor {
    let last_index = APPS.len() - 1;
    if index <= 1 {
        return Anchor::Start;
    }
    if index >= last_index - 1 {
        return Anchor::End;
    }
    Anchor::Center
}

/// Under reduced motion nothing walks, so the shelf rests with one card
/// open.
fn shown_id_of(active_id: Option<AppId>, should_reduce_motion: bool) -> Option<AppId> {
    let is_idle = active_id.is_none();
    if is_idle && should_reduce_motion {
        return Some(RESTING_ID);
    }
    active_id
}

fn tab_stop_id_of(shown_id: Option<AppId>) -> AppId {
    let Some(shown_id) = shown_id else {
        return APPS[0].id;
    };
    shown_id
}

fn target_index_of(key: &Key, index: usize) -> Option<usize> {
    let last_index = APPS.len() - 1;
    match key {
        Key::ArrowRight => {
            let after = index + 1;
            Some(after.min(last_index))
        }
        Key::ArrowLeft => {
            let before = index.saturating_sub(1);
            Some(before)
        }
        Key::Home => Some(0),
        Key::End => Some(last_index),
        _ => None,
    }
}

fn is_dimmed_of(shown_id: Option<AppId>, app_id: AppId) -> bool {
    let has_active = shown_id.is_some();
    let is_other = shown_id != Some(app_id);
    has_active && is_other
}

fn show(state: ShelfState, id: Option<AppId>) {
    let mut active_id = state.active_id;
    active_id.set(id);
}

fn walk_to(state: ShelfState, index: usize) {
    let app = APPS[index];
    show(state, Some(app.id));
}

/// Connects an app and keeps its card open; an app already connected only
/// opens.
fn connect(state: ShelfState, id: AppId) {
    let app = app_of(id);
    let is_connected = state.connected.peek().contains(&id);
    show(state, Some(id));
    if is_connected {
        return;
    }
    let mut connected = state.connected;
    connected.write().push(id);
    let mut message = state.message;
    let said = format!("{} connected", app.name);
    message.set(said);
}

fn reset_demonstration(state: ShelfState) {
    show(state, None);
    let mut connected = state.connected;
    connected.set(Vec::new());
    let mut message = state.message;
    message.set(String::new());
}

/// Closes the card once the focus has left the row.
fn track_focus_leaving(mark: Option<String>, state: ShelfState) {
    let Some(mark) = mark else {
        return;
    };
    let source = READ_FOCUS_LEFT.replace(MARK_SLOT, &mark);
    spawn(async move {
        let script = document::eval(&source);
        let answer = script.join::<bool>().await;
        let has_left = answer.unwrap_or(false);
        if has_left {
            show(state, None);
        }
    });
}

fn focus_tile(mark: Option<String>, id: AppId) {
    let Some(mark) = mark else {
        return;
    };
    let with_mark = FOCUS_TILE.replace(MARK_SLOT, &mark);
    let source = with_mark.replace(TILE_SLOT, id.key());
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&source);
}

/// A shelf of the apps an agent can use: pointing at an app, focusing it or
/// pressing it lifts its tile and opens a card that says what the agent
/// does with it, with a button that connects it; arrow keys walk the
/// shelf.
#[component]
pub fn AiProduct06() -> Element {
    let state = ShelfState {
        active_id: use_signal(|| None),
        connected: use_signal(Vec::new),
        message: use_signal(String::new),
    };
    let mut is_pointer_inside = use_signal(|| false);
    let (pressed, press) = use_press::<AppId>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let steps = vec![
        AutoplayStep::new(900.0, move || walk_to(state, 0)),
        AutoplayStep::new(1800.0, move || walk_to(state, 1)),
        AutoplayStep::new(1800.0, move || walk_to(state, 2)),
        AutoplayStep::new(1200.0, move || press.call(DEMO_CONNECT)),
        AutoplayStep::new(PRESS_LEAD_MS as f64, move || connect(state, DEMO_CONNECT)),
        AutoplayStep::new(1800.0, move || walk_to(state, 3)),
        AutoplayStep::new(1800.0, move || walk_to(state, 4)),
    ];
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(move || reset_demonstration(state))
        .enabled(!is_pointer_inside());
    let autoplay = use_autoplay(steps, options);
    let active_id = (state.active_id)();
    let shown_id = shown_id_of(active_id, should_reduce_motion());
    let tab_stop_id = tab_stop_id_of(shown_id);
    let message = state.message.read().clone();
    let spoken = spoken_unless(autoplay.is_autoplaying(), &message);
    let connected = state.connected.read().clone();
    let connected_count = connected.len() as f64;
    let pressed_now = pressed();
    let enter_row = move |event: PointerEvent| {
        let is_mouse = event.data().pointer_type() == "mouse";
        if is_mouse {
            is_pointer_inside.set(true);
        }
    };
    let leave_row = move |event: PointerEvent| {
        let is_mouse = event.data().pointer_type() == "mouse";
        if !is_mouse {
            return;
        }
        is_pointer_inside.set(false);
        show(state, None);
    };
    let close_on_escape = move |event: KeyboardEvent| {
        let is_escape = event.key() == Key::Escape;
        if is_escape {
            show(state, None);
        }
    };
    let walk = move |(id, event): (AppId, KeyboardEvent)| {
        let key = event.key();
        let Some(index) = APPS.iter().position(|app| app.id == id) else {
            return;
        };
        let Some(next_index) = target_index_of(&key, index) else {
            return;
        };
        event.prevent_default();
        let next = APPS[next_index];
        focus_tile(autoplay.mark(), next.id);
    };
    rsx! {
        section {
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            class: "@container",
            div { class: "mx-auto flex max-w-3xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24",
                header { class: "flex flex-wrap items-end justify-between gap-x-6 gap-y-3",
                    div { class: "flex max-w-xl flex-col gap-3",
                        p { class: "text-primary-ink flex items-center gap-1.5 text-[13px] font-medium",
                            PlugIcon { class: "size-4" }
                            "{SECTION.label}"
                        }
                        h2 { class: "text-2xl font-semibold text-balance @2xl:text-3xl",
                            "{SECTION.title}"
                        }
                        p { class: "text-muted-foreground text-base text-pretty",
                            "{SECTION.lead}"
                        }
                    }
                    p { class: "text-muted-foreground flex items-baseline gap-1 text-[13px]",
                        MotionNumber { value: connected_count, class: "text-foreground" }
                        "of {APPS.len()} connected"
                    }
                }
                ul {
                    aria_label: "Apps",
                    onkeydown: close_on_escape,
                    onfocusout: move |_| track_focus_leaving(autoplay.mark(), state),
                    onpointerenter: enter_row,
                    onpointerleave: leave_row,
                    class: "flex justify-center gap-2 pb-44 @lg:gap-5 @2xl:gap-6",
                    for (index, app) in APPS.into_iter().enumerate() {
                        AppTile {
                            key: "{app.id.key()}",
                            app,
                            anchor: anchor_of(index),
                            is_active: shown_id == Some(app.id),
                            is_dimmed: is_dimmed_of(shown_id, app.id),
                            is_connected: connected.contains(&app.id),
                            is_tab_stop: tab_stop_id == app.id,
                            is_pressed: pressed_now == Some(app.id),
                            on_activate: move |id: AppId| show(state, Some(id)),
                            on_connect: move |id: AppId| connect(state, id),
                            on_walk: walk,
                        }
                    }
                }
            }
            LiveRegion { message: spoken }
        }
    }
}
