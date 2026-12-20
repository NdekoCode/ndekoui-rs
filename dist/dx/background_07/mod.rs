use dioxus::prelude::*;
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use self::parts::demo_band::DemoBand;
use self::parts::hue::DEFAULT_HUE;
use self::parts::loops::{loops_js, use_scene};
use self::parts::use_cells::CELLS_JS;
use crate::components::button::Button;
use crate::components::chat_motion::Swap;

/// The four lit cells.
const LIT_COUNT: usize = 4;

const DEFAULT_CELL: f64 = 40.0;

const MIN_CELL: f64 = 8.0;

const HOST_CLASS: &str =
    "pointer-events-none absolute inset-0 overflow-hidden transition-colors duration-500";

/// A line a hairline wide, moved half a hairline so it lands on whole
/// pixels.
const LINE_STYLE: &str = "stroke-width:var(--hairline, 1px);transform:translate(calc(var(--hairline, 1px) / 2), calc(var(--hairline, 1px) / 2))";

/// A dashed grid draws this many dashes along the side of a cell.
const DASHES_PER_CELL: f64 = 5.0;

const DASH_PARTS: f64 = DASHES_PER_CELL * 2.0;

const FADE_MASK: &str = "[mask-image:radial-gradient(ellipse_at_center,black_30%,transparent_78%)]";

const LIT_FILL: &str = "color-mix(in oklab, currentColor 16%, transparent)";

const LIT_CELL: &str = "absolute top-px left-px opacity-0 transition-opacity duration-700 ease-(--ease-out-strong) will-change-[opacity]";

fn dashes_of(is_dashed: bool, cell: f64) -> Option<String> {
    if !is_dashed {
        return None;
    }
    let dash = cell / DASH_PARTS;
    Some(format!("{dash} {dash}"))
}

fn lit_style_of(side: f64) -> String {
    format!("width:{side}px;height:{side}px;background-color:{LIT_FILL}")
}

/// Counts the cells that cover the host as its box changes, with
/// `CELLS_JS`, puts the four lit cells on their rests, then, unless motion
/// is reduced, has them take turns to fade out and land on a free cell
/// while the host shows. A message is the new lean of the grid, in
/// degrees.
const TRADE_BODY: &str = r#"(host) => {
__HELPERS__
const RESTS = [
  { x: 0.2, y: 0.32 },
  { x: 0.42, y: 0.7 },
  { x: 0.63, y: 0.24 },
  { x: 0.82, y: 0.62 },
];
const FADE_MS = 700;
const REST_MS = 1100;
const EDGE_MARGIN = 0.06;
const PLACE_ROOM = 1 - EDGE_MARGIN * 2;
const PLACE_TRIES = 8;
const RADIANS_PER_DEGREE = Math.PI / 180;
const cell = __CELL__;
const shouldReduceMotion = __REDUCE__;
let skew = __SKEW__;
function cellAt(aim) {
  const width = host.clientWidth;
  const height = host.clientHeight;
  const halfWidth = width / 2;
  const halfHeight = height / 2;
  const x = aim.x * width;
  const y = aim.y * height;
  const radians = skew * RADIANS_PER_DEGREE;
  const lean = Math.tan(radians);
  const leaned = (y - halfHeight) * lean;
  const along = x + halfWidth - leaned;
  const column = Math.floor(along / cell);
  const row = Math.floor(y / cell);
  return { column, row };
}
function put(square, place) {
  const x = place.column * cell;
  const y = place.row * cell;
  square.style.transform = `translate(${x}px, ${y}px)`;
}
function isSamePlace(first, second) {
  const isSameColumn = first.column === second.column;
  const isSameRow = first.row === second.row;
  return isSameColumn && isSameRow;
}
function shareWithinMargin() {
  const share = Math.random() * PLACE_ROOM;
  return EDGE_MARGIN + share;
}
function freePlaceOf(places) {
  let place = { column: 0, row: 0 };
  for (let attempt = 0; attempt < PLACE_TRIES; attempt += 1) {
    const aim = { x: shareWithinMargin(), y: shareWithinMargin() };
    const candidate = cellAt(aim);
    const isTaken = places.some((taken) => isSamePlace(taken, candidate));
    place = candidate;
    if (!isTaken) {
      return place;
    }
  }
  return place;
}
function startTrade() {
  const squares = Array.from(host.querySelectorAll("[data-lit]"));
  const places = [];
  squares.forEach((square, index) => {
    const rest = RESTS[index];
    if (!rest) {
      return;
    }
    const place = cellAt(rest);
    places[index] = place;
    put(square, place);
    square.style.opacity = "1";
  });
  if (shouldReduceMotion) {
    return () => {};
  }
  let turn = 0;
  let timer;
  function land() {
    const square = squares[turn];
    const place = freePlaceOf(places);
    places[turn] = place;
    if (square) {
      put(square, place);
      square.style.opacity = "1";
    }
    turn = (turn + 1) % squares.length;
    timer = setTimeout(leave, REST_MS);
  }
  function leave() {
    const square = squares[turn];
    if (square) {
      square.style.opacity = "0";
    }
    timer = setTimeout(land, FADE_MS);
  }
  function stop() {
    clearTimeout(timer);
    timer = undefined;
    for (const square of squares) {
      square.style.opacity = "1";
    }
    landTransitions(host);
  }
  const stopWatching = watchShowing(host, (isShowing) => {
    if (isShowing) {
      timer = setTimeout(leave, REST_MS);
      return;
    }
    stop();
  });
  return () => {
    stopWatching();
    stop();
  };
}
let stopTrade = () => {};
const stopCells = watchCells(host, cell, ({ columns, rows }) => {
  stopTrade();
  stopTrade = () => {};
  if (columns > 0 && rows > 0) {
    stopTrade = startTrade();
  }
});
return {
  stop() {
    stopCells();
    stopTrade();
  },
  receive(lean) {
    skew = lean;
  },
};
}"#;

