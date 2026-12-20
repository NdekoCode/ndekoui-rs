use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

const MARK_SLOT: &str = "__MARK__";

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

const POP_BACK: &str = r#"
const selector = `style[data-ndekoui-pop-for="__MARK__"]`;
const sheet = document.head.querySelector(selector);
if (sheet) {
  sheet.remove();
}
"#;

static NEXT_LIST: AtomicU64 = AtomicU64::new(0);

pub(super) fn next_list_number() -> u64 {
    NEXT_LIST.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PopMark {
    pub(super) list: u64,
    pub(super) row: u64,
}

impl PopMark {
    pub(super) fn value(self) -> String {
        let list = self.list;
        let row = self.row;
        format!("{list}-{row}")
    }

    pub(super) fn pop_out(self) {
        self.run(POP_OUT);
    }

    pub(super) fn pop_back(self) {
        self.run(POP_BACK);
    }

    fn run(self, script: &str) {
        let value = self.value();
        let script = script.replace(MARK_SLOT, &value);
        let _ = document::eval(&script);
    }
}
