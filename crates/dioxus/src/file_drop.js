// Files a reader drags over the whole page, as ndekoui's chat-file-upload
// follows them on the window. The script reads the window's drag events,
// since Dioxus desktop and mobile run Rust outside the webview: it sends
// Rust each step of a drag that carries files, and hands the files of a
// drop to the upload's file input, which gets them as a pick.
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

// Lets the page take the drop, which a page refuses by default.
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
// Rust closes the script when the upload is disabled or goes away.
await dioxus.recv();
window.removeEventListener("dragenter", enterDrag);
window.removeEventListener("dragleave", leaveDrag);
window.removeEventListener("dragover", holdDrag);
window.removeEventListener("drop", dropFiles);
