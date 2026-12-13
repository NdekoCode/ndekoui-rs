//! A globe of dots that a person turns, drawn with WebGL as the `cobe`
//! library draws ndekoui's: the same shaders, dot map and buffers. cobe is
//! MIT licensed, Copyright (c) 2021 Shu Ding. The globe runs in the page,
//! since Dioxus desktop and mobile run Rust outside the webview.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::document::Eval;
use dioxus::prelude::*;
use ndekoui_dioxus::globe::{
    ARC_FRAGMENT, ARC_VERTEX, DOT_MAP, MARKER_FRAGMENT, MARKER_VERTEX, SPHERE_FRAGMENT,
    SPHERE_VERTEX, radians_of,
};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

/// Latitude, then longitude, in degrees.
pub type GlobeLocation = (f64, f64);

#[derive(Clone, Debug, PartialEq)]
pub struct GlobeMarker {
    pub location: GlobeLocation,
    /// `None` takes the globe's `marker_size`.
    pub size: Option<f64>,
    /// Read to screen readers in the globe's hint.
    pub label: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlobeArc {
    pub from: GlobeLocation,
    pub to: GlobeLocation,
}

const DEFAULT_MARKER_SIZE: f64 = 0.05;

/// Seconds of one turn by itself.
const DEFAULT_TURN_DURATION: f64 = 40.0;

/// Degrees the globe leans towards the viewer when it mounts.
const DEFAULT_TILT: f64 = 15.0;

const ROOT_CLASS: &str = "relative aspect-square w-full max-w-[600px]";

const HOST_CLASS: &str = "focus-visible:outline-ring size-full cursor-grab touch-pan-y rounded-full [contain:layout_paint_size] outline-none focus-visible:outline-2 focus-visible:outline-offset-2 active:cursor-grabbing";

/// What tells the script the globe goes away.
const CLOSE: &str = "close";

/// The messages that hand the script its settings and its focus.
const CONFIGURE: &str = "configure";

const FOCUS: &str = "focus";

/// The globe, as page JavaScript: cobe's renderer, cut to what the globe
/// asks of it (its markers and arcs take the globe's colours, it has no
/// offset or scale of its own), and React's controller, which turns it and
/// asks for frames only while it moves and shows. A `["configure",
/// [markers, arcs, autoRotate, turnDuration, reducedMotion]]` message
/// hands it its markers (`[latitude, longitude, size]`), arcs (`[from
/// latitude, from longitude, to latitude, to longitude]`) and motion; a
/// `["focus", [latitude, longitude]]` message turns it to a place and
/// holds it there, and `["focus", null]` lets go of it. A nudge on its way
/// keeps going when the place is let go, so a release and an arrow key in
/// the same press do not depend on their order.
const GLOBE_JS: &str = r##"
await new Promise(requestAnimationFrame);
const host = document.querySelector(`[data-ndekoui-globe="__MARK__"]`);
if (!host) {
  return;
}
const SPHERE_VERTEX = __SPHERE_VERTEX__;
const SPHERE_FRAGMENT = __SPHERE_FRAGMENT__;
const MARKER_VERTEX = __MARKER_VERTEX__;
const MARKER_FRAGMENT = __MARKER_FRAGMENT__;
const ARC_VERTEX = __ARC_VERTEX__;
const ARC_FRAGMENT = __ARC_FRAGMENT__;
const DOT_MAP = __DOT_MAP__;
const STARTING_TILT = __TILT__;
const MAX_TILT = 0.9;
const GLOW_SHARE = 0.06;
const MAX_PIXEL_RATIO = 2;
const WARM_UP_FRAMES = 8;
const MOMENTUM_DECAY_MS = 420;
const FOCUS_EASE_MS = 240;
const RELEASE_STILL_MS = 80;
const MAX_SPIN = 0.012;
const MIN_SPIN = 0.00002;
const ARRIVED = 0.0005;
const FRAME_CAP_MS = 64;
const NUDGE_TURN = 0.35;
const NUDGE_TILT = 0.15;
const FULL_TURN = Math.PI * 2;
const THREE_QUARTER_TURN = (Math.PI * 3) / 2;
const MAP_SAMPLES = 16000;
const MAP_BRIGHTNESS = 0.65;
const MAP_BASE_BRIGHTNESS = 0;
const DIFFUSE = 1.2;
const OPACITY = 1;
const SCALE = 1;
const ARC_WIDTH = 0.6;
const ARC_HEIGHT = 0.25;
const MARKER_ELEVATION = 0;
const ARC_SEGMENTS = 32;
const ARC_VERTICES = 66;
const MARKER_STRIDE = 32;
const ARC_STRIDE = 48;
const QUAD = [-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1];
const REVEAL_TRANSITION = "opacity 600ms cubic-bezier(0.23, 1, 0.32, 1)";
const DEFAULT_COLORS = {
  dark: 0,
  base: [1, 1, 1],
  marker: [0.4, 0.4, 0.95],
  arc: [0.3, 0.6, 1],
  glow: [1, 1, 1],
};
const KEY_NUDGES = {
  ArrowLeft: [-NUDGE_TURN, 0],
  ArrowRight: [NUDGE_TURN, 0],
  ArrowUp: [0, -NUDGE_TILT],
  ArrowDown: [0, NUDGE_TILT],
};
function clamp(value, min, max) {
  const atLeastMin = Math.max(value, min);
  return Math.min(atLeastMin, max);
}
function radiansOf(degrees) {
  return (degrees * Math.PI) / 180;
}
function anglesOf([latitude, longitude]) {
  const longitudeAngle = radiansOf(longitude);
  const latitudeAngle = radiansOf(latitude);
  const phi = THREE_QUARTER_TURN - longitudeAngle;
  const theta = clamp(latitudeAngle, -MAX_TILT, MAX_TILT);
  return { phi, theta };
}
function nearestTurnOf(target, current) {
  const difference = target - current;
  const turns = Math.round(difference / FULL_TURN);
  const wrapped = difference - FULL_TURN * turns;
  return current + wrapped;
}
function followFactorOf(elapsed, timeConstant) {
  const remaining = Math.exp(-elapsed / timeConstant);
  return 1 - remaining;
}
function rgbOfColor(color, probe) {
  probe.clearRect(0, 0, 1, 1);
  probe.fillStyle = "#000";
  probe.fillStyle = color;
  probe.fillRect(0, 0, 1, 1);
  const [red, green, blue] = probe.getImageData(0, 0, 1, 1).data;
  return [red / 255, green / 255, blue / 255];
}
function mixRgb(from, to, share) {
  const red = from[0] + (to[0] - from[0]) * share;
  const green = from[1] + (to[1] - from[1]) * share;
  const blue = from[2] + (to[2] - from[2]) * share;
  return [red, green, blue];
}
function luminanceOf([red, green, blue]) {
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}
function tokenRgbOf(styles, token, probe) {
  const value = styles.getPropertyValue(token);
  const color = value.trim();
  return rgbOfColor(color, probe);
}
function createColorProbe() {
  const probe = document.createElement("canvas");
  probe.width = 1;
  probe.height = 1;
  return probe.getContext("2d", { willReadFrequently: true });
}
function themeColorsOf(element) {
  const probe = createColorProbe();
  if (!probe) {
    return null;
  }
  const styles = getComputedStyle(element);
  const background = tokenRgbOf(styles, "--background", probe);
  const foreground = tokenRgbOf(styles, "--foreground", probe);
  const card = tokenRgbOf(styles, "--card", probe);
  const primary = tokenRgbOf(styles, "--primary", probe);
  const glow = mixRgb(background, foreground, GLOW_SHARE);
  const backgroundLuminance = luminanceOf(background);
  const isDarkTheme = backgroundLuminance < 0.5;
  if (isDarkTheme) {
    return { dark: 1, base: foreground, marker: primary, arc: primary, glow };
  }
  return { dark: 0, base: card, marker: primary, arc: primary, glow };
}
function directionOf([latitude, longitude]) {
  const latitudeAngle = (latitude * Math.PI) / 180;
  const longitudeAngle = (longitude * Math.PI) / 180 - Math.PI;
  const ring = Math.cos(latitudeAngle);
  const x = -ring * Math.cos(longitudeAngle);
  const y = Math.sin(latitudeAngle);
  const z = ring * Math.sin(longitudeAngle);
  return [x, y, z];
}
function compileShader(gl, type, source) {
  const shader = gl.createShader(type);
  gl.shaderSource(shader, source);
  gl.compileShader(shader);
  const isCompiled = gl.getShaderParameter(shader, gl.COMPILE_STATUS);
  if (isCompiled) {
    return shader;
  }
  gl.deleteShader(shader);
  return null;
}
function linkProgram(gl, vertexSource, fragmentSource) {
  const vertex = compileShader(gl, gl.VERTEX_SHADER, vertexSource);
  const fragment = compileShader(gl, gl.FRAGMENT_SHADER, fragmentSource);
  if (!vertex || !fragment) {
    return null;
  }
  const program = gl.createProgram();
  gl.attachShader(program, vertex);
  gl.attachShader(program, fragment);
  gl.linkProgram(program);
  const isLinked = gl.getProgramParameter(program, gl.LINK_STATUS);
  if (!isLinked) {
    gl.deleteProgram(program);
    return null;
  }
  gl.deleteShader(vertex);
  gl.deleteShader(fragment);
  return program;
}
function passOf(gl, vertexSource, fragmentSource, uniformNames, attributeNames) {
  const program = linkProgram(gl, vertexSource, fragmentSource);
  if (!program) {
    return null;
  }
  const uniforms = uniformNames.map((name) => gl.getUniformLocation(program, name));
  const attributes = attributeNames.map((name) => gl.getAttribLocation(program, name));
  return { program, uniforms, attributes };
}
function contextOf(canvas) {
  const options = {
    alpha: true,
    stencil: false,
    antialias: true,
    depth: false,
    preserveDrawingBuffer: false,
  };
  const webgl2 = canvas.getContext("webgl2", options);
  if (webgl2) {
    return { gl: webgl2, isWebgl2: true };
  }
  const webgl = canvas.getContext("webgl", options);
  if (!webgl) {
    return null;
  }
  return { gl: webgl, isWebgl2: false };
}
function arcStripOf() {
  const strip = [];
  for (let step = 0; step <= ARC_SEGMENTS; step += 1) {
    const share = step / ARC_SEGMENTS;
    strip.push(share, -1, share, 1);
  }
  return strip;
}
function markerFloatsOf(markers) {
  const floats = new Float32Array(markers.length * 8);
  markers.forEach(([latitude, longitude, size], index) => {
    const direction = directionOf([latitude, longitude]);
    floats.set([...direction, size, 0, 0, 0, 0], index * 8);
  });
  return floats;
}
function arcFloatsOf(arcs) {
  const floats = new Float32Array(arcs.length * 12);
  const height = ARC_HEIGHT + MARKER_ELEVATION;
  const width = 0.005 * ARC_WIDTH;
  arcs.forEach(([fromLatitude, fromLongitude, toLatitude, toLongitude], index) => {
    const from = directionOf([fromLatitude, fromLongitude]);
    const to = directionOf([toLatitude, toLongitude]);
    floats.set([...from, ...to, height, width, 0, 0, 0, 0], index * 12);
  });
  return floats;
}
function createRenderer(canvas, side, pixelRatio, firstColors) {
  const context = contextOf(canvas);
  if (!context) {
    return null;
  }
  const { gl, isWebgl2 } = context;
  let angle = null;
  if (!isWebgl2) {
    angle = gl.getExtension("ANGLE_instanced_arrays");
  }
  let colors = firstColors;
  let markerCount = 0;
  let arcCount = 0;
  function sizeCanvas(nextSide) {
    canvas.width = nextSide * pixelRatio;
    canvas.height = nextSide * pixelRatio;
  }
  sizeCanvas(side);
  const sphere = passOf(gl, SPHERE_VERTEX, SPHERE_FRAGMENT, ["t", "s", "k", "x", "v", "F", "w", "n", "y", "z"], ["a"]);
  if (!sphere) {
    return null;
  }
  const markerPass = passOf(gl, MARKER_VERTEX, MARKER_FRAGMENT, ["i", "j", "b", "k", "r", "v", "s"], ["n", "p", "q", "w", "x"]);
  const arcPass = passOf(gl, ARC_VERTEX, ARC_FRAGMENT, ["y", "z", "g", "h", "x", "M", "A"], ["k", "l", "m", "v", "w", "N", "O"]);
  function upload(buffer, floats, usage) {
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, floats, usage);
  }
  const quad = gl.createBuffer();
  upload(quad, new Float32Array(QUAD), gl.STATIC_DRAW);
  const strip = gl.createBuffer();
  upload(strip, new Float32Array(arcStripOf()), gl.STATIC_DRAW);
  const markerBuffer = gl.createBuffer();
  const arcBuffer = gl.createBuffer();
  function setNearest() {
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.NEAREST);
  }
  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  const black = new Uint8Array([0, 0, 0]);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, 1, 1, 0, gl.RGB, gl.UNSIGNED_BYTE, black);
  setNearest();
  const image = new Image();
  image.onload = () => {
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB, gl.RGB, gl.UNSIGNED_BYTE, image);
    gl.generateMipmap(gl.TEXTURE_2D);
    setNearest();
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, texture);
  };
  image.src = DOT_MAP;
  function setDivisor(location, divisor) {
    if (isWebgl2) {
      gl.vertexAttribDivisor(location, divisor);
      return;
    }
    angle?.vertexAttribDivisorANGLE(location, divisor);
  }
  function feed(location, size, stride, offset, divisor) {
    if (location < 0) {
      return;
    }
    gl.enableVertexAttribArray(location);
    gl.vertexAttribPointer(location, size, gl.FLOAT, false, stride, offset);
    setDivisor(location, divisor);
  }
  function drawInstances(mode, vertices, count) {
    if (isWebgl2) {
      gl.drawArraysInstanced(mode, 0, vertices, count);
      return;
    }
    if (angle) {
      angle.drawArraysInstancedANGLE(mode, 0, vertices, count);
      return;
    }
    for (let index = 0; index < count; index += 1) {
      gl.drawArrays(mode, 0, vertices);
    }
  }
  function drawSphere(phi, theta) {
    const [size, angles, samples, scale, offset, base, glow, lighting, baseBrightness, map] = sphere.uniforms;
    const [position] = sphere.attributes;
    gl.useProgram(sphere.program);
    gl.bindBuffer(gl.ARRAY_BUFFER, quad);
    feed(position, 2, 0, 0, 0);
    gl.uniform2f(size, canvas.width, canvas.height);
    gl.uniform2f(angles, phi, theta);
    gl.uniform1f(samples, MAP_SAMPLES);
    gl.uniform1f(scale, SCALE);
    gl.uniform2f(offset, 0, 0);
    gl.uniform3fv(base, colors.base);
    gl.uniform3fv(glow, colors.glow);
    gl.uniform4f(lighting, MAP_BRIGHTNESS, DIFFUSE, colors.dark, OPACITY);
    gl.uniform1f(baseBrightness, MAP_BASE_BRIGHTNESS);
    gl.uniform1i(map, 0);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.drawArrays(gl.TRIANGLES, 0, 6);
  }
  function drawArcs(phi, theta) {
    if (!arcPass || arcCount === 0) {
      return;
    }
    const [phiAt, thetaAt, size, scale, offset, color, elevation] = arcPass.uniforms;
    const [along, from, to, height, width, ownColor, hasColor] = arcPass.attributes;
    gl.useProgram(arcPass.program);
    gl.bindBuffer(gl.ARRAY_BUFFER, strip);
    feed(along, 2, 0, 0, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, arcBuffer);
    feed(from, 3, ARC_STRIDE, 0, 1);
    feed(to, 3, ARC_STRIDE, 12, 1);
    feed(height, 1, ARC_STRIDE, 24, 1);
    feed(width, 1, ARC_STRIDE, 28, 1);
    feed(ownColor, 3, ARC_STRIDE, 32, 1);
    feed(hasColor, 1, ARC_STRIDE, 44, 1);
    gl.uniform1f(phiAt, phi);
    gl.uniform1f(thetaAt, theta);
    gl.uniform2f(size, canvas.width, canvas.height);
    gl.uniform1f(scale, SCALE);
    gl.uniform2f(offset, 0, 0);
    gl.uniform3fv(color, colors.arc);
    gl.uniform1f(elevation, MARKER_ELEVATION);
    drawInstances(gl.TRIANGLE_STRIP, ARC_VERTICES, arcCount);
  }
  function drawMarkers(phi, theta) {
    if (!markerPass || markerCount === 0) {
      return;
    }
    const [phiAt, thetaAt, size, scale, offset, color, elevation] = markerPass.uniforms;
    const [corner, place, radius, ownColor, hasColor] = markerPass.attributes;
    gl.useProgram(markerPass.program);
    gl.bindBuffer(gl.ARRAY_BUFFER, quad);
    feed(corner, 2, 0, 0, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, markerBuffer);
    feed(place, 3, MARKER_STRIDE, 0, 1);
    feed(radius, 1, MARKER_STRIDE, 12, 1);
    feed(ownColor, 3, MARKER_STRIDE, 16, 1);
    feed(hasColor, 1, MARKER_STRIDE, 28, 1);
    gl.uniform1f(phiAt, phi);
    gl.uniform1f(thetaAt, theta);
    gl.uniform2f(size, canvas.width, canvas.height);
    gl.uniform1f(scale, SCALE);
    gl.uniform2f(offset, 0, 0);
    gl.uniform3fv(color, colors.marker);
    gl.uniform1f(elevation, MARKER_ELEVATION);
    drawInstances(gl.TRIANGLES, 6, markerCount);
  }
  return {
    setMarkers(markers) {
      upload(markerBuffer, markerFloatsOf(markers), gl.DYNAMIC_DRAW);
      markerCount = markers.length;
    },
    setArcs(arcs) {
      upload(arcBuffer, arcFloatsOf(arcs), gl.DYNAMIC_DRAW);
      arcCount = arcs.length;
    },
    setColors(nextColors) {
      colors = nextColors;
    },
    resize: sizeCanvas,
    draw(phi, theta) {
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
      drawSphere(phi, theta);
      drawArcs(phi, theta);
      drawMarkers(phi, theta);
    },
    destroy() {
      image.onload = null;
      gl.deleteBuffer(quad);
      gl.deleteBuffer(strip);
      gl.deleteBuffer(markerBuffer);
      gl.deleteBuffer(arcBuffer);
      gl.deleteProgram(sphere.program);
      if (markerPass) {
        gl.deleteProgram(markerPass.program);
      }
      if (arcPass) {
        gl.deleteProgram(arcPass.program);
      }
    },
  };
}
function sideOf(element) {
  return Math.max(element.clientWidth, 1);
}
function createController(tilt) {
  let autoRotate = true;
  let turnDuration = 40;
  let reducedMotion = false;
  let phi = 0;
  let theta = tilt;
  let spin = 0;
  let focusTarget = null;
  let frameId = 0;
  let lastFrameTime = 0;
  let warmUpLeft = WARM_UP_FRAMES;
  let isRevealed = false;
  let isVisible = true;
  let isHeld = false;
  let activePointer = null;
  let lastPointerX = 0;
  let lastPointerY = 0;
  let lastMoveTime = 0;
  const canvas = document.createElement("canvas");
  canvas.style.width = "100%";
  canvas.style.height = "100%";
  canvas.style.opacity = "0";
  canvas.style.transition = REVEAL_TRANSITION;
  host.append(canvas);
  const screenRatio = window.devicePixelRatio || 1;
  const pixelRatio = Math.min(screenRatio, MAX_PIXEL_RATIO);
  const firstColors = themeColorsOf(host) ?? DEFAULT_COLORS;
  const side = sideOf(host);
  const renderer = createRenderer(canvas, side, pixelRatio, firstColors);
  function draw() {
    renderer?.draw(phi, theta);
  }
  draw();
  function isAutoRotating() {
    const isAllowed = autoRotate && !reducedMotion;
    const isUntouched = activePointer === null && !isHeld;
    const isFree = isUntouched && focusTarget === null;
    return isAllowed && isFree;
  }
  function isFocusing() {
    if (!focusTarget) {
      return false;
    }
    return !focusTarget.hasArrived;
  }
  function isSettling() {
    const isSpinning = Math.abs(spin) > MIN_SPIN;
    const isWarmingUp = warmUpLeft > 0;
    return isSpinning || isFocusing() || isWarmingUp;
  }
  function shouldKeepRendering() {
    if (!isVisible) {
      return false;
    }
    return isAutoRotating() || isSettling();
  }
  function arrive(target) {
    phi = target.phi;
    theta = target.theta;
    target.hasArrived = true;
    if (!target.holds) {
      focusTarget = null;
    }
  }
  function stepFocus(target, elapsed) {
    if (target.hasArrived) {
      return;
    }
    const follow = followFactorOf(elapsed, FOCUS_EASE_MS);
    const phiGap = target.phi - phi;
    const thetaGap = target.theta - theta;
    phi += phiGap * follow;
    theta += thetaGap * follow;
    const phiDistance = Math.abs(phiGap);
    const thetaDistance = Math.abs(thetaGap);
    const hasArrived = phiDistance + thetaDistance < ARRIVED;
    if (hasArrived) {
      arrive(target);
    }
  }
  function step(elapsed) {
    if (activePointer !== null) {
      return;
    }
    if (focusTarget) {
      stepFocus(focusTarget, elapsed);
      return;
    }
    const decay = Math.exp(-elapsed / MOMENTUM_DECAY_MS);
    phi += spin * elapsed;
    spin *= decay;
    if (isAutoRotating()) {
      const turnMs = turnDuration * 1000;
      const autoSpeed = FULL_TURN / turnMs;
      phi += autoSpeed * elapsed;
    }
  }
  function reveal() {
    if (isRevealed) {
      return;
    }
    isRevealed = true;
    canvas.style.opacity = "1";
  }
  function render(time) {
    frameId = 0;
    const sinceLastFrame = time - lastFrameTime;
    const positiveGap = Math.max(sinceLastFrame, 0);
    const elapsed = Math.min(positiveGap, FRAME_CAP_MS);
    lastFrameTime = time;
    step(elapsed);
    draw();
    if (warmUpLeft > 0) {
      warmUpLeft -= 1;
    }
    if (warmUpLeft === 0) {
      reveal();
    }
    if (shouldKeepRendering()) {
      frameId = requestAnimationFrame(render);
    }
  }
  function schedule() {
    if (frameId || !isVisible) {
      return;
    }
    lastFrameTime = performance.now();
    frameId = requestAnimationFrame(render);
  }
  function aim(target) {
    focusTarget = target;
    spin = 0;
    if (reducedMotion) {
      arrive(target);
    }
    schedule();
  }
  function applyTheme() {
    const colors = themeColorsOf(host);
    if (!colors) {
      return;
    }
    renderer?.setColors(colors);
    draw();
    schedule();
  }
  function resize() {
    const nextSide = sideOf(host);
    renderer?.resize(nextSide);
    draw();
    schedule();
  }
  const visibilityObserver = new IntersectionObserver(([entry]) => {
    isVisible = entry.isIntersecting;
    if (isVisible) {
      schedule();
      return;
    }
    cancelAnimationFrame(frameId);
    frameId = 0;
  });
  visibilityObserver.observe(host);
  const sizeObserver = new ResizeObserver(resize);
  sizeObserver.observe(host);
  const themeObserver = new MutationObserver(applyTheme);
  themeObserver.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["class", "style", "data-theme"],
  });
  schedule();
  return {
    configure([markers, arcs, nextAutoRotate, nextTurnDuration, nextReducedMotion]) {
      autoRotate = nextAutoRotate;
      turnDuration = nextTurnDuration;
      reducedMotion = nextReducedMotion;
      renderer?.setMarkers(markers);
      renderer?.setArcs(arcs);
      draw();
      if (reducedMotion) {
        spin = 0;
      }
      schedule();
    },
    focus(location) {
      if (!location) {
        if (focusTarget?.holds) {
          focusTarget = null;
        }
        schedule();
        return;
      }
      const angles = anglesOf(location);
      const targetPhi = nearestTurnOf(angles.phi, phi);
      aim({
        phi: targetPhi,
        theta: angles.theta,
        holds: true,
        hasArrived: false,
      });
    },
    nudge(deltaPhi, deltaTheta) {
      const startPhi = focusTarget?.phi ?? phi;
      const startTheta = focusTarget?.theta ?? theta;
      const tiltedTheta = startTheta + deltaTheta;
      aim({
        phi: startPhi + deltaPhi,
        theta: clamp(tiltedTheta, -MAX_TILT, MAX_TILT),
        holds: false,
        hasArrived: false,
      });
    },
    grab(event) {
      if (activePointer !== null) {
        return;
      }
      activePointer = event.pointerId;
      lastPointerX = event.clientX;
      lastPointerY = event.clientY;
      lastMoveTime = event.timeStamp;
      focusTarget = null;
      spin = 0;
      host.setPointerCapture(event.pointerId);
    },
    drag(event) {
      if (event.pointerId !== activePointer) {
        return;
      }
      const width = sideOf(host);
      const deltaX = event.clientX - lastPointerX;
      const deltaY = event.clientY - lastPointerY;
      const sinceLastMove = event.timeStamp - lastMoveTime;
      const elapsed = Math.max(sinceLastMove, 1);
      const deltaPhi = (deltaX / width) * Math.PI;
      const deltaTheta = (deltaY / width) * Math.PI;
      const tiltedTheta = theta + deltaTheta;
      phi += deltaPhi;
      theta = clamp(tiltedTheta, -MAX_TILT, MAX_TILT);
      const rawVelocity = deltaPhi / elapsed;
      const velocity = clamp(rawVelocity, -MAX_SPIN, MAX_SPIN);
      spin = spin * 0.5 + velocity * 0.5;
      lastPointerX = event.clientX;
      lastPointerY = event.clientY;
      lastMoveTime = event.timeStamp;
      draw();
    },
    release(event) {
      if (event.pointerId !== activePointer) {
        return;
      }
      activePointer = null;
      const stillFor = event.timeStamp - lastMoveTime;
      const wasHeldStill = stillFor > RELEASE_STILL_MS;
      if (wasHeldStill || reducedMotion) {
        spin = 0;
      }
      schedule();
    },
    hold(nextHeld) {
      isHeld = nextHeld;
      schedule();
    },
    destroy() {
      cancelAnimationFrame(frameId);
      visibilityObserver.disconnect();
      sizeObserver.disconnect();
      themeObserver.disconnect();
      renderer?.destroy();
      canvas.remove();
    },
  };
}
const controller = createController(STARTING_TILT);
function grab(event) {
  if (event.button !== 0) {
    return;
  }
  controller.grab(event);
}
function holdForKeyboard() {
  const isKeyboardFocus = host.matches(":focus-visible");
  controller.hold(isKeyboardFocus);
}
function letGo() {
  controller.hold(false);
}
function turnWithKeys(event) {
  const nudge = KEY_NUDGES[event.key];
  if (!nudge) {
    return;
  }
  event.preventDefault();
  controller.nudge(nudge[0], nudge[1]);
}
const listeners = [
  ["pointerdown", grab],
  ["pointermove", controller.drag],
  ["pointerup", controller.release],
  ["pointercancel", controller.release],
  ["keydown", turnWithKeys],
  ["focusin", holdForKeyboard],
  ["focusout", letGo],
];
for (const [type, listener] of listeners) {
  host.addEventListener(type, listener);
}
for (;;) {
  const message = await dioxus.recv();
  if (message === "close") {
    break;
  }
  const [name, value] = message;
  if (name === "configure") {
    controller.configure(value);
  }
  if (name === "focus") {
    controller.focus(value);
  }
}
for (const [type, listener] of listeners) {
  host.removeEventListener(type, listener);
}
controller.destroy();
"##;

