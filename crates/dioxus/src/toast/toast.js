// One toast of a sonner stack on the page, for the Dioxus parts. Dioxus
// desktop and mobile run Rust outside the webview, so the script measures
// the toast, at once and then each time Rust asks, and keeps the pointer on
// what a press on the toast started, so a swipe that leaves the toast still
// moves it, as sonner 2.0.8 does. It tells Rust whether a press is on a
// button, which starts no swipe. The toast carries its `data-ndekoui-toast`
// mark.
const key = await dioxus.recv();
const toast = document.querySelector(`[data-ndekoui-toast="${key}"]`);
if (!toast) {
  return;
}

// A right press, a waiting toast and one that cannot be dismissed keep the
// pointer free.
const capture = (event) => {
  const isRightButton = event.button === 2;
  const isWaiting = toast.dataset.type === "loading";
  const isKept = toast.dataset.dismissible === "false";
  if (isRightButton || isWaiting || isKept) {
    return;
  }
  event.target.setPointerCapture(event.pointerId);
  const onButton = event.target.tagName === "BUTTON";
  dioxus.send({ kind: "press", onButton });
};

// Measured before it slides in: measuring settles its hidden place, so the
// slide plays from there.
toast.addEventListener("pointerdown", capture);
const height = toast.getBoundingClientRect().height;
dioxus.send({ kind: "height", value: height });

// Measured again without the stack's crop when its content changes.
for (;;) {
  const message = await dioxus.recv();
  if (message !== "measure") {
    break;
  }
  const height = toast.style.height;
  toast.style.height = "auto";
  const natural = toast.getBoundingClientRect().height;
  toast.style.height = height;
  dioxus.send({ kind: "height", value: natural });
}

toast.removeEventListener("pointerdown", capture);
