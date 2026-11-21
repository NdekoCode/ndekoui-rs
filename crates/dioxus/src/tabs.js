// Reads the tabs of the list marked __MARK__ for the indicator and the
// keys: each tab's box as Base UI's `TabsIndicator` reads it, and whether
// the keys pass over it. It reads them again each time the list or a tab
// changes size and each time the list's tabs change, until Rust closes it.
const list = document.querySelector(`[data-ndekoui-tabs="__MARK__"]`);
if (list) {
  const tabsOf = () => {
    const found = Array.from(list.querySelectorAll('[role="tab"]'));
    return found.filter((tab) => tab.closest('[role="tablist"]') === list);
  };
  const cssSize = (element) => {
    const style = getComputedStyle(element);
    return {
      cssWidth: style.width,
      cssHeight: style.height,
      offsetWidth: element.offsetWidth,
      offsetHeight: element.offsetHeight,
    };
  };
  const cumulativeOffset = (element) => {
    let left = 0;
    let top = 0;
    let current = element;
    while (current) {
      left += current.offsetLeft;
      top += current.offsetTop;
      const parent = current.offsetParent;
      if (parent) {
        left += parent.clientLeft;
        top += parent.clientTop;
      }
      current = parent;
    }
    return [left, top];
  };
  const isLastTraversable = (node) => {
    const name = node.nodeName.toLowerCase();
    return name === "html" || name === "body" || name === "#document";
  };
  const isBetweenTabAndList = (node) => {
    const isElement = node instanceof HTMLElement;
    if (!isElement || node === list) {
      return false;
    }
    return !isLastTraversable(node);
  };
  const layoutOffset = (tab) => {
    const [tabLeft, tabTop] = cumulativeOffset(tab);
    const [listLeft, listTop] = cumulativeOffset(list);
    let left = tabLeft - listLeft - list.clientLeft;
    let top = tabTop - listTop - list.clientTop;
    let node = tab.parentNode;
    while (isBetweenTabAndList(node)) {
      left -= node.scrollLeft;
      top -= node.scrollTop;
      node = node.parentNode;
    }
    return [left, top];
  };
  const isVisible = (element) => {
    const style = getComputedStyle(element);
    const isHidden = style.visibility === "hidden" || style.visibility === "collapse";
    if (!element.isConnected || isHidden) {
      return false;
    }
    if (typeof element.checkVisibility === "function") {
      return element.checkVisibility();
    }
    return style.display !== "none" && style.display !== "contents";
  };
  const isSkipped = (tab) => !isVisible(tab) || tab.matches(":disabled");
  const read = () => {
    const listRect = list.getBoundingClientRect();
    const tabs = tabsOf().map((tab) => {
      const style = getComputedStyle(tab);
      const rect = tab.getBoundingClientRect();
      const [layoutLeft, layoutTop] = layoutOffset(tab);
      return {
        layoutLeft,
        layoutTop,
        rectLeft: rect.left - listRect.left,
        rectTop: rect.top - listRect.top,
        transform: style.transform || "none",
        translate: style.translate || "none",
        size: cssSize(tab),
        isSkipped: isSkipped(tab),
      };
    });
    const reading = {
      size: cssSize(list),
      rectWidth: listRect.width,
      rectHeight: listRect.height,
      scrollLeft: list.scrollLeft,
      scrollTop: list.scrollTop,
      clientLeft: list.clientLeft,
      clientTop: list.clientTop,
      scrollWidth: list.scrollWidth,
      scrollHeight: list.scrollHeight,
    };
    dioxus.send({ tabs, list: reading });
  };
  const sizes = new ResizeObserver(read);
  const observeAll = () => {
    sizes.disconnect();
    sizes.observe(list);
    for (const tab of tabsOf()) {
      sizes.observe(tab);
    }
  };
  const changes = new MutationObserver(observeAll);
  changes.observe(list, { childList: true, subtree: true });
  observeAll();
  await dioxus.recv();
  sizes.disconnect();
  changes.disconnect();
}
