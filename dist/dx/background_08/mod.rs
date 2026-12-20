use dioxus::prelude::*;

use self::parts::demo_band::DemoBand;
use self::parts::hue::{DEFAULT_HUE, use_hue_cycle};
use self::parts::math::MATH_JS;
use self::parts::seeded::SEEDED_JS;
use self::parts::stage_canvas::StageCanvas;
use crate::components::button::Button;

/// Where the scene takes how many nodes it lays for the size of the box.
const DENSITY_SLOT: &str = "__DENSITY__";

/// The web, as page JavaScript that builds the scene and gives it back,
/// after `MATH_JS` and `SEEDED_JS`.
///
/// Nodes drift and turn back from the edges, one for a fixed area of the
/// box under a ceiling, since every pair is compared each frame. Two nodes
/// link with a hairline when they come close: the closer they are, the
/// more ink the link takes. The pointer fades in as a node, links to its
/// neighbours in the hue and tugs them a little. A node already in the box
/// keeps its place when the box changes size. The still picture holds the
/// nodes in place, their links drawn.
const NODE_SCENE_JS: &str = r#"
const AREA_PER_NODE = 12000;
const MIN_NODES = 10;
const MAX_NODES = 140;
const LINK_PX = 130;
const LINK_ALPHA = 0.26;
const NODE_ALPHA = 0.7;
const NODE_RADIUS = 1.6;
const MIN_SPEED_PX = 4;
const MAX_SPEED_PX = 10;
const SPEED_SPREAD_PX = MAX_SPEED_PX - MIN_SPEED_PX;
const POINTER_REACH_PX = 190;
const POINTER_ALPHA = 0.5;
const POINTER_PULL_PX = 7;
const POINTER_RADIUS = 2.4;
const PRESENCE_EASE_S = 0.2;
const GONE = 0.01;
const FULL_TURN = Math.PI * 2;
const SEED = 8;
const NO_INKS = { hue: "transparent", line: "transparent" };
function webOf(density) {
  return {
    density: Math.max(0, density),
    isStill: false,
    inks: NO_INKS,
    width: 0,
    height: 0,
    count: 0,
    x: new Float32Array(MAX_NODES),
    y: new Float32Array(MAX_NODES),
    speedX: new Float32Array(MAX_NODES),
    speedY: new Float32Array(MAX_NODES),
    shownX: new Float32Array(MAX_NODES),
    shownY: new Float32Array(MAX_NODES),
    pointer: { x: 0, y: 0 },
    hasPointer: false,
    presence: 0,
    random: randomOf(SEED),
  };
}
function countFor(web) {
  const area = web.width * web.height;
  if (area === 0) {
    return 0;
  }
  const roomy = area / AREA_PER_NODE;
  const exact = roomy * web.density;
  const whole = Math.round(exact);
  return clamp(whole, MIN_NODES, MAX_NODES);
}
function placeNode(web, index) {
  const heading = web.random() * FULL_TURN;
  const spread = web.random() * SPEED_SPREAD_PX;
  const speed = MIN_SPEED_PX + spread;
  web.x[index] = web.random() * web.width;
  web.y[index] = web.random() * web.height;
  web.speedX[index] = Math.cos(heading) * speed;
  web.speedY[index] = Math.sin(heading) * speed;
}
function layWeb(web, surface, isStill) {
  web.width = surface.width;
  web.height = surface.height;
  web.isStill = isStill;
  web.hasPointer = false;
  web.presence = 0;
  const count = countFor(web);
  for (let index = 0; index < count; index += 1) {
    const isNew = index >= web.count;
    if (isNew) {
      placeNode(web, index);
    }
    web.x[index] = clamp(web.x[index], 0, web.width);
    web.y[index] = clamp(web.y[index], 0, web.height);
  }
  web.count = count;
}
function driftAlong(places, speeds, index, extent, seconds) {
  const travel = speeds[index] * seconds;
  const moved = places[index] + travel;
  const isOutside = moved < 0 || moved > extent;
  if (isOutside) {
    speeds[index] = -speeds[index];
  }
  places[index] = clamp(moved, 0, extent);
}
function moveNodes(web, seconds) {
  for (let index = 0; index < web.count; index += 1) {
    driftAlong(web.x, web.speedX, index, web.width, seconds);
    driftAlong(web.y, web.speedY, index, web.height, seconds);
  }
}
function followPointer(web, seconds) {
  const share = shareOf(seconds, PRESENCE_EASE_S);
  const goal = Number(web.hasPointer);
  web.presence = towards(web.presence, goal, share);
}
function nearnessAt(distance) {
  const farness = distance / POINTER_REACH_PX;
  const nearness = 1 - farness;
  return Math.max(0, nearness);
}
function nearnessOf(web, index) {
  const offsetX = web.pointer.x - web.x[index];
  const offsetY = web.pointer.y - web.y[index];
  const distance = Math.hypot(offsetX, offsetY);
  return nearnessAt(distance);
}
function placeShown(web, index) {
  const x = web.x[index];
  const y = web.y[index];
  web.shownX[index] = x;
  web.shownY[index] = y;
  const isPointerGone = web.presence < GONE;
  if (isPointerGone) {
    return;
  }
  const offsetX = web.pointer.x - x;
  const offsetY = web.pointer.y - y;
  const distance = Math.hypot(offsetX, offsetY);
  const nearness = nearnessAt(distance);
  const eased = nearness * nearness;
  const strength = eased * web.presence;
  const wanted = strength * POINTER_PULL_PX;
  const pull = Math.min(distance, wanted);
  const reach = Math.max(distance, 1);
  const share = pull / reach;
  const pulledX = offsetX * share;
  const pulledY = offsetY * share;
  web.shownX[index] = x + pulledX;
  web.shownY[index] = y + pulledY;
}
function strokeLink(pen, fromX, fromY, toX, toY, alpha) {
  pen.globalAlpha = alpha;
  pen.beginPath();
  pen.moveTo(fromX, fromY);
  pen.lineTo(toX, toY);
  pen.stroke();
}
function drawLinkBetween(pen, web, first, second) {
  const offsetX = web.shownX[second] - web.shownX[first];
  const offsetY = web.shownY[second] - web.shownY[first];
  const isFarAcross = Math.abs(offsetX) > LINK_PX;
  const isFarDown = Math.abs(offsetY) > LINK_PX;
  if (isFarAcross || isFarDown) {
    return;
  }
  const distance = Math.hypot(offsetX, offsetY);
  const farness = distance / LINK_PX;
  const nearness = 1 - farness;
  if (nearness <= 0) {
    return;
  }
  const alpha = nearness * LINK_ALPHA;
  strokeLink(
    pen,
    web.shownX[first],
    web.shownY[first],
    web.shownX[second],
    web.shownY[second],
    alpha
  );
}
function drawLinks(pen, web) {
  pen.strokeStyle = web.inks.line;
  for (let first = 0; first < web.count; first += 1) {
    for (let second = first + 1; second < web.count; second += 1) {
      drawLinkBetween(pen, web, first, second);
    }
  }
}
function drawPointer(pen, web) {
  const isPointerGone = web.presence < GONE;
  if (isPointerGone) {
    return;
  }
  const { pointer } = web;
  const fullAlpha = POINTER_ALPHA * web.presence;
  pen.strokeStyle = web.inks.hue;
  for (let index = 0; index < web.count; index += 1) {
    const nearness = nearnessOf(web, index);
    if (nearness > 0) {
      const alpha = nearness * fullAlpha;
      strokeLink(
        pen,
        pointer.x,
        pointer.y,
        web.shownX[index],
        web.shownY[index],
        alpha
      );
    }
  }
  pen.fillStyle = web.inks.hue;
  pen.globalAlpha = web.presence * NODE_ALPHA;
  pen.beginPath();
  pen.arc(pointer.x, pointer.y, POINTER_RADIUS, 0, FULL_TURN);
  pen.fill();
}
function drawNodes(pen, web) {
  pen.fillStyle = web.inks.hue;
  pen.globalAlpha = NODE_ALPHA;
  pen.beginPath();
  for (let index = 0; index < web.count; index += 1) {
    const x = web.shownX[index];
    const y = web.shownY[index];
    const start = x + NODE_RADIUS;
    pen.moveTo(start, y);
    pen.arc(x, y, NODE_RADIUS, 0, FULL_TURN);
  }
  pen.fill();
}
function drawWeb(web, surface) {
  const { pen } = surface;
  wipeSurface(surface);
  for (let index = 0; index < web.count; index += 1) {
    placeShown(web, index);
  }
  pen.lineWidth = 1 / surface.pixelRatio;
  drawLinks(pen, web);
  drawPointer(pen, web);
  drawNodes(pen, web);
}
function stepWeb(web, surface, seconds) {
  if (web.isStill) {
    return AT_REST;
  }
  moveNodes(web, seconds);
  followPointer(web, seconds);
  drawWeb(web, surface);
  return NEXT_FRAME;
}
function createNodeScene(density) {
  const web = webOf(density);
  return {
    ink(inks) {
      web.inks = inks;
    },
    fit(surface, isStill) {
      layWeb(web, surface, isStill);
    },
    draw(surface) {
      drawWeb(web, surface);
    },
    step(surface, seconds) {
      return stepWeb(web, surface, seconds);
    },
    pointerMoved(x, y) {
      web.pointer.x = x;
      web.pointer.y = y;
      web.hasPointer = true;
    },
    pointerLeft() {
      web.hasPointer = false;
    },
  };
}
return createNodeScene(__DENSITY__);
"#;