/// A marker as the script takes it: latitude, longitude and size.
type ScriptMarker = (f64, f64, f64);

/// An arc as the script takes it: from latitude and longitude, to latitude
/// and longitude.
type ScriptArc = (f64, f64, f64, f64);

/// What the props hand the script: markers, arcs, auto rotation, seconds
/// a turn, reduced motion.
type Settings = (Vec<ScriptMarker>, Vec<ScriptArc>, bool, f64, bool);

/// The number of the next globe on the page.
static NEXT_GLOBE: AtomicU64 = AtomicU64::new(0);

fn next_globe_number() -> u64 {
    NEXT_GLOBE.fetch_add(1, Ordering::Relaxed)
}

/// A JavaScript string literal of `text`.
fn literal_of(text: &str) -> String {
    format!("{text:?}")
}

fn script_of(number: u64, tilt: f64) -> String {
    let mark = number.to_string();
    let starting_tilt = radians_of(tilt);
    let starting_tilt = starting_tilt.to_string();
    let source = GLOBE_JS.replace("__MARK__", &mark);
    let source = source.replace("__TILT__", &starting_tilt);
    let source = source.replace("__SPHERE_VERTEX__", &literal_of(SPHERE_VERTEX));
    let source = source.replace("__SPHERE_FRAGMENT__", &literal_of(SPHERE_FRAGMENT));
    let source = source.replace("__MARKER_VERTEX__", &literal_of(MARKER_VERTEX));
    let source = source.replace("__MARKER_FRAGMENT__", &literal_of(MARKER_FRAGMENT));
    let source = source.replace("__ARC_VERTEX__", &literal_of(ARC_VERTEX));
    let source = source.replace("__ARC_FRAGMENT__", &literal_of(ARC_FRAGMENT));
    source.replace("__DOT_MAP__", &literal_of(DOT_MAP))
}

