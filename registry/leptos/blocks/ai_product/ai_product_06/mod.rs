pub mod app_tile;
pub mod data;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, Node};
use ndekoui_leptos::icons::PlugIcon;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, spoken_unless, use_press};
use crate::components::ui::live_region::LiveRegion;

use self::app_tile::{Anchor, AppTile};
use self::data::{APPS, App, AppId, DEMO_CONNECT, RESTING_ID, SECTION, app_of};

const LOOP_AFTER_MS: f64 = 2800.0;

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

fn target_index_of(key: &str, index: usize) -> Option<usize> {
    let last_index = APPS.len() - 1;
    if key == "ArrowRight" {
        let after = index + 1;
        return Some(after.min(last_index));
    }
    if key == "ArrowLeft" {
        let before = index.saturating_sub(1);
        return Some(before);
    }
    if key == "Home" {
        return Some(0);
    }
    if key == "End" {
        return Some(last_index);
    }
    None
}

fn is_dimmed_of(shown_id: Option<AppId>, app_id: AppId) -> bool {
    let has_active = shown_id.is_some();
    let is_other = shown_id != Some(app_id);
    has_active && is_other
}

/// The tile the arrow keys reach from the one that holds focus, if any.
fn target_tile_of(event: &leptos::ev::KeyboardEvent) -> Option<AppId> {
    let target = event.target()?;
    let element = target.dyn_into::<Element>().ok()?;
    let current_id = element.get_attribute("data-app-tile")?;
    let index = APPS.iter().position(|app| app.id.key() == current_id)?;
    let key = event.key();
    let next_index = target_index_of(&key, index)?;
    let next = APPS[next_index];
    Some(next.id)
}

/// Whether focus leaves for an element outside the row. A click on a
/// button that takes no focus (Safari) leaves no next element: the card
/// stays for it.
fn is_focus_leaving(event: &leptos::ev::FocusEvent) -> bool {
    let Some(next) = event.related_target() else {
        return false;
    };
    let Ok(next) = next.dyn_into::<Node>() else {
        return false;
    };
    let Some(row) = event.current_target() else {
        return false;
    };
    let Ok(row) = row.dyn_into::<Node>() else {
        return false;
    };
    let is_still_inside = row.contains(Some(&next));
    !is_still_inside
}