fn scene_of(density: f64) -> String {
    let count = density.to_string();
    let scene = NODE_SCENE_JS.replace(DENSITY_SLOT, &count);
    format!("{MATH_JS}{SEEDED_JS}{scene}")
}

/// Nodes that link when they come close, with a button that steps the hue.
#[component]
pub fn Background08() -> Element {
    let cycle = use_hue_cycle();
    let hue = cycle.hue();
    rsx! {
        DemoBand {
            title: "Nodes that link when they come close",
            background: rsx! {
                NodeField { hue }
            },
            Button { onclick: move |_| cycle.next_hue(), "Change hue" }
        }
    }
}

/// Nodes that drift on one canvas and link with a hairline when two of
/// them come close: the closer they are, the more ink the link takes. The
/// pointer joins as a node, links to its neighbours in the hue and tugs
/// them a little. It fills its parent, which must be positioned. Under
/// reduced motion the nodes stand still, their links drawn.
#[component]
fn NodeField(
    #[props(into)] class: Option<String>,
    /// Any colour token, such as `var(--primary)` or `var(--series-2)`. The
    /// nodes and the pointer's links wear it.
    #[props(into, default = DEFAULT_HUE.to_string())]
    hue: String,
    /// How many nodes for the size of the box: 1 is the usual count, 2 is
    /// twice as many.
    #[props(default = 1.0)]
    density: f64,
    /// The pointer joins the web. Without it, the nodes only drift.
    #[props(default = true)]
    interactive: bool,
) -> Element {
    let scene = scene_of(density);
    let caller_class = class.unwrap_or_default();
    rsx! {
        StageCanvas {
            scene,
            hue,
            is_interactive: interactive,
            class: caller_class,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
