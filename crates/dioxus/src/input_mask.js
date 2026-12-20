const mark = "__MARK__";
const input = document.querySelector(`[data-ndekoui-mask="${mark}"]`);
if (!input) {
  return;
}
const TAKEN_KEYS = ["Backspace", "Delete", "End", "PageDown", "PageUp"];
const queue = [];
let isWaiting = false;
let isHovered = false;
let isNotifying = false;

function typesCharacter(event) {
  const isSingleUnit = event.key.length === 1;
  if (!isSingleUnit) {
    return false;
  }
  const isAltGraph = event.ctrlKey && event.altKey;
  const isCommand = event.ctrlKey || event.metaKey;
  return !isCommand || isAltGraph;
}

function takesOver(event) {
  const key = event.key;
  const isTaken = TAKEN_KEYS.includes(key);
  if (isTaken) {
    return true;
  }
  const isHome = key === "Home" && !event.shiftKey;
  if (isHome) {
    return true;
  }
  return typesCharacter(event);
}

function job(kind) {
  return {
    kind,
    key: "",
    shift: false,
    ctrl: false,
    alt: false,
    meta: false,
    pasted: "",
  };
}

function pump() {
  if (isWaiting) {
    return;
  }
  const next = queue.shift();
  if (!next) {
    return;
  }
  isWaiting = true;
  const shown = input.value;
  const begin = input.selectionStart ?? 0;
  const end = input.selectionEnd ?? 0;
  dioxus.send({ ...next, shown, begin, end, isHovered });
}

function push(next) {
  queue.push(next);
  pump();
}

function notify() {
  const init = {
    bubbles: true,
    cancelable: true,
    composed: true,
    inputType: "insertText",
  };
  const event = new InputEvent("input", init);
  isNotifying = true;
  input.dispatchEvent(event);
  isNotifying = false;
}

function show(reply) {
  const hasText = reply.text !== null;
  if (hasText) {
    input.value = reply.text;
  }
  const isFocused = document.activeElement === input;
  const selects = reply.selection !== null && isFocused;
  if (selects) {
    input.setSelectionRange(reply.selection[0], reply.selection[1]);
  }
  if (reply.notifies) {
    notify();
  }
  isWaiting = false;
  pump();
}

function keyDown(event) {
  const isTaken = takesOver(event);
  if (isTaken) {
    event.preventDefault();
  }
  const isUndo = event.key === "Escape" && !event.altKey;
  const isSent = isTaken || isUndo;
  if (!isSent) {
    return;
  }
  const pressed = job("keyDown");
  pressed.key = event.key;
  pressed.shift = event.shiftKey;
  pressed.ctrl = event.ctrlKey;
  pressed.alt = event.altKey;
  pressed.meta = event.metaKey;
  push(pressed);
}

function paste(event) {
  const data = event.clipboardData;
  if (!data) {
    return;
  }
  event.preventDefault();
  const pasted = job("paste");
  pasted.pasted = data.getData("text/plain");
  push(pasted);
}

function inputChanged() {
  if (isNotifying) {
    return;
  }
  push(job("input"));
}

function focusLater() {
  setTimeout(() => push(job("focus")), 0);
}

function clickLater() {
  setTimeout(() => {
    const isFocused = document.activeElement === input;
    if (isFocused) {
      push(job("click"));
    }
  }, 0);
}

function blur() {
  push(job("blur"));
}

function hover() {
  isHovered = true;
}

function leave() {
  isHovered = false;
}

const listening = new AbortController();
const options = { signal: listening.signal };
input.addEventListener("keydown", keyDown, options);
input.addEventListener("paste", paste, options);
input.addEventListener("input", inputChanged, options);
input.addEventListener("focus", focusLater, options);
input.addEventListener("blur", blur, options);
input.addEventListener("click", clickLater, options);
input.addEventListener("mouseenter", hover, options);
input.addEventListener("mouseleave", leave, options);

while (true) {
  const message = await dioxus.recv();
  const isClosing = message === "close";
  if (isClosing) {
    break;
  }
  show(message);
}
listening.abort();
