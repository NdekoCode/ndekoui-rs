// The collapsible panel marked __MARK__: reads its motion and size for each
// pass of the panel's layout effect, holds styles for a moment as a pass
// asks, writes `hidden="until-found"`, and tells Rust when find-in-page
// reveals the panel, until Rust closes it. It finds the panel again on each
// request, since the panel leaves the page and comes back as it closes and
// opens.
const selector = `[data-ndekoui-transition="__MARK__"]`;
const startingStyle = "data-starting-style";
const layoutProperties = ["justify-content", "align-items", "align-content", "justify-items"];
let panel = null;
let restoreLayout = null;
let restorePending = null;
let revealTimeout = -1;
let revealFrame = -1;

// Sets an inline style property, and returns what puts back the earlier
// value and priority.
const setTemporaryStyle = (element, property, value) => {
  const previousValue = element.style.getPropertyValue(property);
  const previousPriority = element.style.getPropertyPriority(property);
  element.style.setProperty(property, value);
  return () => {
    if (previousValue === "") {
      element.style.removeProperty(property);
      return;
    }
    element.style.setProperty(property, previousValue, previousPriority);
  };
};

// Resets the alignments that skew a measure of the scroll size until the
// next frame, and returns what puts them back at once.
const resetLayoutStyles = (element) => {
  const originals = layoutProperties.map((property) => [property, element.style.getPropertyValue(property)]);
  for (const property of layoutProperties) {
    element.style.setProperty(property, "initial", "important");
  }
  const restore = () => {
    for (const [property, value] of originals) {
      if (value === "") {
        element.style.removeProperty(property);
        continue;
      }
      element.style.setProperty(property, value);
    }
  };
  const frame = requestAnimationFrame(restore);
  return () => {
    cancelAnimationFrame(frame);
    restore();
  };
};

// Keeps the undoing of a zero duration until the panel next closes, undoing
// any earlier one.
const keepPending = (restore) => {
  runPending();
  restorePending = restore;
};

const runPending = () => {
  const restore = restorePending;
  restorePending = null;
  restore?.();
};

const runLayoutRestore = () => {
  const restore = restoreLayout;
  restoreLayout = null;
  restore?.();
};

const sizeOf = (element) => ({ height: element.scrollHeight, width: element.scrollWidth });

// Find-in-page has removed `hidden` and measures the match in this task, so
// the starting look goes at once. Whether the opening happened is read in a
// task, after the page has the render, and the panel is hidden again in a
// frame.
const onBeforeMatch = (event) => {
  const element = event.currentTarget;
  const hadStartingStyle = element.hasAttribute(startingStyle);
  element.removeAttribute(startingStyle);
  dioxus.send({ kind: "match" });
  clearTimeout(revealTimeout);
  revealTimeout = setTimeout(() => {
    if (element.hasAttribute("data-open")) {
      return;
    }
    revealFrame = requestAnimationFrame(() => {
      if (element.hasAttribute("data-open")) {
        return;
      }
      dioxus.send({ kind: "reverted" });
      if (hadStartingStyle) {
        element.setAttribute(startingStyle, "");
      }
      element.setAttribute("hidden", "until-found");
    });
  }, 0);
};

const current = () => {
  const found = document.querySelector(selector);
  if (found === panel) {
    return panel;
  }
  panel?.removeEventListener("beforematch", onBeforeMatch);
  panel = found;
  panel?.addEventListener("beforematch", onBeforeMatch);
  return panel;
};

for (;;) {
  const request = await dioxus.recv();
  if (request.kind === "close") {
    break;
  }
  const element = current();
  if (!element) {
    continue;
  }
  if (request.kind === "read") {
    runLayoutRestore();
    if (request.closing) {
      runPending();
    }
    const style = getComputedStyle(element);
    dioxus.send({
      kind: "reading",
      number: request.number,
      animation_name: style.animationName,
      animation_duration: style.animationDuration,
      transition_duration: style.transitionDuration,
      ...sizeOf(element),
    });
    continue;
  }
  if (request.kind === "open_with_transition") {
    restoreLayout = resetLayoutStyles(element);
    dioxus.send({ kind: "measured", number: request.number, ...sizeOf(element) });
    if (request.skips) {
      keepPending(setTemporaryStyle(element, "transition-duration", "0s"));
    }
    continue;
  }
  if (request.kind === "open_with_animation") {
    const restoreName = setTemporaryStyle(element, "animation-name", "none");
    if (request.skips) {
      keepPending(setTemporaryStyle(element, "animation-duration", "0s"));
    }
    restoreName();
    continue;
  }
  if (request.kind === "restart_animation") {
    const restoreName = setTemporaryStyle(element, "animation-name", "none");
    restoreName();
    continue;
  }
  if (request.kind === "hidden_until_found") {
    element.setAttribute("hidden", "until-found");
  }
}
runLayoutRestore();
runPending();
clearTimeout(revealTimeout);
cancelAnimationFrame(revealFrame);
panel?.removeEventListener("beforematch", onBeforeMatch);
