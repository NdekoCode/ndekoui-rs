const mark = "__MARK__";
const input = document.querySelector(`[data-ndekoui-file-input="${mark}"]`);
if (!input) {
  return;
}

function carriesFiles(event) {
  const types = event.dataTransfer?.types;
  if (!types) {
    return false;
  }
  return Array.from(types).includes("Files");
}

function enterDrag(event) {
  if (!carriesFiles(event)) {
    return;
  }
  event.preventDefault();
  dioxus.send("enter");
}

function leaveDrag(event) {
  if (!carriesFiles(event)) {
    return;
  }
  dioxus.send("leave");
}

function holdDrag(event) {
  if (!carriesFiles(event)) {
    return;
  }
  event.preventDefault();
}

function dropFiles(event) {
  if (!carriesFiles(event)) {
    return;
  }
  event.preventDefault();
  dioxus.send("drop");
  const files = event.dataTransfer?.files;
  if (!files?.length) {
    return;
  }
  input.files = files;
  const change = new Event("change", { bubbles: true });
  input.dispatchEvent(change);
}

window.addEventListener("dragenter", enterDrag);
window.addEventListener("dragleave", leaveDrag);
window.addEventListener("dragover", holdDrag);
window.addEventListener("drop", dropFiles);
await dioxus.recv();
window.removeEventListener("dragenter", enterDrag);
window.removeEventListener("dragleave", leaveDrag);
window.removeEventListener("dragover", holdDrag);
window.removeEventListener("drop", dropFiles);
