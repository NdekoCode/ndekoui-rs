const mark = "__MARK__";
const element = document.querySelector(`[data-ndekoui-kept-height="${mark}"]`);
if (!element) {
  return;
}
let tallest = 0;
let measuredWidth = element.offsetWidth;

function keep() {
  const width = element.offsetWidth;
  const hasNewWidth = width !== measuredWidth;
  if (hasNewWidth) {
    measuredWidth = width;
    tallest = 0;
    element.style.minHeight = "";
  }
  const height = element.offsetHeight;
  if (height <= tallest) {
    return;
  }
  tallest = height;
  element.style.minHeight = `${height}px`;
}

const observer = new ResizeObserver(keep);
observer.observe(element);

while (true) {
  const message = await dioxus.recv();
  const isClosing = message === "close";
  if (isClosing) {
    break;
  }
}
observer.disconnect();
element.style.minHeight = "";
