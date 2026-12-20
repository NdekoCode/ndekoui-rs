use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::FileTextIcon;
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::agent_run::{SeriesSlot, series_color_of};
use crate::components::avatar::Avatar;
use crate::components::chat_motion::Swap;
use crate::components::input::Input;
use crate::components::segments::{Segment, Segments};

use self::parts::follower::FOLLOWER_JS;
use self::parts::page::use_scene_reading;
use self::parts::rounded::ROUNDED_JS;
use self::parts::use_hover::use_hover;

/// What the pointer is drawn as inside a `CursorArea`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorMode {
    Name,
    Label,
    Crosshair,
}

/// What the page reports of the cursor: whether it is inside the area,
/// whether it is over a field, the word of the target under it, the last
/// word it showed, and whether it follows the pointer at all.
type Reading = (bool, bool, Option<String>, String, bool);

/// What a demonstration asks of a `CursorArea`.
#[derive(Clone, Copy, PartialEq)]
enum CursorRequest {
    GlideTo { across: f64, down: f64 },
    Leave,
}

const GLIDE_MESSAGE: f64 = 0.0;

const LEAVE_MESSAGE: f64 = 1.0;

const DEFAULT_COLOR: &str = "var(--primary)";

/// The tip of the arrow sits on the point of the cursor.
const ARROW_PATH: &str = "M0 0v15.2l4-3.9 2.6 5.9 2.7-1.2-2.6-5.8h5.6Z";

const AREA: &str =
    "relative isolate data-[cursor=drawn]:cursor-none data-[cursor=drawn]:**:cursor-none";

/// Where the body takes the follower's code.
const FOLLOWER_SLOT: &str = "__FOLLOWER__";

/// Where the body takes the rounding's code.
const ROUNDED_SLOT: &str = "__ROUNDED__";

/// Where the body takes whether reduced motion is on.
const STILL_SLOT: &str = "__STILL__";