fn body_of(cell: f64, should_reduce_motion: bool, first_skew: f64) -> String {
    let loops = loops_js();
    let helpers = format!("{loops}{CELLS_JS}");
    let body = TRADE_BODY.replace("__HELPERS__", &helpers);
    let cell = cell.to_string();
    let body = body.replace("__CELL__", &cell);
    let reduce = should_reduce_motion.to_string();
    let body = body.replace("__REDUCE__", &reduce);
    let skew = first_skew.to_string();
    body.replace("__SKEW__", &skew)
}

fn if_fade(fade: bool) -> &'static str {
    if fade {
        return FADE_MASK;
    }
    ""
}

const DEMO_SKEW: f64 = -14.0;

fn skew_of(is_leaning: bool) -> f64 {
    if is_leaning {
        return DEMO_SKEW;
    }
    0.0
}

fn label_of(is_leaning: bool) -> &'static str {
    if is_leaning {
        return "Level the grid";
    }
    "Tilt the grid"
}

/// A faded grid that tilts and levels on a press, where four lit cells
/// trade places.
#[component]
pub fn Background07() -> Element {
    let mut is_leaning = use_signal(|| false);
    let leaning = is_leaning();
    let label = label_of(leaning);
    rsx! {
        DemoBand {
            title: "A grid where four cells trade places",
            background: rsx! {
                GridPattern { skew: skew_of(leaning), fade: true }
            },
            Button { onclick: move |_| is_leaning.set(!leaning),
                Swap { swap_key: label, "{label}" }
            }
        }
    }
}

/// A grid of hairlines, plain or dashed, that can lean, where four lit
/// cells take turns to fade out and land on another cell. It fills its
/// parent, which must be positioned. Under reduced motion the lit cells
/// rest in place.
#[component]
fn GridPattern(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`.
    /// The lit cells wear it.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// The side of a cell, in pixels.
    #[props(default = DEFAULT_CELL)]
    size: f64,
    /// Dashed lines instead of solid ones.
    #[props(default)]
    dashed: bool,
    /// The lean of the grid, in degrees.
    #[props(default)]
    skew: f64,
    /// Fades the grid out towards its edges.
    #[props(default)]
    fade: bool,
) -> Element {
    let pattern_id = use_id();
    let should_reduce_motion = use_prefers_reduced_motion();
    let cell = MIN_CELL.max(size);
    let inner = cell - 1.0;
    let first_skew = use_hook(|| skew);
    let body = body_of(cell, should_reduce_motion(), first_skew);
    let scene = use_scene(Some(body.clone()));
    // A script that starts again, as when reduced motion changes, gets
    // the skew of the moment once it runs.
    let mut sent = use_hook(|| CopyValue::new(None::<(String, f64)>));
    let wanted = Some((body, skew));
    let has_sent = *sent.peek() == wanted;
    let is_running = scene.has_mounted();
    let should_send = !has_sent && is_running;
    if should_send {
        scene.send(skew);
        sent.set(wanted);
    }
    let caller_class = class.unwrap_or_default();
    let host_class = cn(&[HOST_CLASS, if_fade(fade), &caller_class]);
    let fill = format!("url(#{pattern_id})");
    let line = format!("M{cell} 0H0V{cell}");
    rsx! {
        div {
            aria_hidden: "true",
            style: "color:{hue}",
            class: host_class,
            "data-ndekoui-scene": scene.mark(),
            onmounted: move |event| scene.on_mounted(event),
            div {
                style: "transform:skewX({skew}deg)",
                class: "absolute -inset-x-1/2 inset-y-0 transition-transform duration-500 ease-(--ease-out-strong)",
                svg {
                    "aria-hidden": "true",
                    class: "absolute inset-0 size-full",
                    defs {
                        pattern {
                            id: "{pattern_id}",
                            "width": "{cell}",
                            "height": "{cell}",
                            "patternUnits": "userSpaceOnUse",
                            path {
                                "d": line,
                                "fill": "none",
                                "stroke": "currentColor",
                                "stroke-dasharray": dashes_of(dashed, cell),
                                "shape-rendering": "crispEdges",
                                style: LINE_STYLE,
                                class: "text-border",
                            }
                        }
                    }
                    rect { "width": "100%", "height": "100%", "fill": fill }
                }
                for index in 0..LIT_COUNT {
                    div {
                        key: "{index}",
                        "data-lit": "",
                        style: lit_style_of(inner),
                        class: LIT_CELL,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
