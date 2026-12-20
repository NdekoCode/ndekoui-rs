const key = await dioxus.recv();
const toast = document.querySelector(`[data-ndekoui-toast="${key}"]`);
if (!toast) {
  return;
}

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

toast.addEventListener("pointerdown", capture);
const height = toast.getBoundingClientRect().height;
dioxus.send({ kind: "height", value: height });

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
