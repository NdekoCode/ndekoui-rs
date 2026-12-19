use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::motion::{PresenceMotion, Target, Transition, use_presence};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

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

/// The connect button, or once connected the drawn check: the one swaps
/// for the other in place.
fn connect_view_of(
    is_connected: bool,
    app: App,
    connect_class: Signal<String>,
    starts_at_rest: bool,
    on_connect: Callback<AppId>,
) -> AnyView {
    if is_connected {
        return view! {
            <span class="text-success-foreground flex h-7 items-center gap-1.5 text-xs font-medium">
                <DrawnCheck
                    tone=DrawnCheckTone::Success
                    entrance=DrawnCheckEntrance::Draw
                    starts_at_rest=starts_at_rest
                />
                "Connected"
            </span>
        }
        .into_any();
    }
    view! {
        <Button
            r#type="button"
            size=ButtonSize::Sm
            on_click=move |_| on_connect.run(app.id)
            class=connect_class
        >
            "Connect "
            {app.name}
        </Button>
    }
    .into_any()
}

/// What the card under a tile says: the app, what the agent does with it,
/// and its connect button. A check already there when the card opens is
/// simply there, as inside `AnimatePresence initial={false}`.
#[component]
fn TileCard(
    app: App,
    is_connected: Signal<bool>,
    pressed: Signal<Option<AppId>>,
    on_connect: Callback<AppId>,
) -> impl IntoView {
    // Effects run after mount, and never on the server.
    let has_rendered = StoredValue::new(false);
    Effect::new(move |_| has_rendered.set_value(true));
    let connect_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(app.id);
        let classes = pressed_solid_of(is_pressed);
        classes.to_string()
    });
    let swap_key = Signal::derive(move || {
        let word = state_word_of(is_connected.get());
        word.to_string()
    });
    let action = move || {
        let starts_at_rest = !has_rendered.get_value();
        let connected = is_connected.get();
        connect_view_of(connected, app, connect_class, starts_at_rest, on_connect)
    };
    view! {
        <div class="flex items-center gap-2">
            <BrandTile brand=app.brand size=BrandTileSize::Md />
            <p class="text-[13px] font-medium">{app.name}</p>
        </div>
        <p class="text-muted-foreground text-xs text-pretty">{app.line}</p>
        <Swap swap_key=swap_key class="self-start">
            {action}
        </Swap>
    }
}

/// One app of the shelf: a tile that lifts and opens a card under it when
/// pointed at, focused or pressed, with a check once the app is connected.
#[component]
pub fn AppTile(
    app: App,
    anchor: Anchor,
    #[prop(into)] is_active: Signal<bool>,
    #[prop(into)] is_dimmed: Signal<bool>,
    #[prop(into)] is_connected: Signal<bool>,
    #[prop(into)] is_tab_stop: Signal<bool>,
    #[prop(into)] pressed: Signal<Option<AppId>>,
    on_activate: Callback<AppId>,
    on_connect: Callback<AppId>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let card_id = StoredValue::new(use_id());
    let lift = Signal::derive(move || lift_of(should_reduce_motion.get()));
    let card = use_presence(is_active, lift);
    let label = move || {
        let word = state_word_of(is_connected.get());
        format!("{}, {word}", app.name)
    };
    let tab_index = move || tab_index_of(is_tab_stop.get());
    let described_by = move || {
        let is_shown = is_active.get();
        card_id.with_value(|id| described_by_of(is_shown, id))
    };
    let tile_class = move || {
        let active = is_active.get();
        let dimmed = is_dimmed.get();
        let tone = tone_of(active, dimmed);
        cn(&[TILE, tone])
    };
    let anchor_class = anchor_class_of(anchor);
    let card_class = cn(&[CARD, anchor_class]);
    let card_class = StoredValue::new(card_class);
    let enter_tile = move |event: leptos::ev::PointerEvent| {
        let is_mouse = event.pointer_type() == "mouse";
        if is_mouse {
            on_activate.run(app.id);
        }
    };
    let connect_from_keyboard = move |event: leptos::ev::KeyboardEvent| {
        let key = event.key();
        let is_enter = key == "Enter";
        let is_space = key == " ";
        if is_enter || is_space {
            event.prevent_default();
            on_connect.run(app.id);
        }
    };
    let app_key = app.id.key();
    view! {
        <li data-app-item=app_key on:pointerenter=enter_tile class="relative">
            <button
                type="button"
                data-app-tile=app_key
                aria-label=label
                aria-describedby=described_by
                tabindex=tab_index
                on:focusin=move |_| on_activate.run(app.id)
                on:click=move |_| on_activate.run(app.id)
                on:keydown=connect_from_keyboard
                class=tile_class
            >
                <BrandTile brand=app.brand size=BrandTileSize::Xxl />
                <Show when=move || is_connected.get()>
                    <span class="absolute -end-1 -top-1">
                        <DrawnCheck tone=DrawnCheckTone::Success />
                    </span>
                </Show>
            </button>
            <Show when=move || card.is_mounted()>
                <div
                    id=card_id.get_value()
                    class=card_class.get_value()
                    style=move || card.style()
                    node_ref=card.node()
                >
                    <TileCard
                        app=app
                        is_connected=is_connected
                        pressed=pressed
                        on_connect=on_connect
                    />
                </div>
            </Show>
        </li>
    }
}
