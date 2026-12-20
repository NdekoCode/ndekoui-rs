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
