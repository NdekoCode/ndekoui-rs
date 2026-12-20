/// A sphere of particles, as page JavaScript a script declares after
/// `VOICE_STATE_JS`: the field moves and draws every frame, which only the
/// page can do without a round trip, since Dioxus desktop and mobile run
/// Rust outside the webview. The simulated voice and the level follower
/// are the same as `speech_envelope` and `level::follow_level`.
///
/// `createField()`, `geometryOf(size)`, `stillFrameOf(state)`,
/// `levelOf(weights, elapsed)`, `stepField(field, frame, step)`,
/// `settleField(field, frame)`, `drawField(pen, geometry, field, frame,
/// palette)` and `followLevel(current, target, step)`.
pub const PARTICLE_FIELD_JS: &str = r#"
const TAU = Math.PI * 2;
const PARTICLE_COUNT = 340;
const GOLDEN_ANGLE = Math.PI * (3 - Math.sqrt(5));
const RADIUS_SHARE = 0.26;
const MIN_DOT = 0.0036;
const DOT_RANGE = 0.0062;
const MIN_SPIN = 0.6;
const SPIN_RANGE = 0.8;
const MIN_STIFFNESS = 260;
const STIFFNESS_RANGE = 440;
const DAMPING = 17;
const MIN_REACH = 0.3;
const REACH_RANGE = 0.7;
const MIN_PUSH = -0.2;
const MAX_PUSH = 0.6;
const DEPTH = 0.3;
const TILT = 0.42;
const ALPHA_BUCKETS = 6;
const MIN_ALPHA = 0.16;
const MAX_ALPHA = 0.8;
const SPIN_SPEED = { idle: 0.14, listening: 0.24, thinking: 1.3, speaking: 0.32 };
const REACH = { idle: 0, listening: 0.8, thinking: 0, speaking: 0.5 };
const BRIGHTNESS = { idle: 0.55, listening: 0.8, thinking: 0.9, speaking: 1 };
const TIGHTEN = 0.18;
const PULSE = 0.07;
const BREATH_HERTZ = 0.2;
const BREATH_DEPTH = 0.035;
const THINKING_INK = 0.35;
const LISTEN_SEED = 0.4;
const SPEAK_SEED = 2.2;
const STILL_LEVEL = 0.6;
const STILL_SECONDS = 0.4;
const STILL_TURN = 0.5;
const ATTACK_S = 0.04;
const RELEASE_S = 0.2;
function noiseAt(index, seed) {
  const angle = index * 12.9898 + seed * 78.233;
  const sine = Math.sin(angle) * 43758.5453;
  return sine - Math.floor(sine);
}
function waveAt(seconds, hertz, offset) {
  const turns = seconds * hertz;
  const angle = turns * TAU + offset;
  const sine = Math.sin(angle);
  return (sine + 1) / 2;
}
function smoothStep(edgeStart, edgeEnd, value) {
  const span = edgeEnd - edgeStart;
  const progress = (value - edgeStart) / span;
  const bounded = Math.min(1, Math.max(0, progress));
  const easing = 3 - 2 * bounded;
  return bounded * bounded * easing;
}
function speechLevelAt(time, seed) {
  const seconds = time / 1000;
  const syllables = waveAt(seconds, 4.7, seed);
  const words = waveAt(seconds, 1.4, seed * 1.9);
  const phrases = waveAt(seconds, 0.31, seed * 0.7);
  const grain = waveAt(seconds, 11.3, seed * 3.1);
  const voiced = smoothStep(0.2, 0.45, phrases);
  const wordShape = 0.35 + words * 0.65;
  const syllableShape = syllables * syllables;
  const texture = 0.85 + grain * 0.15;
  const level = syllableShape * wordShape * voiced * texture;
  return Math.min(1, level * 1.25);
}
function followLevel(current, target, step) {
  const gap = target - current;
  const isRising = gap > 0;
  let constant = RELEASE_S;
  if (isRising) {
    constant = ATTACK_S;
  }
  const amount = 1 - Math.exp(-step / constant);
  return current + gap * amount;
}
function particleAt(index) {
  const share = (index + 0.5) / PARTICLE_COUNT;
  const y = 1 - 2 * share;
  const ring = Math.sqrt(1 - y * y);
  const angle = index * GOLDEN_ANGLE;
  return {
    x: Math.cos(angle) * ring,
    y,
    z: Math.sin(angle) * ring,
    dot: MIN_DOT + noiseAt(index, 1.7) * DOT_RANGE,
    spin: MIN_SPIN + noiseAt(index, 5.1) * SPIN_RANGE,
    reach: MIN_REACH + noiseAt(index, 9.3) * REACH_RANGE,
    stiffness: MIN_STIFFNESS + noiseAt(index, 2.9) * STIFFNESS_RANGE,
  };
}
const PARTICLES = Array.from({ length: PARTICLE_COUNT }, (_, index) => particleAt(index));
function createField() {
  return {
    turns: new Float32Array(PARTICLE_COUNT),
    pushes: new Float32Array(PARTICLE_COUNT),
    speeds: new Float32Array(PARTICLE_COUNT),
    xs: new Float32Array(PARTICLE_COUNT),
    ys: new Float32Array(PARTICLE_COUNT),
    radii: new Float32Array(PARTICLE_COUNT),
    buckets: new Uint8Array(PARTICLE_COUNT),
  };
}
function geometryOf(size) {
  return { size, centre: size / 2, radius: size * RADIUS_SHARE };
}
function stillFrameOf(state) {
  return { weights: oneHotOf(state), level: STILL_LEVEL, seconds: STILL_SECONDS };
}
function levelOf(weights, elapsed) {
  const heard = speechLevelAt(elapsed, LISTEN_SEED);
  const spoken = speechLevelAt(elapsed, SPEAK_SEED);
  return weights.listening * heard + weights.speaking * spoken;
}
function reachOf(frame) {
  const share = blendOf(REACH, frame.weights);
  return share * frame.level;
}
function scaleOf(frame) {
  const breathAngle = frame.seconds * TAU * BREATH_HERTZ;
  const breath = Math.sin(breathAngle) * BREATH_DEPTH;
  const tightened = frame.weights.thinking * TIGHTEN;
  const calmBreath = frame.weights.idle * breath;
  const pulse = frame.weights.speaking * frame.level * PULSE;
  return 1 - tightened + calmBreath + pulse;
}
function inkOf(weights) {
  const thinking = weights.thinking * THINKING_INK;
  return Math.min(1, weights.speaking + thinking);
}
function stepField(field, frame, step) {
  const spin = blendOf(SPIN_SPEED, frame.weights);
  const reach = reachOf(frame);
  for (let index = 0; index < PARTICLE_COUNT; index += 1) {
    const particle = PARTICLES[index];
    field.turns[index] += spin * particle.spin * step;
    const target = reach * particle.reach;
    const pull = particle.stiffness * (target - field.pushes[index]);
    const drag = DAMPING * field.speeds[index];
    field.speeds[index] += (pull - drag) * step;
    field.pushes[index] += field.speeds[index] * step;
  }
}
function settleField(field, frame) {
  const reach = reachOf(frame);
  for (let index = 0; index < PARTICLE_COUNT; index += 1) {
    const particle = PARTICLES[index];
    field.turns[index] = STILL_TURN * particle.spin;
    field.pushes[index] = reach * particle.reach;
    field.speeds[index] = 0;
  }
}
function boundedPush(push) {
  return Math.min(MAX_PUSH, Math.max(MIN_PUSH, push));
}
function bucketOf(depth) {
  const share = (depth + 1) / 2;
  const bucket = Math.floor(share * ALPHA_BUCKETS);
  return Math.min(ALPHA_BUCKETS - 1, bucket);
}
const COS_TILT = Math.cos(TILT);
const SIN_TILT = Math.sin(TILT);
function projectField(field, geometry, frame) {
  const base = geometry.radius * scaleOf(frame);
  for (let index = 0; index < PARTICLE_COUNT; index += 1) {
    const particle = PARTICLES[index];
    const cos = Math.cos(field.turns[index]);
    const sin = Math.sin(field.turns[index]);
    const turnedX = particle.x * cos + particle.z * sin;
    const turnedZ = particle.z * cos - particle.x * sin;
    const tiltedY = particle.y * COS_TILT - turnedZ * SIN_TILT;
    const tiltedZ = particle.y * SIN_TILT + turnedZ * COS_TILT;
    const push = boundedPush(field.pushes[index]);
    const reach = base * (1 + push);
    const lens = 1 / (1 - tiltedZ * DEPTH);
    field.xs[index] = geometry.centre + turnedX * reach * lens;
    field.ys[index] = geometry.centre + tiltedY * reach * lens;
    field.radii[index] = particle.dot * geometry.size * lens;
    field.buckets[index] = bucketOf(tiltedZ);
  }
}
function alphaOfBucket(bucket) {
  const share = (bucket + 0.5) / ALPHA_BUCKETS;
  return MIN_ALPHA + share * (MAX_ALPHA - MIN_ALPHA);
}
function fillBucket(pen, field, bucket, alpha, color) {
  if (alpha < 0.01) {
    return;
  }
  pen.globalAlpha = alpha;
  pen.fillStyle = color;
  pen.beginPath();
  for (let index = 0; index < PARTICLE_COUNT; index += 1) {
    if (field.buckets[index] !== bucket) {
      continue;
    }
    const radius = field.radii[index];
    pen.moveTo(field.xs[index] + radius, field.ys[index]);
    pen.arc(field.xs[index], field.ys[index], radius, 0, TAU);
  }
  pen.fill();
}
function drawField(pen, geometry, field, frame, palette) {
  pen.clearRect(0, 0, geometry.size, geometry.size);
  projectField(field, geometry, frame);
  const brightness = blendOf(BRIGHTNESS, frame.weights);
  const ink = inkOf(frame.weights);
  for (let bucket = 0; bucket < ALPHA_BUCKETS; bucket += 1) {
    const alpha = alphaOfBucket(bucket) * brightness;
    fillBucket(pen, field, bucket, alpha * (1 - ink), palette.foreground);
    fillBucket(pen, field, bucket, alpha * ink, palette.primary);
  }
}
"#;