fn script_marker_of(marker: &GlobeMarker, marker_size: f64) -> ScriptMarker {
    let (latitude, longitude) = marker.location;
    let size = marker.size.unwrap_or(marker_size);
    (latitude, longitude, size)
}

fn script_arc_of(arc: &GlobeArc) -> ScriptArc {
    let (from_latitude, from_longitude) = arc.from;
    let (to_latitude, to_longitude) = arc.to;
    (from_latitude, from_longitude, to_latitude, to_longitude)
}

/// What the globe was told last, so a render tells it only what changed,
/// as React's effects with their dependencies.
#[derive(Clone, Default, PartialEq)]
struct Told {
    settings: Option<Settings>,
    focus: Option<Option<GlobeLocation>>,
}

/// Stops the script the globe runs, if any.
fn stop(mut script: CopyValue<Option<Eval>>) {
    let Ok(mut kept) = script.try_write() else {
        return;
    };
    let running = kept.take();
    let Some(running) = running else {
        return;
    };
    let _ = running.send(CLOSE);
}

/// Tells the script what changed since it was last told.
fn tell(
    script: CopyValue<Option<Eval>>,
    mut told: CopyValue<Told>,
    settings: Settings,
    focus: Option<GlobeLocation>,
) {
    let running = script.peek();
    let Some(running) = &*running else {
        return;
    };
    let mut kept = told.write();
    let has_new_settings = kept.settings.as_ref() != Some(&settings);
    if has_new_settings {
        let _ = running.send((CONFIGURE, &settings));
        kept.settings = Some(settings);
    }
    let has_new_focus = kept.focus != Some(focus);
    if has_new_focus {
        let _ = running.send((FOCUS, focus));
        kept.focus = Some(focus);
    }
}