/// The drawn cursor, run in the page on the area. It trails the pointer on
/// a light spring, and a demonstration glides it from place to place: a
/// gliding cursor is close enough to its place 420ms after it set off to
/// tell what it is over. Near the right or the bottom edge, the name and
/// the figures move to the other side of the cursor so the edge does not
/// cut them. The system cursor stays over fields and
/// `data-cursor="native"`, on touch screens, coarse pointers and under
/// reduced motion. It sends what the cursor is over each time it changes;
/// a message `[0, across, down]` glides it to a place in shares of the
/// area, and `[1]` hides it.
const CURSOR_SCRIPT: &str = r#"(area) => {
  __FOLLOWER__
  __ROUNDED__
  const IS_STILL = __STILL__;
  const NATIVE_CURSOR_TARGETS =
    'input, textarea, select, [contenteditable=""], [contenteditable="true"], [data-cursor="native"]';
  const POINTER_STIFFNESS = 650;
  const DEMO_STIFFNESS = 70;
  const ARRIVAL_MS = 420;
  const FLIP_ACROSS_PX = 128;
  const FLIP_DOWN_PX = 44;
  const AWAY = { isInside: false, label: null, isNative: false };
  const INSIDE = { isInside: true, label: null, isNative: false };
  const overlay = area.lastElementChild;
  const column = overlay?.children[0];
  const row = overlay?.children[1];
  const point = overlay?.children[2];
  const figures = point?.lastElementChild;
  const across = figures?.children[1];
  const down = figures?.children[3];
  const hasParts = [column, row, point, across, down].every(Boolean);
  if (!hasParts) {
    return;
  }
  const media = window.matchMedia("(pointer: fine)");
  let followsPointer = media.matches && !IS_STILL;
  let presence = AWAY;
  let lastLabel = "";
  let arrival = undefined;
  const size = { width: area.clientWidth, height: area.clientHeight };
  function report() {
    dioxus.send([presence.isInside, presence.isNative, presence.label, lastLabel, followsPointer]);
  }
  function show(next) {
    let hasChanged = false;
    if (next.label !== null && next.label !== lastLabel) {
      lastLabel = next.label;
      hasChanged = true;
    }
    const isSameInside = presence.isInside === next.isInside;
    const isSameLabel = presence.label === next.label;
    const isSameNative = presence.isNative === next.isNative;
    const isSame = isSameInside && isSameLabel && isSameNative;
    if (!isSame) {
      presence = next;
      hasChanged = true;
    }
    if (hasChanged) {
      report();
    }
  }
  function writeFigure(element, value) {
    const text = String(Math.round(value));
    if (element.textContent !== text) {
      element.textContent = text;
    }
  }
  function writeFlag(element, name, isOn) {
    const value = String(isOn);
    if (element.dataset[name] !== value) {
      element.dataset[name] = value;
    }
  }
  function drawCursor(values) {
    const [x, y] = values;
    const left = hundredthsOf(x);
    const top = hundredthsOf(y);
    point.style.transform = `translate3d(${left}px, ${top}px, 0)`;
    column.style.transform = `translate3d(${left}px, 0, 0)`;
    row.style.transform = `translate3d(0, ${top}px, 0)`;
    writeFigure(across, x);
    writeFigure(down, y);
    const isNearRight = x > size.width - FLIP_ACROSS_PX;
    const isNearBottom = y > size.height - FLIP_DOWN_PX;
    writeFlag(point, "flipAcross", isNearRight);
    writeFlag(point, "flipDown", isNearBottom);
  }
  function presenceOf(target) {
    if (!(target instanceof Element)) {
      return INSIDE;
    }
    if (!area.contains(target)) {
      return AWAY;
    }
    const labelled = target.closest("[data-cursor-label]");
    let label = null;
    if (labelled && area.contains(labelled)) {
      label = labelled.getAttribute("data-cursor-label");
    }
    const native = target.closest(NATIVE_CURSOR_TARGETS);
    const isNative = Boolean(native) && area.contains(native);
    return { isInside: true, label, isNative };
  }
  function presenceAt(x, y) {
    const box = area.getBoundingClientRect();
    const found = document.elementFromPoint(box.left + x, box.top + y);
    return presenceOf(found);
  }
  const follower = createFollower(2, drawCursor, {
    stiffness: POINTER_STIFFNESS,
    precision: 0.2,
  });
  const observer = new ResizeObserver(() => {
    size.width = area.clientWidth;
    size.height = area.clientHeight;
  });
  observer.observe(area);
  function moveTo(x, y, stiffness) {
    if (!presence.isInside) {
      follower.place([x, y]);
      return;
    }
    follower.setStiffness(stiffness);
    follower.follow([x, y]);
  }
  function leave() {
    clearTimeout(arrival);
    show(AWAY);
  }
  function followPointer(event) {
    if (!followsPointer) {
      return;
    }
    if (event.pointerType === "touch") {
      leave();
      return;
    }
    clearTimeout(arrival);
    const box = area.getBoundingClientRect();
    const x = event.clientX - box.left;
    const y = event.clientY - box.top;
    moveTo(x, y, POINTER_STIFFNESS);
    const next = presenceOf(event.target);
    show(next);
  }
  function leaveWithPointer() {
    if (followsPointer) {
      leave();
    }
  }
  function hideUnderFinger(event) {
    const isFinger = event.pointerType === "touch";
    if (followsPointer && isFinger) {
      leave();
    }
  }
  function glideTo(acrossShare, downShare) {
    clearTimeout(arrival);
    const x = acrossShare * area.clientWidth;
    const y = downShare * area.clientHeight;
    if (IS_STILL) {
      follower.place([x, y]);
      const placed = presenceAt(x, y);
      show(placed);
      return;
    }
    moveTo(x, y, DEMO_STIFFNESS);
    show(INSIDE);
    arrival = setTimeout(() => {
      const arrived = presenceAt(x, y);
      show(arrived);
    }, ARRIVAL_MS);
  }
  function followPointerKind() {
    followsPointer = media.matches && !IS_STILL;
    report();
  }
  media.addEventListener("change", followPointerKind);
  area.addEventListener("pointermove", followPointer);
  area.addEventListener("pointerleave", leaveWithPointer);
  area.addEventListener("pointerdown", hideUnderFinger);
  report();
  return {
    stop() {
      follower.stop();
      observer.disconnect();
      clearTimeout(arrival);
      media.removeEventListener("change", followPointerKind);
      area.removeEventListener("pointermove", followPointer);
      area.removeEventListener("pointerleave", leaveWithPointer);
      area.removeEventListener("pointerdown", hideUnderFinger);
    },
    receive([kind, acrossShare, downShare]) {
      if (kind === 1) {
        leave();
        return;
      }
      glideTo(acrossShare, downShare);
    },
  };
}"#;

