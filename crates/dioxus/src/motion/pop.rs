//! Popping the rows of a list out of the flow, in the page, as motion's
//! `AnimatePresence mode='popLayout'` pops them. While the list renders, a
//! script measures each row that starts leaving and pins it with a rule in
//! a `style` element, as motion does, since the render owns the row's
//! inline style. Dioxus web runs the script at once and writes the render
//! to the page after it, so the script reads the row where it stood. The
//! pin waits for the end of the render, so two lists that pop in the same
//! render, side by side, both measure before either row leaves the flow,
//! as motion measures every popping child before it changes the page. In
//! the next animation frame, the script moves the pin back by as much as
//! popping moved the row.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

/// Where a script takes the mark of the row it reaches.
const MARK_SLOT: &str = "__MARK__";

/// Pins the row marked `__MARK__` where it stands, out of the flow, with
/// motion's default anchors: its left side, or its right one in a
/// right-to-left page, and its top. It measures the row at once and pins it
/// once the running render is done, unless the row came back meanwhile. A
/// row that is not an HTML element, or has no size, as an inline one, stays
/// in the flow.
const POP_OUT: &str = r#"
const mark = "__MARK__";
const element = document.querySelector(`[data-ndekoui-pop="${mark}"]`);
if (!(element instanceof HTMLElement)) {
  return;
}
const computed = getComputedStyle(element);
const width = parseFloat(computed.width);
const height = parseFloat(computed.height);
const hasSize = width && height;
if (!hasSize) {
  return;
}
const parent = element.offsetParent;
let parentWidth = 0;
if (parent instanceof HTMLElement) {
  parentWidth = parent.offsetWidth;
}
const isRtl = computed.direction === "rtl";
const box = { top: element.offsetTop, left: element.offsetLeft };
box.right = parentWidth - width - box.left;
const scaleOf = (node) => {
  if (!(node instanceof HTMLElement)) {
    return [1, 1];
  }
  const rect = node.getBoundingClientRect();
  const scaleX = rect.width / node.offsetWidth;
  const scaleY = rect.height / node.offsetHeight;
  const usableX = scaleX || 1;
  const usableY = scaleY || 1;
  return [usableX, usableY];
};
const parentOf = (node) => {
  const parent = node.parentElement;
  if (parent) {
    return parent;
  }
  return node.parentNode?.host;
};
const pointOf = () => {
  const rect = element.getBoundingClientRect();
  let x = rect.left;
  let y = rect.top;
  let node = parentOf(element);
  while (node) {
    const scrollX = node.scrollLeft;
    const scrollY = node.scrollTop;
    const hasScrolled = scrollX || scrollY;
    if (hasScrolled) {
      const [scaleX, scaleY] = scaleOf(node);
      x += scrollX * scaleX;
      y += scrollY * scaleY;
    }
    const position = getComputedStyle(node).position;
    if (position === "fixed") {
      break;
    }
    node = parentOf(node);
  }
  const [scaleX, scaleY] = scaleOf(element.offsetParent);
  const pointX = x / scaleX;
  const pointY = y / scaleY;
  return [pointX, pointY];
};
const [x, y] = pointOf();
const ruleOf = () => {
  let across = `left:${box.left}`;
  if (isRtl) {
    across = `right:${box.right}`;
  }
  const pin = [
    "position:absolute!important",
    `width:${width}px!important`,
    `height:${height}px!important`,
    `${across}px!important`,
    `top:${box.top}px!important`,
  ];
  const declarations = pin.join(";");
  return `[data-ndekoui-pop="${mark}"]{${declarations}}`;
};
const selector = `style[data-ndekoui-pop-for="${mark}"]`;
let sheet = document.head.querySelector(selector);
if (!sheet) {
  sheet = document.createElement("style");
  sheet.setAttribute("data-ndekoui-pop-for", mark);
  document.head.appendChild(sheet);
}
const pin = () => {
  if (!sheet.isConnected) {
    return;
  }
  sheet.textContent = ruleOf();
  requestAnimationFrame(() => {
    const isStillThere = sheet.isConnected && element.isConnected;
    if (!isStillThere) {
      return;
    }
    const [movedX, movedY] = pointOf();
    const dx = x - movedX;
    const dy = y - movedY;
    const hasStayed = !dx && !dy;
    if (hasStayed) {
      return;
    }
    box.left += dx;
    box.right -= dx;
    box.top += dy;
    sheet.textContent = ruleOf();
  });
};
queueMicrotask(pin);
"#;

/// Puts the row marked `__MARK__` back in the flow.
const POP_BACK: &str = r#"
const selector = `style[data-ndekoui-pop-for="__MARK__"]`;
const sheet = document.head.querySelector(selector);
if (sheet) {
  sheet.remove();
}
"#;

/// The number of the next list that pops its rows.
static NEXT_LIST: AtomicU64 = AtomicU64::new(0);

/// A number for a list that pops its rows, so the marks of two lists stay
/// apart in the page.
pub(super) fn next_list_number() -> u64 {
    NEXT_LIST.fetch_add(1, Ordering::Relaxed)
}

/// The mark of a row a list pops: its list's number and its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PopMark {
    pub(super) list: u64,
    pub(super) row: u64,
}

impl PopMark {
    /// The value of the row's `data-ndekoui-pop` attribute.
    pub(super) fn value(self) -> String {
        let list = self.list;
        let row = self.row;
        format!("{list}-{row}")
    }

    /// Pins the row where it stands, out of the flow. Call it while the
    /// list renders, before the page changes.
    pub(super) fn pop_out(self) {
        self.run(POP_OUT);
    }

    /// Puts the row back in the flow, or forgets its pin once it is gone.
    pub(super) fn pop_back(self) {
        self.run(POP_BACK);
    }

    fn run(self, script: &str) {
        let value = self.value();
        let script = script.replace(MARK_SLOT, &value);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    }
}
