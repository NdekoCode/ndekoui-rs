let options = await dioxus.recv();
const guardAttribute = "data-base-ui-focus-guard";

function elementOfId(id) {
  if (id === null) {
    return null;
  }
  return document.getElementById(id);
}

function isOutsideEvent(event, container) {
  const related = event.relatedTarget;
  if (!related) {
    return true;
  }
  return !container.contains(related);
}

function isGuard(element) {
  if (!element) {
    return false;
  }
  return element.hasAttribute(guardAttribute);
}

function isTabbable(element) {
  if (element.tabIndex < 0) {
    return false;
  }
  if (element.disabled) {
    return false;
  }
  if (element.closest("[inert]")) {
    return false;
  }
  if (element.matches("input[type=hidden]")) {
    return false;
  }
  const boxes = element.getClientRects();
  return boxes.length > 0;
}

function isNamedRadio(element) {
  const isInput = element instanceof HTMLInputElement;
  if (!isInput) {
    return false;
  }
  const isRadio = element.type === "radio";
  const hasName = element.name !== "";
  return isRadio && hasName;
}

function isSkippedRadio(element, candidates) {
  const isRadio = isNamedRadio(element);
  if (!isRadio) {
    return false;
  }
  const checked = candidates.find((candidate) => {
    const isGroupRadio = isNamedRadio(candidate);
    if (!isGroupRadio) {
      return false;
    }
    const sameName = candidate.name === element.name;
    const sameForm = candidate.form === element.form;
    const sameGroup = sameName && sameForm;
    return sameGroup && candidate.checked;
  });
  if (!checked) {
    return false;
  }
  return checked !== element;
}

function tabbableNear(reference, direction, exclude) {
  const found = document.body.querySelectorAll(options.candidates);
  const candidates = [...found];
  const position = candidates.indexOf(reference);
  if (position === -1) {
    return null;
  }
  const count = candidates.length;
  for (let offset = 1; offset < count; offset += 1) {
    const shifted = position + direction * offset + count;
    const candidate = candidates[shifted % count];
    const isExcluded = exclude !== null && exclude.contains(candidate);
    if (isExcluded) {
      continue;
    }
    if (isGuard(candidate)) {
      continue;
    }
    if (!isTabbable(candidate)) {
      continue;
    }
    if (isSkippedRadio(candidate, candidates)) {
      continue;
    }
    return candidate;
  }
  return reference;
}

function closeAndFocus(guard, direction) {
  dioxus.send({ m: "close" });
  let anchor = elementOfId(options.triggerId);
  if (guard.isConnected) {
    anchor = guard;
  }
  if (!anchor) {
    return;
  }
  const positioner = elementOfId(options.positionerId);
  const target = tabbableNear(anchor, direction, positioner);
  target?.focus();
}

function contentGuard() {
  const popup = elementOfId(options.popupId);
  const previous = popup?.previousElementSibling ?? null;
  if (!isGuard(previous)) {
    return null;
  }
  return previous;
}

function guardFocused(event) {
  const target = event.target;
  const before = elementOfId(options.beforeId);
  if (target === before) {
    closeAndFocus(target, -1);
    return;
  }
  const after = elementOfId(options.afterId);
  if (target !== after) {
    return;
  }
  const positioner = elementOfId(options.positionerId);
  const hasPositioner = positioner !== null;
  const fromOutside = hasPositioner && isOutsideEvent(event, positioner);
  if (!fromOutside) {
    closeAndFocus(target, 1);
    return;
  }
  const guard = contentGuard();
  guard?.focus();
}

document.addEventListener("focusin", guardFocused, true);
for (;;) {
  const message = await dioxus.recv();
  if (message === null) {
    document.removeEventListener("focusin", guardFocused, true);
    return;
  }
  options = message;
}