fn script_of(is_still: bool) -> String {
    let still = is_still.to_string();
    let script = CURSOR_SCRIPT.replace(FOLLOWER_SLOT, FOLLOWER_JS);
    let script = script.replace(ROUNDED_SLOT, ROUNDED_JS);
    script.replace(STILL_SLOT, &still)
}

fn message_of(request: CursorRequest) -> Vec<f64> {
    let CursorRequest::GlideTo { across, down } = request else {
        return vec![LEAVE_MESSAGE];
    };
    vec![GLIDE_MESSAGE, across, down]
}

fn cursor_kind_of(follows_pointer: bool, is_drawn: bool) -> &'static str {
    if follows_pointer && is_drawn {
        return "drawn";
    }
    "system"
}

fn dot_state_of(is_shown: bool, has_label: bool) -> &'static str {
    if !is_shown {
        return "hidden";
    }
    if has_label {
        return "grown";
    }
    "shown"
}

/// Moves the drawn cursor of a `CursorArea` from outside, for a
/// demonstration: make one with `use_cursor_area` and hand it to the area's
/// `handle`.
#[derive(Clone, Copy, PartialEq)]
struct CursorAreaHandle {
    request: Signal<Option<CursorRequest>>,
}

impl CursorAreaHandle {
    /// Glides the drawn cursor to a place of the area, in shares of its
    /// width and height.
    fn glide_to(&self, across: f64, down: f64) {
        let asked = CursorRequest::GlideTo { across, down };
        let mut request = self.request;
        request.set(Some(asked));
    }

    /// Hides the drawn cursor, as a pointer that left the area.
    fn leave(&self) {
        let mut request = self.request;
        request.set(Some(CursorRequest::Leave));
    }
}

/// A handle that moves the drawn cursor of a `CursorArea`.
fn use_cursor_area() -> CursorAreaHandle {
    let request = use_signal(|| None);
    CursorAreaHandle { request }
}