/// The value of the host's mark, once it has mounted, so the server render
/// matches React's.
fn mark_of(number: u64, has_mounted: bool) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(number.to_string())
}

fn labels_of(markers: &[GlobeMarker]) -> Vec<String> {
    markers
        .iter()
        .filter_map(|marker| marker.label.clone())
        .filter(|label| !label.is_empty())
        .collect()
}

/// A globe of dots a person turns with the pointer or the arrow keys. It
/// turns to `focus` and holds it there, draws `markers` and `arcs` in the
/// theme's primary colour, and turns by itself when nothing holds it and
/// `auto_rotate` lets it. Under reduced motion it jumps where it turns. The
/// canvas is put in on the page, so the server draws its frame and its
/// hint: what to do with it, and the labels of its markers.
#[component]
pub fn Globe(
    #[props(default)] markers: Vec<GlobeMarker>,
    #[props(default)] arcs: Vec<GlobeArc>,
    #[props(default)] focus: Option<GlobeLocation>,
    #[props(default = true)] auto_rotate: bool,
    /// Seconds of one turn by itself.
    #[props(default = DEFAULT_TURN_DURATION)]
    turn_duration: f64,
    /// Degrees the globe leans towards the viewer, read once, when it mounts.
    #[props(default = DEFAULT_TILT)]
    tilt: f64,
    #[props(default = DEFAULT_MARKER_SIZE)] marker_size: f64,
    #[props(into, default = "Globe".to_string())] label: String,
    #[props(into)] class: Option<String>,
) -> Element {
    let number = use_hook(next_globe_number);
    let mut is_mounted = use_signal(|| false);
    let should_reduce_motion = use_prefers_reduced_motion();
    let hint_id = use_id();
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    let mut told = use_hook(|| CopyValue::new(Told::default()));
    use_drop(move || stop(script));
    let has_mounted = is_mounted();
    let has_script = script.peek().is_some();
    // Nothing runs on the server: the host has not mounted there. The tilt
    // is read once, as the script starts.
    let starts = has_mounted && !has_script;
    if starts {
        let source = script_of(number, tilt);
        let started = document::eval(&source);
        script.set(Some(started));
        told.set(Told::default());
    }
    let script_markers: Vec<ScriptMarker> = markers
        .iter()
        .map(|marker| script_marker_of(marker, marker_size))
        .collect();
    let script_arcs: Vec<ScriptArc> = arcs.iter().map(script_arc_of).collect();
    let reduced_motion = should_reduce_motion();
    let settings = (
        script_markers,
        script_arcs,
        auto_rotate,
        turn_duration,
        reduced_motion,
    );
    tell(script, told, settings, focus);
    let caller_class = class.unwrap_or_default();
    let root_class = cn(&[ROOT_CLASS, &caller_class]);
    let mark = mark_of(number, has_mounted);
    let labels = labels_of(&markers);
    let has_labels = !labels.is_empty();

    rsx! {
        div { class: root_class,
            div {
                role: "group",
                "aria-roledescription": "globe",
                aria_label: label,
                aria_describedby: hint_id.clone(),
                tabindex: "0",
                class: HOST_CLASS,
                "data-ndekoui-globe": mark,
                onmounted: move |_| is_mounted.set(true),
            }
            div { id: hint_id, class: "sr-only",
                p { "Drag the globe or use the arrow keys to turn it." }
                if has_labels {
                    ul {
                        for marker_label in labels {
                            li { key: "{marker_label}", "{marker_label}" }
                        }
                    }
                }
            }
        }
    }
}
