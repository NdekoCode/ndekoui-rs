//! The links and the guides of the graph are drawn on one canvas, and every node is a real button
//! the engine moves with a transform. Frames are asked for only while a layout change is gliding:
//! at rest nothing runs, and a change while the graph is off screen or under reduced motion lands
//! at once.
//!
//! The engine is page JavaScript, since Dioxus desktop and mobile run Rust outside the webview.
//! It measures the stage and asks Rust for the arrangements of that size, which
//! `graph_layouts` computes, so the layouts are written once.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;

use super::data::{GRAPH_LINKS, GRAPH_NODES, NodeKind};
use super::graph_layouts::{Guide, LAYOUT_IDS, LayoutId, StageBox, arrangement_of};

/// The engine. It takes the selector of its section, the nodes as `[id, kind]`, the links as
/// `[accountId, contactId]`, the first layout and every layout. It sends each size it measures
/// and takes `["arrangements", ...]`, `["layout", id, shouldGlide]`,
/// `["highlight", selectedId, previewId]`, `["live", isLive]` and `["dispose"]`.
const ENGINE: &str = r#"
const GLIDE_MS = 900;
const ACCOUNT_STAGGER_MS = 18;
const CONTACT_LAG_MS = 90;
const CONTACT_STAGGER_MS = 14;
const GUIDE_FADE_MS = 450;
const MAX_PIXEL_RATIO = 2;
const GUIDE_REST = 0.01;
const LINK_ALPHA = 0.22;
const GUIDE_ALPHA = 0.1;
const PREVIEW_ALPHA = 0.5;
const SELECTED_ALPHA = 0.9;
const LINK_WIDTH = 1.1;
const PREVIEW_WIDTH = 1.5;
const SELECTED_WIDTH = 1.8;

const [scope, seeds, links, firstLayout, layoutIds] = await dioxus.recv();
await new Promise((resolve) => requestAnimationFrame(resolve));
const root = document.querySelector(scope);
const canvas = root ? root.querySelector("canvas") : null;
const plane = canvas ? canvas.nextElementSibling : null;
const pen = canvas ? canvas.getContext("2d") : null;

async function waitForDispose() {
  while (true) {
    const message = await dioxus.recv();
    if (message[0] === "dispose") {
      return;
    }
  }
}

if (!canvas || !plane || !pen) {
  await waitForDispose();
  return;
}

function clamp01(value) {
  const atLeastZero = Math.max(value, 0);
  return Math.min(atLeastZero, 1);
}

function easeInOut(progress) {
  if (progress < 0.5) {
    return 4 * progress * progress * progress;
  }
  const mirrored = -2 * progress + 2;
  return 1 - (mirrored * mirrored * mirrored) / 2;
}

function levelsOf(layout) {
  const levels = {};
  for (const id of layoutIds) {
    levels[id] = 0;
  }
  levels[layout] = 1;
  return levels;
}

function delayOf(kind, index) {
  if (kind === "account") {
    return index * ACCOUNT_STAGGER_MS;
  }
  return CONTACT_LAG_MS + index * CONTACT_STAGGER_MS;
}

function nodesOf() {
  const nodes = [];
  const counts = { account: 0, contact: 0 };
  for (const [id, kind] of seeds) {
    const element = plane.querySelector(`[data-node="${id}"]`);
    if (!element) {
      continue;
    }
    const index = counts[kind];
    counts[kind] += 1;
    nodes.push({
      id,
      kind,
      element,
      halfWidth: 0,
      halfHeight: 0,
      x: 0,
      y: 0,
      fromX: 0,
      fromY: 0,
      toX: 0,
      toY: 0,
      delay: delayOf(kind, index),
    });
  }
  return nodes;
}

const nodes = nodesOf();
const byId = new Map(nodes.map((node) => [node.id, node]));
const state = {
  stage: { width: 0, height: 0 },
  layout: firstLayout,
  arrangements: new Map(),
  guideLevel: levelsOf(firstLayout),
  guideGoal: levelsOf(firstLayout),
  selectedId: null,
  previewId: null,
  ink: "currentcolor",
  accent: "currentcolor",
  isLive: false,
  isRevealed: false,
  frame: 0,
  startedAt: 0,
  lastTick: 0,
};