/// An area where the pointer is drawn: an arrow with a name, a dot that
/// grows into the word of a `data-cursor-label` target, or a crosshair with
/// its coordinates. It trails the pointer on a light spring. The system
/// cursor stays over fields and `data-cursor="native"`, and everywhere on
/// touch screens, coarse pointers and under reduced motion.
#[component]
fn CursorArea(
    mode: CursorMode,
    /// Whose arrow it is, in the name mode. Their picture is drawn from the
    /// name.
    #[props(into)]
    name: String,
    /// The colour of the arrow, such as the series colour of the person.
    #[props(into)]
    color: Option<String>,
    /// Moves the drawn cursor from outside, for a demonstration.
    handle: Option<CursorAreaHandle>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let is_still = should_reduce_motion();
    let body = script_of(is_still);
    let (scene, reading) = use_scene_reading::<Reading>(Some(body));
    // The request goes again to a script that just started, on mount or
    // when reduced motion changes, so a demonstration's last ask holds.
    use_effect(move || {
        let _restarted = should_reduce_motion();
        let has_mounted = scene.has_mounted();
        if !has_mounted {
            return;
        }
        let Some(handle) = handle else {
            return;
        };
        let request = handle.request;
        let Some(asked) = request() else {
            return;
        };
        let message = message_of(asked);
        scene.send(&message);
    });
    let read = reading();
    let (is_inside, is_native, label, last_label, follows_pointer) = read.unwrap_or_default();
    let is_shown = is_inside && !is_native;
    let has_label = label.is_some();
    let is_name_mode = mode == CursorMode::Name;
    let is_label_mode = mode == CursorMode::Label;
    let is_crosshair_mode = mode == CursorMode::Crosshair;
    let shows_arrow = is_shown && is_name_mode;
    let shows_dot = is_shown && is_label_mode;
    let shows_label = shows_dot && has_label;
    let shows_crosshair = is_shown && is_crosshair_mode;
    let cursor_kind = cursor_kind_of(follows_pointer, is_shown);
    let dot_state = dot_state_of(shows_dot, has_label);
    let ink = color.unwrap_or_else(|| DEFAULT_COLOR.to_string());
    let ink_style = format!("--cursor-ink:{ink}");
    let label_key = last_label.clone();
    let avatar_seed = name.clone();
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[AREA, &caller_classes]);

    rsx! {
        div {
            "data-cursor": cursor_kind,
            class: classes,
            "data-ndekoui-effect": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            {children}
            div {
                "aria-hidden": "true",
                style: ink_style,
                class: "pointer-events-none absolute inset-0 z-10 overflow-hidden rounded-[inherit]",
                span {
                    "data-visible": shows_crosshair.to_string(),
                    class: "bg-primary/45 absolute inset-y-0 left-0 w-px opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100",
                }
                span {
                    "data-visible": shows_crosshair.to_string(),
                    class: "bg-primary/45 absolute inset-x-0 top-0 h-px opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100",
                }
                span { class: "group/point absolute top-0 left-0",
                    span {
                        "data-visible": shows_arrow.to_string(),
                        class: "absolute top-0 left-0 opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100",
                        svg {
                            width: "16",
                            height: "21",
                            "viewBox": "-1 -1 16 21",
                            class: "absolute -top-px -left-px",
                            path {
                                "d": ARROW_PATH,
                                fill: "var(--cursor-ink)",
                                stroke: "white",
                                "stroke-width": "1.25",
                                "stroke-linejoin": "round",
                            }
                        }
                        span { class: "surface-raised absolute top-[18px] left-3 flex h-6 items-center gap-1.5 rounded-full ps-0.5 pe-2 text-xs font-medium whitespace-nowrap group-data-[flip-across=true]/point:-translate-x-[calc(100%+1.25rem)] group-data-[flip-down=true]/point:-translate-y-[calc(100%+1.375rem)]",
                            Avatar { seed: avatar_seed, class: "size-5" }
                            "{name}"
                        }
                    }
                    span {
                        "data-dot": dot_state,
                        class: "bg-foreground absolute size-2.5 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-[dot=grown]:scale-[2.6] data-[dot=shown]:opacity-100",
                    }
                    span {
                        "data-visible": shows_label.to_string(),
                        class: "bg-foreground text-background absolute flex h-7 -translate-x-1/2 -translate-y-1/2 scale-75 items-center rounded-full px-3 text-xs font-medium whitespace-nowrap opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-[visible=true]:scale-100 data-[visible=true]:opacity-100",
                        Swap { swap_key: label_key, "{last_label}" }
                    }
                    span {
                        "data-visible": shows_crosshair.to_string(),
                        class: "bg-primary absolute size-1.5 -translate-x-1/2 -translate-y-1/2 rounded-full opacity-0 transition-opacity duration-150 data-[visible=true]:opacity-100",
                    }
                    span {
                        "data-visible": shows_crosshair.to_string(),
                        class: "surface-raised absolute top-2.5 left-2.5 flex h-5 items-center gap-1 rounded-md px-1.5 text-[11px] whitespace-nowrap tabular-nums opacity-0 transition-opacity duration-150 group-data-[flip-across=true]/point:-translate-x-[calc(100%+1.25rem)] group-data-[flip-down=true]/point:-translate-y-[calc(100%+1.25rem)] data-[visible=true]:opacity-100",
                        span { class: "text-muted-foreground", "x" }
                        span { class: "min-w-[3ch] text-end" }
                        span { class: "text-muted-foreground ms-1", "y" }
                        span { class: "min-w-[3ch] text-end" }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct BoardTile {
    id: &'static str,
    name: &'static str,
    /// The word the cursor grows into over the tile: what a click does.
    action: &'static str,
    picture: Option<&'static str>,
}

#[derive(Clone, Copy)]
struct Waypoint {
    across: f64,
    down: f64,
}

/// One beat of the demonstration: a change of mode, a glide to a place, or
/// the cursor leaving the area.
#[derive(Clone, Copy)]
enum DemoBeat {
    Mode(CursorMode),
    Glide(Waypoint),
    Leave,
}

const TILES: [BoardTile; 2] = [
    BoardTile {
        id: "moodboard",
        name: "Moodboard",
        action: "Select",
        picture: Some("/images/scenes/scene-06.svg"),
    },
    BoardTile {
        id: "brief",
        name: "Launch brief",
        action: "Select",
        picture: None,
    },
];

const ROUND_MODES: [CursorMode; 3] = [CursorMode::Name, CursorMode::Label, CursorMode::Crosshair];

const ENTRY: Waypoint = Waypoint {
    across: 0.12,
    down: 0.18,
};

const OVER_PICTURE: Waypoint = Waypoint {
    across: 0.28,
    down: 0.38,
};

const OVER_BRIEF: Waypoint = Waypoint {
    across: 0.73,
    down: 0.3,
};

const OVER_FIELD: Waypoint = Waypoint {
    across: 0.42,
    down: 0.87,
};

const ON_THE_WAY_OUT: Waypoint = Waypoint {
    across: 0.62,
    down: 0.62,
};

/// Where the arrow rests under reduced motion: over the brief, as a
/// colleague looking at it.
const STILL_AT: Waypoint = Waypoint {
    across: 0.66,
    down: 0.34,
};

/// The same path in each mode: in from the corner, over the picture, over
/// the brief, over the field, and out.
fn round_of(mode: CursorMode) -> [(f64, DemoBeat); 7] {
    [
        (700.0, DemoBeat::Mode(mode)),
        (300.0, DemoBeat::Glide(ENTRY)),
        (900.0, DemoBeat::Glide(OVER_PICTURE)),
        (1300.0, DemoBeat::Glide(OVER_BRIEF)),
        (1300.0, DemoBeat::Glide(OVER_FIELD)),
        (1300.0, DemoBeat::Glide(ON_THE_WAY_OUT)),
        (1100.0, DemoBeat::Leave),
    ]
}

fn mode_value_of(mode: CursorMode) -> &'static str {
    if mode == CursorMode::Label {
        return "label";
    }
    if mode == CursorMode::Crosshair {
        return "crosshair";
    }
    "name"
}

fn mode_of(value: &str) -> CursorMode {
    if value == "label" {
        return CursorMode::Label;
    }
    if value == "crosshair" {
        return CursorMode::Crosshair;
    }
    CursorMode::Name
}

fn mode_segments() -> Vec<Segment> {
    vec![
        Segment::new("name", "Name"),
        Segment::new("label", "Label"),
        Segment::new("crosshair", "Crosshair"),
    ]
}

fn toggled_selection(current: Option<&'static str>, id: &'static str) -> Option<&'static str> {
    if current == Some(id) {
        return None;
    }
    Some(id)
}

/// The face of a tile: its picture, or a document mark.
#[component]
fn TileFace(tile: BoardTile) -> Element {
    let Some(picture) = tile.picture else {
        return rsx! {
            span {
                "aria-hidden": "true",
                class: "bg-muted text-muted-foreground flex aspect-[4/3] items-center justify-center rounded-md",
                FileTextIcon { class: "size-5" }
            }
        };
    };
    let style = format!("background-image:url({picture})");
    rsx! {
        span {
            "aria-hidden": "true",
            style,
            class: "block aspect-[4/3] rounded-md bg-cover bg-center",
        }
    }
}

/// A tile of the board, pressed while it is selected.
#[component]
fn BoardTileButton(tile: BoardTile, is_selected: bool, on_toggle: EventHandler<()>) -> Element {
    rsx! {
        button {
            r#type: "button",
            "aria-pressed": is_selected.to_string(),
            "data-cursor-label": tile.action,
            onclick: move |_| on_toggle.call(()),
            class: "bg-card hairline-ring ring-border aria-pressed:ring-primary focus-visible:ring-ring focus-visible:ring-offset-background flex min-w-0 cursor-pointer flex-col gap-1.5 rounded-lg p-1.5 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) outline-none focus-visible:ring-2 focus-visible:ring-offset-2 active:scale-[0.97] aria-pressed:ring-[1.5px]",
            TileFace { tile }
            span { class: "truncate px-0.5 text-xs font-medium", {tile.name} }
        }
    }
}

/// A board two people share, where a colleague's cursor is drawn with
/// their name, as a word over what it can press, or as a crosshair with
/// its coordinates.
#[component]
pub fn Effect03() -> Element {
    let mut mode = use_signal(|| CursorMode::Name);
    let mut selected_id = use_signal(|| None::<&'static str>);
    let area = use_cursor_area();
    let should_reduce_motion = use_prefers_reduced_motion();
    let hover = use_hover();
    let mut steps = Vec::new();
    for round_mode in ROUND_MODES {
        for (after, beat) in round_of(round_mode) {
            let step = AutoplayStep::new(after, move || {
                if let DemoBeat::Mode(next) = beat {
                    mode.set(next);
                    return;
                }
                if let DemoBeat::Glide(place) = beat {
                    area.glide_to(place.across, place.down);
                    return;
                }
                area.leave();
            });
            steps.push(step);
        }
    }
    let options = AutoplayOptions::new()
        .loop_after(900.0)
        .on_reset(move || area.leave())
        .enabled(!hover.is_hovered());
    let autoplay = use_autoplay(steps, options);
    let is_still = should_reduce_motion();
    let is_autoplaying = autoplay.is_autoplaying();
    let is_hovered = hover.is_hovered();
    let is_demo_stopped = !is_autoplaying && !is_hovered;
    let leaves_demo_cursor = is_demo_stopped && !is_still;
    // Once a person took over, the cursor the demonstration drew goes:
    // their own pointer draws it from now on.
    use_effect(use_reactive!(|leaves_demo_cursor| {
        if leaves_demo_cursor {
            area.leave();
        }
    }));
    use_effect(use_reactive!(|is_still| {
        if is_still {
            area.glide_to(STILL_AT.across, STILL_AT.down);
        }
    }));
    let current_mode = mode();
    let chosen = selected_id();
    let mode_value = mode_value_of(current_mode);

    rsx! {
        div {
            class: "flex w-full max-w-[22rem] flex-col items-center gap-3",
            "data-ndekoui-autoplay": autoplay.mark(),
            onmounted: move |event| autoplay.on_mounted(event),
            div {
                class: "w-full",
                onpointerenter: move |event| hover.starts(event),
                onpointerleave: move |_| hover.ends(),
                CursorArea {
                    handle: area,
                    mode: current_mode,
                    name: "Ines Duarte",
                    color: series_color_of(SeriesSlot::Two),
                    class: "bg-foreground/[0.04] rounded-xl",
                    div { class: "grid grid-cols-2 gap-2 p-2.5",
                        for tile in TILES {
                            BoardTileButton {
                                key: "{tile.id}",
                                tile,
                                is_selected: chosen == Some(tile.id),
                                on_toggle: move |()| {
                                    let current = selected_id();
                                    let next = toggled_selection(current, tile.id);
                                    selected_id.set(next);
                                },
                            }
                        }
                        Input {
                            aria_label: "Comment on the board",
                            placeholder: "Leave a comment",
                            class: "col-span-2",
                        }
                    }
                }
            }
            Segments {
                value: mode_value,
                segments: mode_segments(),
                on_value_change: move |value: String| {
                    let chosen = mode_of(&value);
                    mode.set(chosen);
                },
                label: "Cursor",
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
