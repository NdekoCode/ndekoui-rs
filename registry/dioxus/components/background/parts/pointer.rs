//! Where a pointer falls inside a host, followed from the window, as page
//! JavaScript a scene body declares before it uses it.

/// `placeIn`, `centreIn` and `watchPointer`.
///
/// The pointer is followed from the window, as content laid over a
/// background takes the pointer events of its own box, and read once a
/// frame at most. `onMove` gets the place inside the host; `onLeave` is
/// called once when the pointer goes out of it. The function returned
/// ends the watch, and lets go of a pointer that was still over the host.
pub const POINTER_JS: &str = r#"
function placeIn(host, clientX, clientY) {
  const box = host.getBoundingClientRect();
  const isEmpty = box.width === 0 || box.height === 0;
  if (isEmpty) {
    return null;
  }
  const isInsideX = clientX >= box.left && clientX <= box.right;
  const isInsideY = clientY >= box.top && clientY <= box.bottom;
  if (!isInsideX || !isInsideY) {
    return null;
  }
  const scaleX = host.offsetWidth / box.width;
  const scaleY = host.offsetHeight / box.height;
  const x = (clientX - box.left) * scaleX;
  const y = (clientY - box.top) * scaleY;
  return { x, y };
}
function centreIn(host, element) {
  const box = element.getBoundingClientRect();
  const halfWidth = box.width / 2;
  const halfHeight = box.height / 2;
  const centreX = box.left + halfWidth;
  const centreY = box.top + halfHeight;
  return placeIn(host, centreX, centreY);
}
function watchPointer(host, onMove, onLeave) {
  let clientX = 0;
  let clientY = 0;
  let frame = 0;
  let isOver = false;
  function leave() {
    if (!isOver) {
      return;
    }
    isOver = false;
    onLeave();
  }
  function read() {
    frame = 0;
    const place = placeIn(host, clientX, clientY);
    if (!place) {
      leave();
      return;
    }
    isOver = true;
    onMove(place.x, place.y);
  }
  function onPointerMove(event) {
    if (event.pointerType === "touch") {
      return;
    }
    clientX = event.clientX;
    clientY = event.clientY;
    if (frame !== 0) {
      return;
    }
    frame = requestAnimationFrame(read);
  }
  function onPointerGone() {
    cancelAnimationFrame(frame);
    frame = 0;
    leave();
  }
  const root = document.documentElement;
  window.addEventListener("pointermove", onPointerMove, { passive: true });
  root.addEventListener("pointerleave", onPointerGone, { passive: true });
  return () => {
    window.removeEventListener("pointermove", onPointerMove);
    root.removeEventListener("pointerleave", onPointerGone);
    onPointerGone();
  };
}
"#;