/// A shelf of the apps an agent can use: pointing at an app, focusing it or
/// pressing it lifts its tile and opens a card that says what the agent
/// does with it, with a button that connects it; arrow keys walk the
/// shelf.
#[component]
pub fn AiProduct06() -> impl IntoView {
    let active_id = RwSignal::new(None::<AppId>);
    let connected = RwSignal::new(Vec::<AppId>::new());
    let message = RwSignal::new(String::new());
    let is_pointer_inside = RwSignal::new(false);
    let (pressed, press) = use_press::<AppId>();
    let should_reduce_motion = use_prefers_reduced_motion();
    let activate = Callback::new(move |id: AppId| active_id.set(Some(id)));
    let connect = Callback::new(move |id: AppId| {
        let app = app_of(id);
        let is_connected = connected.with_untracked(|list| list.contains(&id));
        active_id.set(Some(id));
        if is_connected {
            return;
        }
        connected.update(|list| list.push(id));
        let said = format!("{} connected", app.name);
        message.set(said);
    });
    let reset_demonstration = move || {
        active_id.set(None);
        connected.set(Vec::new());
        message.set(String::new());
    };
    let walk_to = move |index: usize| {
        let app = APPS[index];
        activate.run(app.id);
    };
    let steps = vec![
        AutoplayStep::new(900.0, move || walk_to(0)),
        AutoplayStep::new(1800.0, move || walk_to(1)),
        AutoplayStep::new(1800.0, move || walk_to(2)),
        AutoplayStep::new(1200.0, move || press.run(DEMO_CONNECT)),
        AutoplayStep::new(PRESS_LEAD_MS as f64, move || connect.run(DEMO_CONNECT)),
        AutoplayStep::new(1800.0, move || walk_to(3)),
        AutoplayStep::new(1800.0, move || walk_to(4)),
    ];
    let is_enabled = Signal::derive(move || !is_pointer_inside.get());
    let options = AutoplayOptions::new()
        .loop_after(LOOP_AFTER_MS)
        .on_reset(reset_demonstration)
        .enabled(is_enabled);
    let autoplay = use_autoplay::<leptos::html::Section>(steps, options);
    let section = autoplay.node_ref;
    let is_autoplaying = autoplay.is_autoplaying;
    let shown_id = Memo::new(move |_| {
        let active = active_id.get();
        shown_id_of(active, should_reduce_motion.get())
    });
    let tab_stop_id = Memo::new(move |_| tab_stop_id_of(shown_id.get()));
    let spoken = Signal::derive(move || {
        let is_demonstrating = is_autoplaying.get();
        let current = message.get();
        let said = spoken_unless(is_demonstrating, &current);
        said.to_string()
    });
    let connected_count = Signal::derive(move || {
        let count = connected.with(Vec::len);
        count as f64
    });
    let enter_row = move |event: leptos::ev::PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            is_pointer_inside.set(true);
        }
    };
    let leave_row = move |event: leptos::ev::PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if !is_mouse {
            return;
        }
        is_pointer_inside.set(false);
        active_id.set(None);
    };
    let leave_focus = move |event: leptos::ev::FocusEvent| {
        let is_leaving = is_focus_leaving(&event);
        if is_leaving {
            active_id.set(None);
        }
    };
    let move_focus = move |event: leptos::ev::KeyboardEvent| {
        let key = event.key();
        if key == "Escape" {
            active_id.set(None);
            return;
        }
        let Some(next_id) = target_tile_of(&event) else {
            return;
        };
        event.prevent_default();
        let Some(root) = section.get_untracked() else {
            return;
        };
        let selector = format!("[data-app-tile=\"{}\"]", next_id.key());
        let Ok(Some(tile)) = root.query_selector(&selector) else {
            return;
        };
        let Ok(tile) = tile.dyn_into::<HtmlElement>() else {
            return;
        };
        let _ = tile.focus();
    };
    let tile_of = move |(index, app): (usize, &App)| {
        let app = *app;
        let id = app.id;
        let is_active = Signal::derive(move || shown_id.get() == Some(id));
        let is_dimmed = Signal::derive(move || is_dimmed_of(shown_id.get(), id));
        let is_connected = Signal::derive(move || connected.with(|list| list.contains(&id)));
        let is_tab_stop = Signal::derive(move || tab_stop_id.get() == id);
        view! {
            <AppTile
                app=app
                anchor=anchor_of(index)
                is_active=is_active
                is_dimmed=is_dimmed
                is_connected=is_connected
                is_tab_stop=is_tab_stop
                pressed=pressed
                on_activate=activate
                on_connect=connect
            />
        }
    };
    let tiles = move || {
        let numbered = APPS.iter().enumerate();
        let tiles = numbered.map(tile_of);
        tiles.collect_view()
    };
    view! {
        <section node_ref=section class="@container">
            <div class="mx-auto flex max-w-3xl flex-col gap-10 px-4 py-16 @2xl:px-6 @2xl:py-24">
                <header class="flex flex-wrap items-end justify-between gap-x-6 gap-y-3">
                    <div class="flex max-w-xl flex-col gap-3">
                        <p class="text-primary-ink flex items-center gap-1.5 text-[13px] font-medium">
                            <PlugIcon class="size-4" />
                            {SECTION.label}
                        </p>
                        <h2 class="text-2xl font-semibold text-balance @2xl:text-3xl">
                            {SECTION.title}
                        </h2>
                        <p class="text-muted-foreground text-base text-pretty">{SECTION.lead}</p>
                    </div>
                    <p class="text-muted-foreground flex items-baseline gap-1 text-[13px]">
                        <MotionNumber value=connected_count class="text-foreground" />
                        "of "
                        {APPS.len()}
                        " connected"
                    </p>
                </header>
                <ul
                    aria-label="Apps"
                    on:keydown=move_focus
                    on:focusout=leave_focus
                    on:pointerenter=enter_row
                    on:pointerleave=leave_row
                    class="flex justify-center gap-2 pb-44 @lg:gap-5 @2xl:gap-6"
                >
                    {tiles}
                </ul>
            </div>
            <LiveRegion message=spoken />
        </section>
    }
}
