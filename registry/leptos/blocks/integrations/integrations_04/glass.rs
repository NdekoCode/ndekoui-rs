use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::XIcon;
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, TravelGroup,
    use_entering_presence_list, use_row_presence, use_travel,
};
use ndekoui_leptos::use_prefers_reduced_motion;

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
fn WindowFrame(group: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let travel = use_travel(group, transition);
    view! { <div node_ref=travel.node() style=WINDOW_STYLE class=WINDOW></div> }
}

/// What the panel says about the open tool, with its connect button.
#[component]
fn PanelContent(
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
    tool: &'static Tool,
    is_connected: Signal<bool>,
    is_connecting: Signal<bool>,
    is_connect_pressed: Signal<bool>,
    on_connect: Callback<()>,
    on_disconnect: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let name = name_of(tool);
    let close_label = format!("Close {name}");
    let morph_state =
        Signal::derive(move || morph_state_of(is_connected.get(), is_connecting.get()));
    let connect_class =
        Signal::derive(move || pressed_solid_of(is_connect_pressed.get()).to_string());
    let labels = MorphLabels::new("Connect", "Connecting", "Connected");
    let close = move |_: ev::MouseEvent| on_close.run(());
    let connect = move |_: ev::MouseEvent| on_connect.run(());
    let disconnect = move |_: ev::MouseEvent| on_disconnect.run(());
    view! {
        <div
            class="flex h-full flex-col gap-3 p-4"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <div class="flex items-center gap-3">
                <BrandTile brand=tool.id size=BrandTileSize::Xxl />
                <div class="flex min-w-0 flex-1 flex-col">
                    <h3 class="truncate text-sm font-medium">{name}</h3>
                    <p class="text-muted-foreground text-xs">{tool.kind}</p>
                </div>
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label=close_label
                    on_click=close
                    class="text-muted-foreground self-start"
                >
                    <XIcon />
                </Button>
            </div>
            <p class="text-muted-foreground text-[13px] text-pretty">{tool.summary}</p>
            <div class="mt-auto flex items-center gap-2">
                <MorphButton
                    r#type="button"
                    attr:data-connect=""
                    state=morph_state
                    labels=labels
                    on_click=connect
                    class=connect_class
                />
                <Show when=move || is_connected.get()>
                    <Button
                        r#type="button"
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=disconnect
                    >
                        "Disconnect"
                    </Button>
                </Show>
            </div>
        </div>
    }
}

/// The panel of the open tool, grown from the window.
#[component]
fn PanelFrame(
    group: TravelGroup,
    tool: &'static Tool,
    is_connected: Signal<bool>,
    is_connecting: Signal<bool>,
    is_connect_pressed: Signal<bool>,
    on_connect: Callback<()>,
    on_disconnect: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || spring_of(should_reduce_motion.get()));
    let travel = use_travel(group, transition);
    let arrival = Signal::derive(move || content_arrival_of(should_reduce_motion.get()));
    let arrivals = use_entering_presence_list(
        Signal::stored(vec![tool.id]),
        |id: &ToolId| *id,
        PresenceMode::Sync,
    );
    let label = format!("Connect {}", name_of(tool));
    view! {
        <div
            node_ref=travel.node()
            style=PANEL_STYLE
            role="dialog"
            aria-label=label
            class=PANEL
        >
            <For each=move || arrivals.rows() key=|row| row.key let:row>
                <PanelContent
                    presence=row.presence
                    motion=arrival
                    tool=tool
                    is_connected=is_connected
                    is_connecting=is_connecting
                    is_connect_pressed=is_connect_pressed
                    on_connect=on_connect
                    on_disconnect=on_disconnect
                    on_close=on_close
                />
            </For>
        </div>
    }
}

/// One frame that is the window while nothing is open and the panel once a
/// tool is, so the window grows into it.
#[component]
pub fn Glass(
    group: TravelGroup,
    #[prop(into)] tool: Signal<Option<&'static Tool>>,
    #[prop(into)] is_connected: Signal<bool>,
    #[prop(into)] is_connecting: Signal<bool>,
    #[prop(into)] is_connect_pressed: Signal<bool>,
    on_connect: Callback<()>,
    on_disconnect: Callback<()>,
    on_close: Callback<()>,
) -> impl IntoView {
    let frame = move || {
        let Some(open) = tool.get() else {
            return view! { <WindowFrame group=group /> }.into_any();
        };
        view! {
            <PanelFrame
                group=group
                tool=open
                is_connected=is_connected
                is_connecting=is_connecting
                is_connect_pressed=is_connect_pressed
                on_connect=on_connect
                on_disconnect=on_disconnect
                on_close=on_close
            />
        }
        .into_any()
    };
    view! { <div class="pointer-events-none absolute inset-0 flex justify-center">{frame}</div> }
}
