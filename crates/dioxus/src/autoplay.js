const mark = "__MARK__";
const amount = __AMOUNT__;
const element = document.querySelector(`[data-ndekoui-autoplay="${mark}"]`);
if (!element) {
  return;
}
let isInView = false;

function follow(entries) {
  for (const entry of entries) {
    const isIntersecting = entry.isIntersecting;
    if (isIntersecting === isInView) {
      continue;
    }
    isInView = isIntersecting;
    dioxus.send({ kind: "view", isInView });
  }
}

function takeOverFrom(event) {
  if (event.isTrusted) {
    dioxus.send({ kind: "takeOver", isInView });
  }
}

function takeOverOnKeyboardFocus(event) {
  const target = event.target;
  if (!(target instanceof HTMLElement)) {
    return;
  }
  const isFromPerson = event.isTrusted;
  const isKeyboardFocus = target.matches(":focus-visible");
  if (isFromPerson && isKeyboardFocus) {
    dioxus.send({ kind: "takeOver", isInView });
  }
}

const observer = new IntersectionObserver(follow, { threshold: amount });
observer.observe(element);
element.addEventListener("pointerdown", takeOverFrom, true);
element.addEventListener("keydown", takeOverFrom, true);
element.addEventListener("focusin", takeOverOnKeyboardFocus);

while (true) {
  const message = await dioxus.recv();
  const isClosing = message === "close";
  if (isClosing) {
    break;
  }
}
observer.disconnect();
element.removeEventListener("pointerdown", takeOverFrom, true);
element.removeEventListener("keydown", takeOverFrom, true);
element.removeEventListener("focusin", takeOverOnKeyboardFocus);
