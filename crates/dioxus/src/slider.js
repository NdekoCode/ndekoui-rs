// Follows the presses on the slider control marked __MARK__, as Base UI's
// `SliderControl` reads them: on a press it picks the thumb the press moves,
// focuses it and sends where the pointer is with the control's box; then it
// sends each move and the release. Rust computes the values. A message
// `{ focus: index }` focuses a thumb; `{ close: true }` stops the script.
const control = document.querySelector(`[data-ndekoui-slider="__MARK__"]`);
if (control) {
  const vertical = () => control.getAttribute("data-orientation") === "vertical";
  const thumbsOf = () => Array.from(control.querySelectorAll("[data-index]"));
  const inputOf = (thumb) => thumb?.querySelector('input[type="range"]') ?? null;
  const midpointOf = (element) => {
    const rect = element.getBoundingClientRect();
    if (vertical()) {
      return (rect.top + rect.bottom) / 2;
    }
    return (rect.left + rect.right) / 2;
  };
  const parseSize = (value) => {
    const parsed = value != null ? parseFloat(value) : 0;
    return Number.isNaN(parsed) ? 0 : parsed;
  };
  const geometryOf = () => {
    const rect = control.getBoundingClientRect();
    const styles = getComputedStyle(control);
    const start = vertical() ? "Top" : "InlineStart";
    const end = vertical() ? "Bottom" : "InlineEnd";
    return {
      left: rect.left,
      right: rect.right,
      bottom: rect.bottom,
      width: rect.width,
      height: rect.height,
      offset_start: parseSize(styles[`border${start}Width`]) + parseSize(styles[`padding${start}`]),
      offset_end: parseSize(styles[`border${end}Width`]) + parseSize(styles[`padding${end}`]),
      vertical: vertical(),
    };
  };
  const focusThumb = (index, visible) => {
    const input = inputOf(thumbsOf()[index]);
    input?.focus({ preventScroll: true, focusVisible: visible });
  };
  // Base UI's `startPressing`: the pressed thumb, the first of the thumbs
  // stacked at the maximum, or the closest enabled thumb, the last of equals.
  const pickThumb = (thumbs, pressed, x, y) => {
    if (pressed > -1) {
      const values = thumbs.map((thumb) => inputOf(thumb)?.valueAsNumber);
      const max = inputOf(thumbs[pressed])?.max;
      let candidate = pressed;
      if (String(values[pressed]) === max) {
        while (candidate > 0 && String(values[candidate - 1]) === max) {
          candidate -= 1;
        }
      }
      return candidate;
    }
    const pointer = vertical() ? y : x;
    let closest = -1;
    let minDistance;
    thumbs.forEach((thumb, index) => {
      if (inputOf(thumb)?.disabled) {
        return;
      }
      const distance = Math.abs(pointer - midpointOf(thumb));
      if (minDistance === undefined || distance <= minDistance) {
        closest = index;
        minDistance = distance;
      }
    });
    return closest;
  };

  let pressing = false;
  const onMove = (event) => {
    dioxus.send({
      kind: "move",
      x: event.clientX,
      y: event.clientY,
      buttons: event.buttons,
      geometry: geometryOf(),
    });
    if (event.buttons === 0) {
      stop(event);
    }
  };
  const onUp = (event) => {
    dioxus.send({ kind: "up", x: event.clientX, y: event.clientY, buttons: 0, geometry: geometryOf() });
    stop(event);
  };
  const stop = (event) => {
    pressing = false;
    if (event.pointerId != null && control.hasPointerCapture(event.pointerId)) {
      control.releasePointerCapture(event.pointerId);
    }
    document.removeEventListener("pointermove", onMove);
    document.removeEventListener("pointerup", onUp);
    document.removeEventListener("pointercancel", onUp);
  };
  const onDown = (event) => {
    const disabled = control.hasAttribute("data-disabled");
    if (disabled || event.defaultPrevented || event.button !== 0 || pressing) {
      return;
    }
    const thumbs = thumbsOf();
    const pressedThumb = thumbs.findIndex((thumb) => thumb.contains(event.target));
    if (pressedThumb > -1 && inputOf(thumbs[pressedThumb])?.disabled) {
      return;
    }
    let offset = null;
    if (pressedThumb > -1) {
      offset = (vertical() ? event.clientY : event.clientX) - midpointOf(thumbs[pressedThumb]);
    }
    const thumb = pickThumb(thumbs, pressedThumb, event.clientX, event.clientY);
    if (thumb < 0) {
      return;
    }
    if (thumbs[thumb].contains(document.activeElement)) {
      event.preventDefault();
    } else {
      requestAnimationFrame(() => focusThumb(thumb, false));
    }
    pressing = true;
    dioxus.send({
      kind: "down",
      x: event.clientX,
      y: event.clientY,
      buttons: event.buttons,
      thumb,
      offset,
      geometry: geometryOf(),
    });
    if (event.pointerId) {
      control.setPointerCapture(event.pointerId);
    }
    document.addEventListener("pointermove", onMove, { passive: true });
    document.addEventListener("pointerup", onUp);
    document.addEventListener("pointercancel", onUp);
  };
  control.addEventListener("pointerdown", onDown);

  while (true) {
    const message = await dioxus.recv();
    if (message?.close) {
      break;
    }
    if (message?.focus != null) {
      focusThumb(message.focus, false);
    }
  }
  control.removeEventListener("pointerdown", onDown);
  document.removeEventListener("pointermove", onMove);
  document.removeEventListener("pointerup", onUp);
  document.removeEventListener("pointercancel", onUp);
}
return true;
