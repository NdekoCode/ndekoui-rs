use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfettiShape {
    Square,
    Circle,
    Ribbon,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfettiOptions {
    pub particle_count: u32,
    pub origin: Option<String>,
    pub angle: f64,
    pub spread: f64,
    pub velocity: f64,
    pub decay: f64,
    pub gravity: f64,
    pub drift: f64,
    pub duration: f64,
    pub colors: &'static [&'static str],
    pub shapes: &'static [ConfettiShape],
    pub scalar: f64,
}

impl Default for ConfettiOptions {
    fn default() -> Self {
        Self {
            particle_count: 60,
            origin: None,
            angle: 90.0,
            spread: 60.0,
            velocity: 32.0,
            decay: 0.9,
            gravity: 1.0,
            drift: 0.0,
            duration: 3000.0,
            colors: DEFAULT_COLORS,
            shapes: DEFAULT_SHAPES,
            scalar: 1.0,
        }
    }
}

const DEFAULT_COLORS: &[&str] = &[
    "var(--primary)",
    "var(--primary-ink)",
    "var(--muted-foreground)",
];

const DEFAULT_SHAPES: &[ConfettiShape] = &[
    ConfettiShape::Ribbon,
    ConfettiShape::Square,
    ConfettiShape::Circle,
];

type Settings = (
    u32,
    Option<String>,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    f64,
    &'static [&'static str],
    Vec<&'static str>,
    f64,
);

const CONFETTI_JS: &str = r#"
const FRAME_MS = 1000 / 60;
const MAX_STEP_MS = 50;
const FADE_SHARE = 0.35;
const STILL_LIFETIME_MS = 900;
const STILL_SCATTER = 80;
const STILL_SHARE = 0.4;
const MAX_PIXEL_RATIO = 2;
const TOKEN_PATTERN = /^var\((--[\w-]+)\)$/;
const STAGE_STYLE =
  "position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:100";
