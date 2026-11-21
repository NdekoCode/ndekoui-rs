// Moves a portal's node to the end of the node of the portal around it, or
// to the end of the element the app is rendered into: the ancestor that is
// a child of <body>, where Dioxus listens for events.
function appRootOf(element) {
  let candidate = element;
  while (candidate.parentElement && candidate.parentElement !== document.body) {
    candidate = candidate.parentElement;
  }
  return candidate;
}

const node = document.getElementById("__NODE__");
const parent = node ? node.parentElement : null;
if (parent) {
  const around = parent.closest("[data-base-ui-portal]");
  const isInBody = parent === document.body;
  let host = around;
  if (!host && isInBody) {
    host = parent;
  }
  if (!host) {
    host = appRootOf(parent);
  }
  host.appendChild(node);
}
