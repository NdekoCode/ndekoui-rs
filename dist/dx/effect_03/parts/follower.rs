pub const FOLLOWER_JS: &str = r#"
function createFollower(count, draw, options) {
  const MAX_ELAPSED_S = 0.05;
  const STEP_S = 1 / 120;
  const values = new Array(count).fill(0);
  const speeds = new Array(count).fill(0);
  const targets = new Array(count).fill(0);
  const precision = options.precision;
  let stiffness = options.stiffness;
  let frame = 0;
  let lastAt = 0;
  function hasArrived() {
    const settledSpeed = precision * Math.sqrt(stiffness) * 2;
    for (let index = 0; index < count; index += 1) {
      const gap = Math.abs(targets[index] - values[index]);
      const speed = Math.abs(speeds[index]);
      if (gap > precision || speed > settledSpeed) {
        return false;
      }
    }
    return true;
  }
  function land() {
    for (let index = 0; index < count; index += 1) {
      values[index] = targets[index];
      speeds[index] = 0;
    }
  }
  function advance(seconds) {
    const damping = 2 * Math.sqrt(stiffness);
    for (let index = 0; index < count; index += 1) {
      const gap = targets[index] - values[index];
      const force = stiffness * gap - damping * speeds[index];
      speeds[index] += force * seconds;
      values[index] += speeds[index] * seconds;
    }
  }
  function tick(now) {
    frame = 0;
    const elapsedMs = now - lastAt;
    lastAt = now;
    let left = Math.min(Math.max(0, elapsedMs / 1000), MAX_ELAPSED_S);
    while (left > 0) {
      const step = Math.min(left, STEP_S);
      advance(step);
      left -= step;
    }
    if (hasArrived()) {
      land();
      draw(values);
      return;
    }
    draw(values);
    frame = requestAnimationFrame(tick);
  }
  function wake() {
    if (frame !== 0) {
      return;
    }
    lastAt = performance.now();
    frame = requestAnimationFrame(tick);
  }
  function aim(next) {
    for (let index = 0; index < count; index += 1) {
      targets[index] = next[index] ?? 0;
    }
  }
  function follow(next) {
    aim(next);
    wake();
  }
  function stop() {
    cancelAnimationFrame(frame);
    frame = 0;
  }
  function place(next) {
    stop();
    aim(next);
    land();
    draw(values);
  }
  function setStiffness(next) {
    stiffness = next;
  }
  return { follow, place, setStiffness, stop };
}
"#;