function readColors() {
  const style = getComputedStyle(canvas);
  const accent = style.getPropertyValue("--primary").trim();
  state.ink = style.color;
  state.accent = accent || style.color;
}

function place(node) {
  const x = node.x - node.halfWidth;
  const y = node.y - node.halfHeight;
  node.element.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px)`;
}

function strokeGuide(guide) {
  const [kind, values] = guide;
  pen.beginPath();
  if (kind === "ellipse") {
    pen.ellipse(values[0], values[1], values[2], values[3], 0, 0, Math.PI * 2);
  } else {
    pen.moveTo(values[0], values[1]);
    pen.lineTo(values[2], values[3]);
  }
  pen.stroke();
}

function drawGuides() {
  pen.strokeStyle = state.ink;
  pen.lineWidth = 1;
  for (const id of layoutIds) {
    const level = state.guideLevel[id];
    if (level < GUIDE_REST) {
      continue;
    }
    pen.globalAlpha = level * GUIDE_ALPHA;
    const arrangement = state.arrangements.get(id);
    const guides = arrangement ? arrangement.guides : [];
    for (const guide of guides) {
      strokeGuide(guide);
    }
  }
}

function isLinkOf(link, id) {
  if (id === null) {
    return false;
  }
  const isAccount = link[0] === id;
  const isContact = link[1] === id;
  return isAccount || isContact;
}

function strokeLinks(chosen, color, alpha, width) {
  pen.strokeStyle = color;
  pen.globalAlpha = alpha;
  pen.lineWidth = width;
  pen.beginPath();
  for (const link of chosen) {
    const account = byId.get(link[0]);
    const contact = byId.get(link[1]);
    if (!account || !contact) {
      continue;
    }
    pen.moveTo(account.x, account.y);
    pen.lineTo(contact.x, contact.y);
  }
  pen.stroke();
}

function draw() {
  pen.globalAlpha = 1;
  pen.lineCap = "round";
  pen.clearRect(0, 0, state.stage.width, state.stage.height);
  drawGuides();
  const selected = links.filter((link) => isLinkOf(link, state.selectedId));
  const previewed = links.filter((link) => isLinkOf(link, state.previewId));
  const quiet = links.filter((link) => !selected.includes(link));
  strokeLinks(quiet, state.ink, LINK_ALPHA, LINK_WIDTH);
  strokeLinks(previewed, state.accent, PREVIEW_ALPHA, PREVIEW_WIDTH);
  strokeLinks(selected, state.accent, SELECTED_ALPHA, SELECTED_WIDTH);
  pen.globalAlpha = 1;
}

function reveal() {
  if (state.isRevealed) {
    return;
  }
  state.isRevealed = true;
  for (const node of nodes) {
    node.element.style.visibility = "visible";
  }
}

function settle() {
  const arrangement = state.arrangements.get(state.layout);
  for (const node of nodes) {
    const spot = arrangement ? arrangement.places.get(node.id) : undefined;
    if (spot) {
      node.x = spot[0];
      node.y = spot[1];
    }
    node.fromX = node.x;
    node.fromY = node.y;
    node.toX = node.x;
    node.toY = node.y;
    place(node);
  }
  state.guideLevel = { ...state.guideGoal };
  draw();
  if (arrangement) {
    reveal();
  }
}

function measure() {
  const box = canvas.getBoundingClientRect();
  const hasRoom = box.width > 0 && box.height > 0;
  if (!hasRoom) {
    return;
  }
  const devicePixelRatio = window.devicePixelRatio || 1;
  const pixelRatio = Math.min(devicePixelRatio, MAX_PIXEL_RATIO);
  state.stage = { width: box.width, height: box.height };
  canvas.width = Math.round(box.width * pixelRatio);
  canvas.height = Math.round(box.height * pixelRatio);
  pen.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
  for (const node of nodes) {
    node.halfWidth = node.element.offsetWidth / 2;
    node.halfHeight = node.element.offsetHeight / 2;
  }
  dioxus.send([box.width, box.height]);
}

function arrangementsOf(sets) {
  const arrangements = new Map();
  for (const [id, places, guides] of sets) {
    const spots = new Map(places.map(([nodeId, x, y]) => [nodeId, [x, y]]));
    arrangements.set(id, { places: spots, guides });
  }
  return arrangements;
}

function tick(now) {
  const elapsed = now - state.startedAt;
  const sinceLast = Math.max(now - state.lastTick, 0);
  state.lastTick = now;
  let isMoving = false;
  for (const node of nodes) {
    const raw = (elapsed - node.delay) / GLIDE_MS;
    const progress = clamp01(raw);
    const eased = easeInOut(progress);
    node.x = node.fromX + (node.toX - node.fromX) * eased;
    node.y = node.fromY + (node.toY - node.fromY) * eased;
    place(node);
    if (progress < 1) {
      isMoving = true;
    }
  }
  const fadeStep = sinceLast / GUIDE_FADE_MS;
  let isFading = false;
  for (const id of layoutIds) {
    const goal = state.guideGoal[id];
    const level = state.guideLevel[id];
    const gap = goal - level;
    const size = Math.min(Math.abs(gap), fadeStep);
    const next = level + Math.sign(gap) * size;
    const remaining = Math.abs(goal - next);
    const isArrived = remaining <= GUIDE_REST;
    if (isArrived) {
      state.guideLevel[id] = goal;
      continue;
    }
    state.guideLevel[id] = next;
    isFading = true;
  }
  draw();
  if (isMoving || isFading) {
    state.frame = requestAnimationFrame(tick);
    return;
  }
  state.frame = 0;
}

function wake() {
  const isAsleep = state.frame === 0;
  if (!state.isLive || !isAsleep) {
    return;
  }
  const now = performance.now();
  state.lastTick = now;
  state.frame = requestAnimationFrame(tick);
}

function setLayout(layout, shouldGlide) {
  state.layout = layout;
  state.guideGoal = levelsOf(layout);
  const arrangement = state.arrangements.get(layout);
  const wantsGlide = shouldGlide && state.isLive;
  const canGlide = wantsGlide && arrangement !== undefined;
  if (!canGlide) {
    cancelAnimationFrame(state.frame);
    state.frame = 0;
    settle();
    return;
  }
  for (const node of nodes) {
    const spot = arrangement.places.get(node.id);
    node.fromX = node.x;
    node.fromY = node.y;
    node.toX = spot ? spot[0] : node.x;
    node.toY = spot ? spot[1] : node.y;
  }
  state.startedAt = performance.now();
  wake();
}

function setLive(isLive) {
  state.isLive = isLive;
  if (isLive) {
    return;
  }
  cancelAnimationFrame(state.frame);
  state.frame = 0;
  settle();
}

function setHighlight(selectedId, previewId) {
  state.selectedId = selectedId;
  state.previewId = previewId;
  const isRunning = state.frame !== 0;
  if (!isRunning) {
    draw();
  }
}

function onTheme() {
  readColors();
  draw();
}

readColors();
measure();
const sizeObserver = new ResizeObserver(measure);
const themeObserver = new MutationObserver(onTheme);
sizeObserver.observe(canvas);
themeObserver.observe(document.documentElement, {
  attributes: true,
  attributeFilter: ["class", "data-theme"],
});

while (true) {
  const [name, first, second] = await dioxus.recv();
  if (name === "dispose") {
    break;
  }
  if (name === "arrangements") {
    state.arrangements = arrangementsOf(first);
    settle();
    continue;
  }
  if (name === "layout") {
    setLayout(first, second);
    continue;
  }
  if (name === "highlight") {
    setHighlight(first, second);
    continue;
  }
  if (name === "live") {
    setLive(first);
  }
}
cancelAnimationFrame(state.frame);
sizeObserver.disconnect();
themeObserver.disconnect();
"#;

const DISPOSE: (&str,) = ("dispose",);

/// A node as the engine reads it: `[id, kind]`.
type Seed = (&'static str, &'static str);

/// A place of one layout as the engine reads it: `[nodeId, x, y]`.
type Spot = (&'static str, f64, f64);

/// A guide of one layout as the engine reads it: `[kind, [four numbers]]`.
type GuideLine = (&'static str, [f64; 4]);

/// Every layout for one stage size, as the engine reads it: `[layoutId, places, guides]`.
type LayoutSet = (&'static str, Vec<Spot>, Vec<GuideLine>);

fn kind_word_of(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Account => "account",
        NodeKind::Contact => "contact",
    }
}

fn seeds_of() -> Vec<Seed> {
    let seeds = GRAPH_NODES
        .iter()
        .map(|node| (node.id, kind_word_of(node.kind)));
    seeds.collect()
}

fn links_of() -> Vec<(&'static str, &'static str)> {
    let links = GRAPH_LINKS
        .iter()
        .map(|link| (link.account_id, link.contact_id));
    links.collect()
}

fn layout_values() -> Vec<&'static str> {
    let values = LAYOUT_IDS.iter().map(|id| id.value());
    values.collect()
}

fn guide_line_of(guide: &Guide) -> GuideLine {
    match *guide {
        Guide::Ellipse { x, y, rx, ry } => ("ellipse", [x, y, rx, ry]),
        Guide::Line { x1, y1, x2, y2 } => ("line", [x1, y1, x2, y2]),
    }
}

fn layout_set_of(layout: LayoutId, stage: StageBox) -> LayoutSet {
    let arrangement = arrangement_of(layout, stage);
    let places = arrangement
        .places
        .iter()
        .map(|(id, spot)| (*id, spot.x, spot.y));
    let guides = arrangement.guides.iter().map(guide_line_of);
    (layout.value(), places.collect(), guides.collect())
}

fn layout_sets_of(stage: StageBox) -> Vec<LayoutSet> {
    let sets = LAYOUT_IDS
        .iter()
        .map(|layout| layout_set_of(*layout, stage));
    sets.collect()
}

/// Answers each size the engine measures with the arrangements of that size.
async fn answer_stages(mut script: Eval) {
    loop {
        let received = script.recv::<(f64, f64)>().await;
        match received {
            Ok((width, height)) => {
                let stage = StageBox { width, height };
                let sets = layout_sets_of(stage);
                let _ = script.send(("arrangements", sets));
            }
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

/// What the graph tells its engine. The engine starts with the first message, once the page has
/// the graph, and stops with it.
#[derive(Clone, Copy)]
pub struct GraphEngine {
    script: CopyValue<Option<Eval>>,
    scope: CopyValue<String>,
    layout: CopyValue<LayoutId>,
}

impl GraphEngine {
    /// The running engine, started on the first call with the layout drawn now.
    fn running(self) -> Eval {
        let current = *self.script.peek();
        if let Some(script) = current {
            return script;
        }
        let script = document::eval(ENGINE);
        let scope = self.scope.peek().clone();
        let layout = self.layout.peek().value();
        let setup = (scope, seeds_of(), links_of(), layout, layout_values());
        let _ = script.send(setup);
        let mut stored = self.script;
        stored.set(Some(script));
        spawn(answer_stages(script));
        script
    }

    pub fn set_layout(self, layout: LayoutId, should_glide: bool) {
        let script = self.running();
        let _ = script.send(("layout", layout.value(), should_glide));
    }

    pub fn set_highlight(
        self,
        selected_id: Option<&'static str>,
        preview_id: Option<&'static str>,
    ) {
        let script = self.running();
        let _ = script.send(("highlight", selected_id, preview_id));
    }

    pub fn set_live(self, is_live: bool) {
        let script = self.running();
        let _ = script.send(("live", is_live));
    }

    /// Stops the engine, if it runs.
    fn dispose(self) {
        let current = self.script.try_peek();
        let Ok(current) = current else {
            return;
        };
        let Some(script) = *current else {
            return;
        };
        let _ = script.send(DISPOSE);
    }
}

/// The engine of the graph in the section `scope` selects. `layout` is the layout drawn now: the
/// engine starts on it.
pub fn use_graph_engine(scope: String, layout: LayoutId) -> GraphEngine {
    let script = use_hook(|| CopyValue::new(None::<Eval>));
    let scope = use_hook(|| CopyValue::new(scope));
    let mut latest = use_hook(|| CopyValue::new(layout));
    latest.set(layout);
    let engine = GraphEngine {
        script,
        scope,
        layout: latest,
    };
    use_drop(move || engine.dispose());
    engine
}
