function appRootOf(element) {
  let candidate = element;
  while (candidate.parentElement && candidate.parentElement !== document.body) {
    candidate = candidate.parentElement;
  }
  return candidate;
}

const node = document.getElementById("__NODE__");
const parent = node ? node.parentElement : null;
const containerSelector = `__CONTAINER__`;
let chosen = null;
if (containerSelector) {
  chosen = document.querySelector(containerSelector);
}
if (parent) {
  const around = parent.closest("[data-base-ui-portal]");
  const isInBody = parent === document.body;
  let host = chosen || around;
  if (!host && isInBody) {
    host = parent;
  }
  if (!host) {
    host = appRootOf(parent);
  }
  host.appendChild(node);
}
