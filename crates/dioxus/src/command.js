// The page side of the command menu whose label is __LABEL__, as cmdk 1.1.1
// does it in the page: reads an item's text for its value, moves the
// sorted items to the end of their group, scrolls the selected item into
// view, keeps the focus in the input as the selection changes, and keeps
// the list's --cmdk-list-height, until Rust closes it.
const labelId = "__LABEL__";
const groupSelector = '[cmdk-group=""]';
const groupItemsSelector = '[cmdk-group-items=""]';
const groupItemsChildSelector = '[cmdk-group-items=""] > *';
const groupHeadingSelector = '[cmdk-group-heading=""]';
const listSelector = '[cmdk-list=""]';
const sizerSelector = '[cmdk-list-sizer=""]';

// The root, which the hidden label opens.
function rootElement() {
  const label = document.getElementById(labelId);
  return label?.parentElement ?? null;
}

function scrollNearest(element) {
  element.scrollIntoView({ block: "nearest" });
}

// The selected item, with its group's heading when it is the group's
// first item, as cmdk's scrollSelectedIntoView.
function scrollIntoView(id) {
  const item = document.getElementById(id);
  if (!item) {
    return;
  }
  const parent = item.parentElement;
  const isFirst = parent !== null && parent.firstChild === item;
  if (isFirst) {
    const group = item.closest(groupSelector);
    const heading = group?.querySelector(groupHeadingSelector);
    heading?.scrollIntoView({ block: "nearest" });
  }
  scrollNearest(item);
}

// Moves the focus to the input when the input or the root has it, as cmdk
// does as the selection changes.
function keepFocus(inputId, listId) {
  const active = document.activeElement;
  if (!active) {
    return;
  }
  const inInput = active.hasAttribute("cmdk-input");
  const inRoot = active.hasAttribute("cmdk-root");
  const keeps = inInput || inRoot;
  if (!keeps) {
    return;
  }
  const input = document.getElementById(inputId);
  const target = input ?? document.getElementById(listId);
  target?.focus();
}

// Moves each item, best first, to the end of its group or of the list, as
// cmdk's sort.
function sort(ids) {
  const root = rootElement();
  const sizer = root?.querySelector(sizerSelector);
  if (!sizer) {
    return;
  }
  for (const id of ids) {
    const item = document.getElementById(id);
    if (!item) {
      continue;
    }
    const container = item.closest(groupItemsSelector);
    const parent = container ?? sizer;
    const isChild = item.parentElement === parent;
    let moved = item;
    if (!isChild) {
      moved = item.closest(groupItemsChildSelector);
    }
    if (moved) {
      parent.appendChild(moved);
    }
  }
}

function readText(id) {
  const item = document.getElementById(id);
  const text = item?.textContent ?? "";
  dioxus.send({ m: "text", id, text: text.trim() });
}

let observer = null;
let frame = 0;

// Keeps the list's --cmdk-list-height at its content's height, a frame
// after each change.
function followHeight() {
  const root = rootElement();
  const list = root?.querySelector(listSelector);
  const sizer = list?.querySelector(sizerSelector);
  if (!sizer) {
    return;
  }
  observer = new ResizeObserver(() => {
    frame = requestAnimationFrame(() => {
      const height = sizer.offsetHeight;
      list.style.setProperty("--cmdk-list-height", `${height.toFixed(1)}px`);
    });
  });
  observer.observe(sizer);
}

followHeight();
for (;;) {
  const message = await dioxus.recv();
  if (message.t === "stop") {
    break;
  }
  if (message.t === "text") {
    readText(message.id);
    continue;
  }
  if (message.t === "sort") {
    sort(message.ids);
    continue;
  }
  if (message.t === "selected") {
    keepFocus(message.inputId, message.listId);
    if (message.scrolls) {
      scrollIntoView(message.id);
    }
  }
}
cancelAnimationFrame(frame);
observer?.disconnect();
