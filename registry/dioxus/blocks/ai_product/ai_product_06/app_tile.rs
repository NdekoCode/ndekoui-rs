use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::drawn_check::{DrawnCheck, DrawnCheckEntrance, DrawnCheckTone};

use super::data::{App, AppId};

/// Where a tile's card hangs from.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Anchor {
    Start,
    Center,
    End,
}

const TILE: &str = "focus-visible:ring-ring focus-visible:ring-offset-background relative flex size-12 cursor-pointer items-center justify-center rounded-2xl transition-[background-color,opacity,translate] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-2 @xs:size-14 @md:size-20";

const CARD: &str =
    "surface-raised absolute top-full z-10 mt-2 flex w-60 flex-col gap-3 rounded-xl p-3 @md:w-64";

const LIFT: Transition = Transition::tween(0.22, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.1, EASE_OUT_STRONG);

const FADE_LIFT: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: LIFT,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const RISE_LIFT: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.94),
        y: Some(-12.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.96),
        y: Some(-6.0),
        ..Target::NONE
    },
    transition: LIFT,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

/// The cards of the outer tiles hang from the edge of the row, so none
/// leaves the block.
fn anchor_class_of(anchor: Anchor) -> &'static str {
    match anchor {
        Anchor::Start => "start-0 origin-top-left",
        Anchor::Center => "left-1/2 -translate-x-1/2 origin-top",
        Anchor::End => "end-0 origin-top-right",
    }
}

fn lift_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_LIFT;
    }
    RISE_LIFT
}

fn tone_of(is_active: bool, is_dimmed: bool) -> &'static str {
    if is_active {
        return "bg-foreground/[0.09] -translate-y-0.5";
    }
    if is_dimmed {
        return "bg-foreground/[0.04] opacity-40";
    }
    "bg-foreground/[0.04]"
}

fn state_word_of(is_connected: bool) -> &'static str {
    if is_connected {
        return "connected";
    }
    "not connected"
}

fn tab_index_of(is_tab_stop: bool) -> i32 {
    if is_tab_stop {
        return 0;
    }
    -1
}

fn described_by_of(is_active: bool, card_id: &str) -> Option<String> {
    if !is_active {
        return None;
    }
    Some(card_id.to_string())
}

fn is_connect_key(key: &Key) -> bool {
    let is_enter = *key == Key::Enter;
    let is_space = *key == Key::Character(" ".to_string());
    is_enter || is_space
}

/// The connect button, or once connected the drawn check: the one swaps
/// for the other in place.
fn connect_view_of(
    is_connected: bool,
    app: App,
    is_pressed: bool,
    starts_at_rest: bool,
    on_connect: EventHandler<AppId>,
) -> Element {
    if is_connected {
        return rsx! {
            span { class: "text-success-foreground flex h-7 items-center gap-1.5 text-xs font-medium",
                DrawnCheck {
                    tone: DrawnCheckTone::Success,
                    entrance: DrawnCheckEntrance::Draw,
                    starts_at_rest,
                }
                "Connected"
            }
        };
    }
    rsx! {
        Button {
            r#type: "button",
            size: ButtonSize::Sm,
            onclick: move |_| on_connect.call(app.id),
            class: pressed_solid_of(is_pressed),
            "Connect {app.name}"
        }
    }
}

/// What the card under a tile says: the app, what the agent does with it,
/// and its connect button. A check already there when the card opens is
/// simply there, as inside `AnimatePresence initial={false}`.
#[component]
fn TileCard(
    app: App,
    is_connected: bool,
    is_pressed: bool,
    on_connect: EventHandler<AppId>,
) -> Element {
    let mut has_rendered = use_hook(|| CopyValue::new(false));
    use_effect(move || has_rendered.set(true));
    let starts_at_rest = !has_rendered.cloned();
    let swap_key = state_word_of(is_connected);
    let action = connect_view_of(is_connected, app, is_pressed, starts_at_rest, on_connect);
    rsx! {
        div { class: "flex items-center gap-2",
            BrandTile { brand: app.brand, size: BrandTileSize::Md }
            p { class: "text-[13px] font-medium", "{app.name}" }
        }
        p { class: "text-muted-foreground text-xs text-pretty", "{app.line}" }
        Swap { swap_key, class: "self-start", {action} }
    }
}

/// One app of the shelf: a tile that lifts and opens a card under it when
/// pointed at, focused or pressed, with a check once the app is connected.
/// Keys other than Enter and Space go to `on_walk` with the tile's app.
#[component]
pub fn AppTile(
    app: App,
    anchor: Anchor,
    is_active: bool,
    is_dimmed: bool,
    is_connected: bool,
    is_tab_stop: bool,
    is_pressed: bool,
    on_activate: EventHandler<AppId>,
    on_connect: EventHandler<AppId>,
    on_walk: EventHandler<(AppId, KeyboardEvent)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let card_id = use_id();
    let lift = lift_of(should_reduce_motion());
    let card = use_presence(is_active, lift);
    let state_word = state_word_of(is_connected);
    let label = format!("{}, {state_word}", app.name);
    let tab_index = tab_index_of(is_tab_stop);
    let described_by = described_by_of(is_active, &card_id);
    let tone = tone_of(is_active, is_dimmed);
    let tile_class = cn(&[TILE, tone]);
    let anchor_class = anchor_class_of(anchor);
    let card_class = cn(&[CARD, anchor_class]);
    let app_key = app.id.key();
    let enter_tile = move |event: PointerEvent| {
        let is_mouse = event.data().pointer_type() == "mouse";
        if is_mouse {
            on_activate.call(app.id);
        }
    };
    let handle_keys = move |event: KeyboardEvent| {
        let key = event.key();
        if !is_connect_key(&key) {
            on_walk.call((app.id, event));
            return;
        }
        event.prevent_default();
        on_connect.call(app.id);
    };
    rsx! {
        li {
            "data-app-item": app_key,
            onpointerenter: enter_tile,
            class: "relative",
            button {
                r#type: "button",
                "data-app-tile": app_key,
                aria_label: label,
                aria_describedby: described_by,
                tabindex: tab_index,
                onfocusin: move |_| on_activate.call(app.id),
                onclick: move |_| on_activate.call(app.id),
                onkeydown: handle_keys,
                class: tile_class,
                BrandTile { brand: app.brand, size: BrandTileSize::Xxl }
                if is_connected {
                    span { class: "absolute -end-1 -top-1",
                        DrawnCheck { tone: DrawnCheckTone::Success }
                    }
                }
            }
            if card.is_mounted() {
                div {
                    id: card_id,
                    class: card_class,
                    style: card.style(),
                    "data-ndekoui-presence": card.mark(),
                    onmounted: move |event| card.on_mounted(event),
                    TileCard {
                        app,
                        is_connected,
                        is_pressed,
                        on_connect,
                    }
                }
            }
        }
    }
}