function randomBetween(min, max) {
  const span = max - min;
  return min + Math.random() * span;
}
function pickFrom(items) {
  const index = Math.floor(Math.random() * items.length);
  return items[index];
}
function prefersReducedMotion() {
  const query = window.matchMedia("(prefers-reduced-motion: reduce)");
  return query.matches;
}
function resolveColor(color) {
  const match = TOKEN_PATTERN.exec(color.trim());
  if (!match) {
    return color;
  }
  const styles = getComputedStyle(document.documentElement);
  const value = styles.getPropertyValue(match[1]).trim();
  if (!value) {
    return "currentColor";
  }
  return value;
}
function originPointOf(origin) {
  const width = window.innerWidth;
  const height = window.innerHeight;
  if (origin === null) {
    return { x: width / 2, y: height / 2 };
  }
  const element = document.querySelector(origin);
  if (!element) {
    return null;
  }
  const box = element.getBoundingClientRect();
  const centreX = box.left + box.width / 2;
  const centreY = box.top + box.height / 2;
  return { x: centreX, y: centreY };
}
function createStage() {
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");
  if (!context) {
    return null;
  }
  canvas.setAttribute("aria-hidden", "true");
  canvas.style.cssText = STAGE_STYLE;
  document.body.append(canvas);
  const created = {
    canvas,
    context,
    particles: [],
    frame: 0,
    lastTime: 0,
    pixelRatio: 1,
    resize: () => {
      const viewport = document.documentElement;
      const screenRatio = window.devicePixelRatio || 1;
      created.pixelRatio = Math.min(screenRatio, MAX_PIXEL_RATIO);
      canvas.width = viewport.clientWidth * created.pixelRatio;
      canvas.height = viewport.clientHeight * created.pixelRatio;
    },
  };
  created.resize();
  window.addEventListener("resize", created.resize);
  return created;
}
function removeStage(current) {
  window.removeEventListener("resize", current.resize);
  cancelAnimationFrame(current.frame);
  current.canvas.remove();
  window.__ndekouiConfetti = null;
}
function moveParticle(particle, steps) {
  const decayOverSteps = particle.decay ** steps;
  particle.speedX *= decayOverSteps;
  particle.speedY *= decayOverSteps;
  particle.wobble += particle.wobbleSpeed * steps;
  particle.flip += particle.flipSpeed * steps;
  particle.rotation += particle.spin * steps;
  const sway = Math.sin(particle.wobble) * 0.6;
  particle.x += (particle.speedX + particle.drift + sway) * steps;
  particle.y += (particle.speedY + particle.fall) * steps;
}
function fadeOf(particle) {
  const progress = particle.age / particle.lifetime;
  if (particle.isStill) {
    const arc = progress * Math.PI;
    return Math.sin(arc);
  }
  const fadeStart = 1 - FADE_SHARE;
  if (progress < fadeStart) {
    return 1;
  }
  const fadeProgress = (progress - fadeStart) / FADE_SHARE;
  return 1 - fadeProgress;
}
function drawShape(context, particle) {
  const size = particle.size;
  const half = size / 2;
  if (particle.shape === "circle") {
    context.beginPath();
    context.arc(0, 0, half, 0, Math.PI * 2);
    context.fill();
    return;
  }
  if (particle.shape === "ribbon") {
    context.fillRect(-size, -half / 2, size * 2, half);
    return;
  }
  context.fillRect(-half, -half, size, size);
}
function drawParticle(context, particle) {
  const fade = fadeOf(particle);
  const turn = Math.cos(particle.flip);
  context.save();
  context.globalAlpha = particle.opacity * fade;
  context.fillStyle = particle.color;
  context.translate(particle.x, particle.y);
  context.rotate(particle.rotation);
  context.scale(1, turn);
  drawShape(context, particle);
  context.restore();
}
function tick(time) {
  const current = window.__ndekouiConfetti;
  if (!current) {
    return;
  }
  const sinceLastFrame = time - current.lastTime;
  const positiveGap = Math.max(sinceLastFrame, 0);
  const elapsed = Math.min(positiveGap, MAX_STEP_MS);
  const steps = elapsed / FRAME_MS;
  current.lastTime = time;
  const { context, canvas, pixelRatio } = current;
  context.setTransform(1, 0, 0, 1, 0, 0);
  context.clearRect(0, 0, canvas.width, canvas.height);
  context.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
  const alive = [];
  for (const particle of current.particles) {
    particle.age += elapsed;
    const isDone = particle.age >= particle.lifetime;
    if (isDone) {
      continue;
    }
    if (!particle.isStill) {
      moveParticle(particle, steps);
    }
    drawParticle(context, particle);
    alive.push(particle);
  }
  current.particles = alive;
  if (alive.length === 0) {
    removeStage(current);
    return;
  }
  current.frame = requestAnimationFrame(tick);
}
function ensureRunning(current) {
  if (current.frame) {
    return;
  }
  current.lastTime = performance.now();
  current.frame = requestAnimationFrame(tick);
}
function flyingParticle(start, settings, colors) {
  const halfSpread = settings.spread / 2;
  const deviation = randomBetween(-halfSpread, halfSpread);
  const launchDegrees = settings.angle + deviation;
  const launch = (launchDegrees * Math.PI) / 180;
  const speedShare = randomBetween(0.45, 1);
  const speed = settings.velocity * speedShare;
  const lifetimeJitter = randomBetween(0.8, 1.1);
  const speedX = Math.cos(launch) * speed;
  const speedY = -Math.sin(launch) * speed;
  const baseSize = randomBetween(5, 9);
  return {
    x: start.x,
    y: start.y,
    speedX,
    speedY,
    fall: settings.gravity * 2.4,
    drift: settings.drift,
    decay: settings.decay,
    rotation: randomBetween(0, Math.PI * 2),
    spin: randomBetween(-0.12, 0.12),
    flip: randomBetween(0, Math.PI * 2),
    flipSpeed: randomBetween(0.08, 0.2),
    wobble: randomBetween(0, Math.PI * 2),
    wobbleSpeed: randomBetween(0.05, 0.12),
    size: baseSize * settings.scalar,
    color: pickFrom(colors),
    shape: pickFrom(settings.shapes),
    opacity: randomBetween(0.75, 1),
    age: 0,
    lifetime: settings.duration * lifetimeJitter,
    isStill: false,
  };
}
function stillParticle(start, settings, colors) {
  const direction = randomBetween(0, Math.PI * 2);
  const distance = randomBetween(8, STILL_SCATTER);
  const offsetX = Math.cos(direction) * distance;
  const offsetY = Math.sin(direction) * distance;
  const baseSize = randomBetween(5, 8);
  return {
    x: start.x + offsetX,
    y: start.y + offsetY,
    speedX: 0,
    speedY: 0,
    fall: 0,
    drift: 0,
    decay: 1,
    rotation: randomBetween(0, Math.PI * 2),
    spin: 0,
    flip: 0,
    flipSpeed: 0,
    wobble: 0,
    wobbleSpeed: 0,
    size: baseSize * settings.scalar,
    color: pickFrom(colors),
    shape: pickFrom(settings.shapes),
    opacity: randomBetween(0.6, 0.9),
    age: 0,
    lifetime: STILL_LIFETIME_MS,
    isStill: true,
  };
}
function createParticle(isStill, start, settings, colors) {
  if (isStill) {
    return stillParticle(start, settings, colors);
  }
  return flyingParticle(start, settings, colors);
}
function particleCountOf(settings, isStill) {
  if (isStill) {
    const fewer = settings.particleCount * STILL_SHARE;
    return Math.round(fewer);
  }
  return settings.particleCount;
}
function confetti(settings) {
  const isStill = prefersReducedMotion();
  const count = particleCountOf(settings, isStill);
  if (count <= 0) {
    return;
  }
  const start = originPointOf(settings.origin);
  if (!start) {
    return;
  }
  const current = window.__ndekouiConfetti ?? createStage();
  if (!current) {
    return;
  }
  window.__ndekouiConfetti = current;
  const colors = settings.colors.map(resolveColor);
  for (let index = 0; index < count; index += 1) {
    const particle = createParticle(isStill, start, settings, colors);
    current.particles.push(particle);
  }
  ensureRunning(current);
}
const [
  particleCount,
  origin,
  angle,
  spread,
  velocity,
  decay,
  gravity,
  drift,
  duration,
  colors,
  shapes,
  scalar,
] = await dioxus.recv();
confetti({
  particleCount,
  origin,
  angle,
  spread,
  velocity,
  decay,
  gravity,
  drift,
  duration,
  colors,
  shapes,
  scalar,
});
"#;

