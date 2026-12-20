// Sends the elements of the morph group __GROUP__ to the side that leads
// now, as `morph_frames` of ndekoui-core gives their keyframes. Each element
// says in its mark: its group, its side (`layer` or `source`), whether it
// keeps its size, its shadow and its name.
//
// Ported from motion-dom 14.9.1, MIT License, Copyright (c) 2024 Motion B.V.
const group = "__GROUP__";
const isOpen = __OPEN__;
const isCut = __CUT__;
const milliseconds = __MILLISECONDS__;
const course = __PROGRESS__;
window.__ndekouiMorph ??= { waiting: new Map(), animations: new WeakMap() };
const page = window.__ndekouiMorph;
// Every element of one change asks for the morph: the last one plays it.
const turn = {};
page.waiting.set(group, turn);
await null;
if (page.waiting.get(group) !== turn) {
  return;
}
page.waiting.delete(group);
const query = window.matchMedia("(prefers-reduced-motion: reduce)");
let progress = course;
if (query.matches) {
  progress = [];
}
const boxOf = (element) => {
  const rect = element.getBoundingClientRect();
  return {
    left: rect.left + window.scrollX,
    top: rect.top + window.scrollY,
    width: rect.width,
    height: rect.height,
  };
};
const shadowOf = (text) => {
  if (!text) {
    return null;
  }
  const [x, y, blur, spread, ...color] = text.split(" ");
  return { x: Number(x), y: Number(y), blur: Number(blur), spread: Number(spread), color: color.join(" ") };
};
const memberOf = (element) => {
  const mark = element.getAttribute("data-ndekoui-morph");
  const [, side, size, shadow, ...name] = mark.split("|");
  const animations = page.animations.get(element);
  return {
    element,
    isLayer: side === "layer",
    keepsSize: size === "own",
    shadow: shadowOf(shadow),
    name: name.join("|"),
    isPlaced: animations !== undefined,
    drawn: boxOf(element),
  };
};
// In page order, so an element comes after the one around it.
const found = document.querySelectorAll(`[data-ndekoui-morph^="${group}|"]`);
const members = Array.from(found, memberOf);
for (const member of members) {
  const animations = page.animations.get(member.element) ?? [];
  for (const animation of animations) {
    animation.cancel();
  }
}
for (const member of members) {
  member.layout = boxOf(member.element);
}
for (const member of members) {
  member.leads = member.isLayer === isOpen;
  member.other = members.find((other) => {
    const hasName = member.name !== "" && other.name === member.name;
    const isAcross = other.isLayer !== member.isLayer;
    return hasName && isAcross;
  });
  const around = members.filter((other) => {
    const isOther = other !== member;
    return isOther && other.element.contains(member.element);
  });
  member.parent = around.at(-1);
}
const isCarried = (member) => {
  let around = member.parent;
  while (around) {
    if (around.other) {
      return true;
    }
    around = around.parent;
  }
  return false;
};
const radiusOf = (element) => {
  const value = element.style.borderTopLeftRadius;
  if (!value.endsWith("px")) {
    return null;
  }
  return Number.parseFloat(value);
};
const radiiOf = (from, to) => {
  const first = radiusOf(from.element);
  const last = radiusOf(to.element);
  const hasRadius = first !== null || last !== null;
  if (!hasRadius) {
    return null;
  }
  return { from: first ?? 0, to: last ?? 0 };
};
const plan = (member) => {
  member.isBeside = false;
  member.fade = "still";
  member.movingShadow = null;
  member.radii = null;
  if (!member.other) {
    // An element that leaves keeps its own place.
    member.isBeside = member.leads;
    member.from = member.layout;
    member.to = member.layout;
    return;
  }
  let lead = member.other;
  let follower = member;
  if (member.leads) {
    lead = member;
    follower = member.other;
  }
  let layer = member.other;
  let source = member;
  if (member.isLayer) {
    layer = member;
    source = member.other;
  }
  // A layer that has been placed is drawn where the pair stands.
  let last = source;
  if (layer.isPlaced) {
    last = layer;
  }
  member.to = lead.layout;
  member.from = last.drawn;
  if (lead.keepsSize) {
    member.from = { ...last.drawn, width: lead.layout.width, height: lead.layout.height };
  }
  member.radii = radiiOf(follower, lead);
  member.movingShadow = lead.shadow;
  const fades = !isCut && !isCarried(member);
  if (!fades) {
    return;
  }
  member.fade = "out";
  if (member.leads) {
    member.fade = "in";
  }
};
members.forEach(plan);
const mixed = (from, to, point) => from + (to - from) * point;
const ratio = (length, base) => {
  if (base === 0) {
    return 1;
  }
  return length / base;
};
const mixedBox = (from, to, point) => {
  const left = mixed(from.left, to.left, point);
  const top = mixed(from.top, to.top, point);
  const right = mixed(from.left + from.width, to.left + to.width, point);
  const bottom = mixed(from.top + from.height, to.top + to.height, point);
  return { left, top, width: right - left, height: bottom - top };
};
const targetOf = (member, point) => {
  if (!member.isBeside) {
    return mixedBox(member.from, member.to, point);
  }
  const parent = member.parent;
  if (!parent) {
    return member.layout;
  }
  return {
    ...member.layout,
    left: parent.target.left + member.layout.left - parent.layout.left,
    top: parent.target.top + member.layout.top - parent.layout.top,
  };
};
// What draws one side at its target, once the element around it moved it.
const axisOf = (member, start, length) => {
  const { layout, target, parent } = member;
  let stretch = 1;
  let drawnStart = layout[start];
  if (parent) {
    stretch = ratio(parent.target[length], parent.layout[length]);
    const offset = layout[start] - parent.layout[start];
    drawnStart = parent.target[start] + offset * stretch;
  }
  const drawnLength = layout[length] * stretch;
  const scale = ratio(target[length], drawnLength);
  const drawnCentre = drawnStart + drawnLength * 0.5;
  const targetCentre = target[start] + target[length] * 0.5;
  const translate = ratio(targetCentre - drawnCentre, stretch);
  return { translate, scale };
};
const clamped = (share) => Math.min(Math.max(share, 0), 1);
const opacityOf = (fade, point) => {
  if (fade === "in") {
    const rest = clamped(point / 0.5) - 1;
    return Math.sqrt(1 - rest * rest);
  }
  return 1 - clamped((point - 0.5) / 0.45);
};
const radiusText = (radii, target, point) => {
  const scaled = Math.max(mixed(radii.from, radii.to, point), 0) * 100;
  return `${ratio(scaled, target.width)}% / ${ratio(scaled, target.height)}%`;
};
const shadowText = (shadow, layout, target) => {
  const across = ratio(target.width, layout.width);
  const down = ratio(target.height, layout.height);
  const average = mixed(across, down, 0.5);
  const x = ratio(shadow.x, across);
  const y = ratio(shadow.y, down);
  const blur = ratio(shadow.blur, average);
  const spread = ratio(shadow.spread, average);
  return `${x}px ${y}px ${blur}px ${spread}px ${shadow.color}`;
};
const frameOf = (member, point) => {
  const x = axisOf(member, "left", "width");
  const y = axisOf(member, "top", "height");
  const moved = `translate(${x.translate}px, ${y.translate}px)`;
  const frame = { transform: `${moved} scale(${x.scale}, ${y.scale})`, transformOrigin: "50% 50%" };
  if (member.fade !== "still") {
    frame.opacity = opacityOf(member.fade, point);
  }
  if (member.radii) {
    frame.borderRadius = radiusText(member.radii, member.target, point);
  }
  if (member.movingShadow) {
    frame.boxShadow = shadowText(member.movingShadow, member.layout, member.target);
  }
  return frame;
};
const framesOf = new Map(members.map((member) => [member, []]));
for (const point of progress) {
  for (const member of members) {
    member.target = targetOf(member, point);
    framesOf.get(member).push(frameOf(member, point));
  }
}
const hiddenLook = () => {
  if (isCut) {
    return { pointerEvents: "none", visibility: "hidden" };
  }
  return { pointerEvents: "none", opacity: 0 };
};
for (const member of members) {
  const moves = member.other || isCarried(member);
  if (!moves) {
    continue;
  }
  const animations = [];
  const gaveWay = member.other && !member.leads;
  if (gaveWay) {
    const look = hiddenLook();
    animations.push(member.element.animate([look, look], { duration: 0, fill: "forwards" }));
  }
  const frames = framesOf.get(member);
  if (frames.length > 0) {
    animations.push(member.element.animate(frames, { duration: milliseconds }));
  }
  page.animations.set(member.element, animations);
}
