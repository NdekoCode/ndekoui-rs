// Follows an element's content width, as ndekoui's useIsNarrow reads it,
// and sends each width with the root font size, so `is_narrow` in
// ndekoui-core decides. The script runs in the page, since Dioxus desktop
// and mobile run Rust outside the webview.
const mark = "__MARK__";
const element = document.querySelector(`[data-ndekoui-narrow="${mark}"]`);
if (!element) {
  return;
}

function rootFontSize() {
  const rootStyle = getComputedStyle(document.documentElement);
  return parseFloat(rootStyle.fontSize);
}

function read([entry]) {
  const width = entry.contentRect.width;
  const fontSize = rootFontSize();
  dioxus.send({ width, rootFontSize: fontSize });
}

const observer = new ResizeObserver(read);
observer.observe(element);

while (true) {
  const message = await dioxus.recv();
  const isClosing = message === "close";
  if (isClosing) {
    break;
  }
}
observer.disconnect();