fn name_of(shape: &ConfettiShape) -> &'static str {
    match shape {
        ConfettiShape::Square => "square",
        ConfettiShape::Circle => "circle",
        ConfettiShape::Ribbon => "ribbon",
    }
}

fn settings_of(options: ConfettiOptions) -> Settings {
    let ConfettiOptions {
        particle_count,
        origin,
        angle,
        spread,
        velocity,
        decay,
        gravity,
        drift,
        duration,
        colors,
        shapes,
        scalar,
    } = options;
    let shape_names = shapes.iter().map(name_of).collect();
    (
        particle_count,
        origin,
        angle,
        spread,
        velocity,
        decay,
        gravity,
        drift,
        duration,
        colors,
        shape_names,
        scalar,
    )
}

pub fn confetti(options: ConfettiOptions) {
    let settings = settings_of(options);
    let script = document::eval(CONFETTI_JS);
    let _ = script.send(settings);
}

static NEXT_BUTTON: AtomicU64 = AtomicU64::new(0);

fn next_button_number() -> u64 {
    NEXT_BUTTON.fetch_add(1, Ordering::Relaxed)
}

#[component]
pub fn ConfettiButton(
    #[props(default)] options: ConfettiOptions,
    #[props(default)] variant: ButtonVariant,
    #[props(default)] size: ButtonSize,
    #[props(into)] class: Option<String>,
    #[props(default)] disabled: bool,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let number = use_hook(next_button_number);
    let mut is_mounted = use_signal(|| false);
    let mark = is_mounted().then(|| number.to_string());
    let celebrate = move |event: MouseEvent| {
        if let Some(onclick) = onclick {
            onclick.call(event);
        }
        let own_selector = format!("[data-ndekoui-confetti=\"{number}\"]");
        let options = options.clone();
        let origin = options.origin.or(Some(own_selector));
        confetti(ConfettiOptions { origin, ..options });
    };

    rsx! {
        Button {
            variant,
            size,
            class,
            disabled,
            onclick: celebrate,
            onmounted: move |_| is_mounted.set(true),
            "data-ndekoui-confetti": mark,
            attributes,
            {children}
        }
    }
}
