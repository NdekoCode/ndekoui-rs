use dioxus::prelude::*;
use ndekoui_dioxus::icons::XIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_entering_presence_list, use_row_presence, use_travel,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::motion_presets::spring_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::morph_button::{MorphButton, MorphLabels, MorphState};

use super::data::{Tool, ToolId, name_of};

const WINDOW_STYLE: &str = "border-radius:48px";

const PANEL_STYLE: &str = "border-radius:18px";

const WINDOW: &str =
    "hairline-ring ring-foreground/15 h-full w-24 shadow-[0_10px_28px_-14px_rgb(0_0_0/0.28)]";

const PANEL: &str = "bg-card hairline-ring ring-foreground/15 dark:bg-popover pointer-events-auto h-full w-full max-w-sm shadow-[0_10px_28px_-14px_rgb(0_0_0/0.28)]";

/// The ease motion gives a tween that names only its duration.
const EASE_OUT: CubicBezier = CubicBezier::new(0.0, 0.0, 0.58, 1.0);

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

/// The panel's content fades in once the frame has grown; it has no exit,
/// as React's keyed child goes at once.
const CONTENT_ARRIVAL: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: OPAQUE,
    transition: Transition::tween(0.18, EASE_OUT),
    delay: 0.12,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

/// Under reduced motion the content is there at once.
const CONTENT_REST: PresenceMotion = PresenceMotion {
    initial: OPAQUE,
    animate: OPAQUE,
    exit: OPAQUE,
    transition: Transition::Instant,
    delay: 0.0,
    exit_transition: Transition::Instant,
    exit_delay: 0.0,
};

fn content_arrival_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return CONTENT_REST;
    }
    CONTENT_ARRIVAL
}

fn morph_state_of(is_connected: bool, is_connecting: bool) -> MorphState {
    if is_connected {
        return MorphState::Done;
    }
    if is_connecting {
        return MorphState::Busy;
    }
    MorphState::Idle
}

/// The window the colour layer shows through while no tool is open.
#[component]
fn WindowFrame(group: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let travel = use_travel(group, spring_of(should_reduce_motion()));
    rsx! {
        div {
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            style: WINDOW_STYLE,
            class: WINDOW,
        }
    }
}

/// What the panel says about the open tool, with its connect button.
#[component]
fn PanelContent(
    presence: PresenceRow,
    motion: PresenceMotion,
    tool: &'static Tool,
    is_connected: bool,
    is_connecting: bool,
    is_connect_pressed: bool,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let name = name_of(tool);
    let close_label = format!("Close {name}");
    let morph_state = morph_state_of(is_connected, is_connecting);
    let connect_class = pressed_solid_of(is_connect_pressed);
    let labels = MorphLabels::new("Connect", "Connecting", "Connected");
    rsx! {
        div {
            class: "flex h-full flex-col gap-3 p-4",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex items-center gap-3",
                BrandTile { brand: tool.id, size: BrandTileSize::Xxl }
                div { class: "flex min-w-0 flex-1 flex-col",
                    h3 { class: "truncate text-sm font-medium", "{name}" }
                    p { class: "text-muted-foreground text-xs", "{tool.kind}" }
                }
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "{close_label}",
                    onclick: move |_| on_close.call(()),
                    class: "text-muted-foreground self-start",
                    XIcon {}
                }
            }
            p { class: "text-muted-foreground text-[13px] text-pretty", "{tool.summary}" }
            div { class: "mt-auto flex items-center gap-2",
                MorphButton {
                    r#type: "button",
                    "data-connect": "",
                    state: morph_state,
                    labels,
                    onclick: move |_| on_connect.call(()),
                    class: connect_class,
                }
                if is_connected {
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| on_disconnect.call(()),
                        "Disconnect"
                    }
                }
            }
        }
    }
}

/// The panel of the open tool, grown from the window.
#[component]
fn PanelFrame(
    group: TravelGroup,
    tool: &'static Tool,
    is_connected: bool,
    is_connecting: bool,
    is_connect_pressed: bool,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let reduce = should_reduce_motion();
    let travel = use_travel(group, spring_of(reduce));
    let arrival = content_arrival_of(reduce);
    let shown = vec![tool.id];
    let arrivals = use_entering_presence_list(&shown, |id: &ToolId| *id, PresenceMode::Sync);
    let rows = arrivals.rows();
    let label = format!("Connect {}", name_of(tool));
    rsx! {
        div {
            "data-ndekoui-travel": travel.mark(),
            onmounted: move |event| travel.on_mounted(event),
            style: PANEL_STYLE,
            role: "dialog",
            aria_label: "{label}",
            class: PANEL,
            for row in rows {
                PanelContent {
                    key: "{row.key:?}",
                    presence: row.presence,
                    motion: arrival,
                    tool,
                    is_connected,
                    is_connecting,
                    is_connect_pressed,
                    on_connect,
                    on_disconnect,
                    on_close,
                }
            }
        }
    }
}

/// One frame that is the window while nothing is open and the panel once a
/// tool is, so the window grows into it. A new tool remounts the panel, as
/// React's keyed content does.
#[component]
pub fn Glass(
    group: TravelGroup,
    tool: Option<&'static Tool>,
    is_connected: bool,
    is_connecting: bool,
    is_connect_pressed: bool,
    on_connect: EventHandler<()>,
    on_disconnect: EventHandler<()>,
    on_close: EventHandler<()>,
) -> Element {
    rsx! {
        div { class: "pointer-events-none absolute inset-0 flex justify-center",
            if let Some(open) = tool {
                PanelFrame {
                    key: "{open.slug}",
                    group,
                    tool: open,
                    is_connected,
                    is_connecting,
                    is_connect_pressed,
                    on_connect,
                    on_disconnect,
                    on_close,
                }
            } else {
                WindowFrame { group }
            }
        }
    }
}
